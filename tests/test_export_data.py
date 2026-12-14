"""Guarded production projection for runtime.sqlite, including states absent from the real snapshot."""

from contextlib import closing
import hashlib
import json
from pathlib import Path
import sqlite3
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import export_data
from capture_api_vectors import build_fixture, fixture_paths, fixture_spec
from export_data import encode, guarded_artifacts, persist_all, project
from reference import BASELINE, ReferenceError, canonical, connect, file_record


class ExportProjectionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.runtime = self.root / "runtime.sqlite"
        self.baseline = json.loads(BASELINE.read_text(encoding="utf-8"))
        spec = fixture_spec()
        spec["entries"]["emptytext"] = {"fields": {"ism": "", "root_lemma": "0", "meaning_en": "a\nb", "meaning_zh": "e\u0301 é 中文"}}
        spec["entries"]["\ue000"] = {"fields": {"kind:CET4": False}}
        spec["entries"]["😀"] = {"fields": {"kind:CET4": True, "rank": "0"}}
        spec["entries"]["dependencies"] = {
            "selected": 1,
            "pronunciations": [{"ips": "first"}, {"ips": "second", "ipsm": "dep-endencies"}],
            "fields": {"ism": "dep-endencies"},
        }
        build_fixture(self.runtime, None, self.baseline, spec)

    def projection(self):
        with closing(connect(self.runtime)) as db:
            return project(db)

    def mutate(self, statement, parameters=()):
        with closing(sqlite3.connect(self.runtime)) as db:
            db.execute("PRAGMA ignore_check_constraints = ON")
            db.execute(statement, parameters)
            db.commit()

    def test_all_fixture_fields_and_annotation_states_match_installed_python(self):
        from lingose import annotation, query
        before = file_record(self.runtime)
        projection = self.projection()
        with fixture_paths(self.runtime), closing(connect(self.runtime)) as db:
            annotator = annotation._Annotator(db, set())
            for row in projection.entries:
                result = query.lookup(row[0])
                self.assertEqual(row[1], result["ipa"])
                self.assertEqual(row[2], result["ips"])
                self.assertEqual(row[3], result["ism"])
                self.assertEqual(row[4], result["ipsm"])
                self.assertEqual(row[5], result["root_lemma"])
                self.assertEqual(row[6], result["meaning"]["en"])
                self.assertEqual(row[7], result["meaning"]["zh"])
                match = annotator.exact(row[0])
                self.assertEqual(row[9], 2 if match.notation is not None else int(match.fallback))
            self.assertEqual(projection.labels, query.labels())
            for label, members in zip(projection.labels, projection.lists):
                self.assertEqual([projection.entries[index][0] for index in members], query.kind_list(label))
        self.assertEqual(file_record(self.runtime), before)
        self.assertEqual({row[9] for row in projection.entries}, {0, 1, 2})
        words = {row[0]: row for row in projection.entries}
        self.assertEqual(words["emptytext"][3:8], ["", None, "0", "a\nb", "e\u0301 é 中文"])
        self.assertEqual(words["dependencies"][4], "dep-endencies")
        self.assertIsNone(words["stale"][4])
        self.assertIsNone(words["noderivation"][4])
        self.assertLess(list(words).index("\ue000"), list(words).index("😀"))
        self.assertEqual(words["\ue000"][8], 0)
        self.assertIn(["tail", 5062], projection.frequency)

    def test_unavailable_category_fields_block_lowercase_membership(self):
        import lingose
        spec = fixture_spec()
        pairs = []
        for status in ("false", "missing", "pending_review", "conflict", "invalid"):
            lower = "category" + status
            upper = lower.capitalize()
            value = False if status == "false" else {"status": status, "reason": "fixture_category"}
            spec["entries"][lower] = {"fields": {"kind:CET4": True}}
            spec["entries"][upper] = {"fields": {"kind:CET4": value}}
            pairs.append((upper, lower))
        runtime = self.root / "category.sqlite"
        build_fixture(runtime, None, self.baseline, spec)
        before = file_record(runtime)
        with closing(connect(runtime)) as db:
            projection = project(db)
        bit = 1 << projection.labels.index("CET4")
        entries = {row[0]: row for row in projection.entries}
        with fixture_paths(runtime):
            for upper, lower in pairs:
                self.assertFalse(lingose.kind(upper))
                self.assertTrue(lingose.kind(lower))
                self.assertEqual(entries[upper][8] & bit, 0)
                self.assertEqual(entries[lower][8] & bit, bit)
            position = projection.labels.index("CET4")
            self.assertEqual([projection.entries[index][0] for index in projection.lists[position]],
                             lingose.kind_list())
        self.assertEqual(file_record(runtime), before)

    def test_empty_available_ips_is_a_data_error(self):
        self.mutate("UPDATE runtime_entry SET ips='' WHERE word='apple'")
        with self.assertRaisesRegex(ReferenceError, "nonempty"):
            self.projection()

    def test_invalid_ipsm_dependencies_are_rejected(self):
        self.mutate("UPDATE runtime_entry SET ism=NULL WHERE word='apple'")
        with self.assertRaisesRegex(ReferenceError, "IPSM dependencies"):
            self.projection()

    def test_annotation_state_mismatch_is_rejected(self):
        self.mutate("UPDATE runtime_entry SET annotation_state=1 WHERE word='apple'")
        with self.assertRaisesRegex(ReferenceError, "null IPS"):
            self.projection()

    def test_binary_roundtrip_preserves_empty_null_unicode_and_all_states(self):
        from verify_data import decode, decode_categories, decode_meaning
        value = self.projection()
        versions = ("11" * 32, "22" * 32)
        image, _ = encode(value.entries, value.labels, value.lists, [], versions)
        entries, categories, _ = decode(image, kind="lexicon", versions=versions)
        self.assertEqual(entries, value.entries)
        self.assertEqual(categories, [(label, [entries[index][0] for index in members])
                                      for label, members in zip(value.labels, value.lists)])
        core_entries = [[row[0], row[1], row[2], row[3], row[4], row[5], None, None, 0, row[9]]
                        for row in value.entries]
        core_img, _ = encode(core_entries, [], [], [], versions)
        decoded_core, decoded_core_cats, _ = decode(core_img, kind="lexicon", versions=versions)
        self.assertEqual(decoded_core, core_entries)
        self.assertEqual(decoded_core_cats, [])
        meaning_img, _ = export_data.encode_meaning(value.entries, versions)
        self.assertEqual(decode_meaning(meaning_img, entry_count=len(core_entries), versions=versions),
                         [(row[6], row[7]) for row in value.entries])
        cat_img, _ = export_data.encode_categories(value.entries, value.labels, value.lists, versions)
        bits, decoded_cats = decode_categories(cat_img, entries=decoded_core, versions=versions)
        self.assertEqual(bits, [row[8] for row in value.entries])
        self.assertEqual(decoded_cats, [(label, [entries[index][0] for index in members])
                                        for label, members in zip(value.labels, value.lists)])
        image, _ = encode([], [], [], value.frequency, versions)
        self.assertEqual(decode(image, kind="frequency", versions=versions)[2], [tuple(row) for row in value.frequency])

    def test_input_change_after_projection_prevents_artifact_return(self):
        baseline = json.loads(BASELINE.read_text(encoding="utf-8"))
        with closing(connect(self.runtime)) as db:
            baseline["runtime"]["runtime_info"] = dict(db.execute("SELECT * FROM runtime_info").fetchone())
            baseline["runtime"]["tables"]["runtime_frequency"]["rows"] = db.execute("SELECT COUNT(*) FROM runtime_frequency").fetchone()[0]
            words = [row[0] for row in db.execute("SELECT word FROM runtime_entry ORDER BY word COLLATE BINARY")]
        baseline["runtime"]["word_count"] = len(words)
        baseline["runtime"]["binary_ordered_words_sha256"] = hashlib.sha256(b"".join(canonical(word) + b"\n" for word in words)).hexdigest()
        before = {"runtime": file_record(self.runtime)}
        baseline["fingerprints"] = before

        def mutate_after_build(*args):
            self.mutate("UPDATE runtime_entry SET ips='changed' WHERE word='apple'")
            return {"data/example": b"must not escape the guard"}

        with patch.object(export_data, "require_baseline", return_value=baseline), \
             patch.object(export_data, "installed", return_value=(None, None, self.runtime, self.runtime)), \
             patch.object(export_data, "build_artifacts", side_effect=mutate_after_build), \
             patch.object(export_data, "fingerprints", side_effect=lambda: {"runtime": file_record(self.runtime)}):
            with self.assertRaisesRegex(ReferenceError, "Input changed during export"):
                guarded_artifacts()


class ExportGuardTests(unittest.TestCase):
    def test_baseline_tamper_is_rejected_before_projection(self):
        with patch.object(export_data, "sha256", return_value="0" * 64), patch.object(export_data, "project") as capture:
            with self.assertRaisesRegex(ReferenceError, "baseline digest"):
                guarded_artifacts()
            capture.assert_not_called()

    def test_installed_input_tamper_is_rejected_before_projection(self):
        import reference
        with patch.object(reference, "fingerprints", return_value={}), patch.object(export_data, "project") as capture:
            with self.assertRaisesRegex(ReferenceError, "Installed reference changed"):
                guarded_artifacts()
            capture.assert_not_called()

    def test_persistence_preflight_detects_drift_without_partial_writes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            persist_all(root, {"data/a": b"first"}, True)
            with self.assertRaises(ReferenceError):
                persist_all(root, {"data/new": b"new", "data/a": b"changed"}, True)
            self.assertFalse((root / "data/new").exists())
            self.assertEqual((root / "data/a").read_bytes(), b"first")
            persist_all(root, {"data/a": b"first"}, False)
            with self.assertRaises(ReferenceError):
                persist_all(root, {"data/missing": b"x"}, False)
            with self.assertRaises(ReferenceError):
                persist_all(root, {"../escape": b"x"}, True)

    def test_noninteger_frequency_is_not_silently_encoded(self):
        for number in (False, True, "1", None):
            with self.subTest(number=number), self.assertRaises(ReferenceError):
                encode([], [], [], [("the", number)], ("11" * 32, "22" * 32))


if __name__ == "__main__":
    unittest.main()
