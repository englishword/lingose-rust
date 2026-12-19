"""Export the pinned installed Lingose 1.1.0 runtime snapshot into reproducible v1 resources.

Development only. No probe artifacts, restoration, downloads, or source writes.
--write creates missing files; both modes refuse to replace different content.
"""

from __future__ import annotations

import argparse
from collections import Counter
from contextlib import closing
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from reference import (BASELINE, LIB_ROOT, REFERENCE_VERSION, ROOT, canonical, connect,
                       file_record, fingerprints, installed, installed_licenses, json_text,
                       main_error, no_restore, require, require_baseline, sha256)

BASELINE_SHA256 = "7a2e8090ea35a1773bc85ae9d9e06b45dbaa01d6fca9f51ffb776a6a655e0ac5"
CC_BY_30_LICENSE = LIB_ROOT / "third_party/google-books-ngram/CC-BY-3.0.txt"
CC_BY_30_SHA256 = "e6bc9e9c474700b708f568bac9e5a8a9bcb2b1dad53442f5ba449fcb848b8e76"
MAX_SKIP_TOP = 5000
NULL = 0xffffffff
TEXT_FIELDS = {"ipa": 1, "ips": 2, "ism": 3, "ipsm": 4,
               "root_lemma": 5, "meaning_en": 6, "meaning_zh": 7}


@dataclass
class Projection:
    entries: list
    labels: list
    lists: list
    frequency: list
    invalid_selected_ipsm: int


def _optional_str(value, name: str):
    if value is None:
        return None
    require(type(value) is str, f"Invalid runtime scalar {name}")
    return value


def project(db, frequency=None) -> Projection:
    """Read each required field once from read-only runtime.sqlite, retaining every exact entry."""
    require(db.execute("PRAGMA query_only").fetchone()[0] == 1, "Runtime database must be read-only")
    require(db.execute("PRAGMA application_id").fetchone()[0] == 0x4C475254, "Invalid runtime application identity")
    require(db.execute("PRAGMA user_version").fetchone()[0] == 1, "Runtime schema drift")
    info_rows = db.execute("SELECT * FROM runtime_info LIMIT 2").fetchall()
    require(len(info_rows) == 1 and info_rows[0]["singleton"] == 1, "Invalid runtime_info singleton")
    info = info_rows[0]
    require(info["format_version"] == 1 and info["projection_version"] == 1
            and info["ipsm_algorithm_version"] == "1" and info["frequency_max_rank"] == MAX_SKIP_TOP,
            "Unsupported runtime metadata versions")

    label_rows = list(db.execute("SELECT position, label FROM runtime_label ORDER BY position"))
    require(len(label_rows) <= 32, "Unsupported category registry")
    labels = []
    for expected_pos, row in enumerate(label_rows):
        require(type(row["position"]) is int and row["position"] == expected_pos, "Invalid runtime label position")
        label = row["label"]
        require(type(label) is str and label != "" and "\x00" not in label, "Invalid runtime label")
        labels.append(label)
    require(len(labels) == len(set(labels)), "Duplicate runtime label")

    base = list(db.execute(
        "SELECT word, sort_position, ipa, ips, ism, ipsm, root_lemma, meaning_en, meaning_zh, annotation_state "
        "FROM runtime_entry ORDER BY word COLLATE BINARY"
    ))
    entries = []
    by_sort_position = {}
    seen_words = set()
    for index, row in enumerate(base):
        word = row["word"]
        require(type(word) is str and word != "" and "\x00" not in word and word == word.strip(), "Invalid entry word")
        require(word not in seen_words, "Duplicate exact entry")
        seen_words.add(word)
        sort_pos = row["sort_position"]
        require(type(sort_pos) is int and sort_pos >= 0 and sort_pos not in by_sort_position, "Invalid sort_position")
        by_sort_position[sort_pos] = index
        ipa = _optional_str(row["ipa"], "ipa")
        ips = _optional_str(row["ips"], "ips")
        ism = _optional_str(row["ism"], "ism")
        ipsm = _optional_str(row["ipsm"], "ipsm")
        root_lemma = _optional_str(row["root_lemma"], "root_lemma")
        meaning_en = _optional_str(row["meaning_en"], "meaning_en")
        meaning_zh = _optional_str(row["meaning_zh"], "meaning_zh")
        state = row["annotation_state"]
        require(type(state) is int and state in (0, 1, 2), "Invalid annotation state")
        if state == 2:
            require(ips is not None and ips != "", "Available annotation IPS must be nonempty")
        else:
            require(ips is None, "Unavailable annotation state must have null IPS")
        if ipsm is not None:
            require(ips is not None and ism is not None, "Invalid runtime IPSM dependencies")
        entries.append([word, ipa, ips, ism, ipsm, root_lemma, meaning_en, meaning_zh, 0, state])

    lists = [[] for _ in labels]
    seen_members = [set() for _ in labels]
    for row in db.execute("SELECT label_position, entry_position FROM runtime_member ORDER BY label_position, entry_position"):
        label_pos, entry_pos = row["label_position"], row["entry_position"]
        require(type(label_pos) is int and 0 <= label_pos < len(labels), "Invalid member label_position")
        require(type(entry_pos) is int and entry_pos in by_sort_position, "Invalid member entry_position")
        entry_index = by_sort_position[entry_pos]
        require(entry_index not in seen_members[label_pos], "Duplicate category member")
        seen_members[label_pos].add(entry_index)
        entries[entry_index][8] |= 1 << label_pos
        lists[label_pos].append(entry_index)

    freq_db = db if frequency is None else frequency
    frequencies = [list(row) for row in freq_db.execute("SELECT word, rank FROM runtime_frequency ORDER BY word COLLATE BINARY")]
    for word, number in frequencies:
        require(type(word) is str and word != "" and "\x00" not in word and word == word.lower(), "Invalid frequency key")
        require(type(number) is int and 1 <= number <= MAX_SKIP_TOP, "Invalid original NUMBER threshold")
    return Projection(entries, labels, lists, frequencies, 0)


def encode(entries, labels, lists, frequency, versions):
    """Encode fixed v1 (LNGIDX01); the independent verifier must validate the result."""
    require(len(labels) == len(lists) <= 32, "Label/list count mismatch")
    strings = {value for row in entries for value in row[:8] if value is not None}
    strings.update(labels)
    strings.update(word for word, _ in frequency)
    require(all(type(value) is str for value in strings), "Image strings must be text")
    strings = sorted(strings, key=lambda value: value.encode("utf-8"))
    indices = {value: index for index, value in enumerate(strings)}
    pool = bytearray()
    offsets = [0]
    for value in strings:
        pool.extend(value.encode("utf-8"))
        offsets.append(len(pool))
    members = [member for values in lists for member in values]
    counts = dict(strings=len(strings), entries=len(entries), labels=len(labels),
                  members=len(members), frequency_words=len(frequency), pool_bytes=len(pool))
    require(all(0 <= value < NULL for value in counts.values()), "v1 u32 capacity exceeded")
    header = [1, len(strings), len(entries), len(labels), len(members), len(frequency), len(pool), 1, 1, 1]
    output = bytearray(b"LNGIDX01" + struct.pack("<10I", *header))
    for version in versions:
        require(len(version) == 64 and set(version) <= set("0123456789abcdef"), "Invalid source data version")
        output.extend(bytes.fromhex(version))
    require(len(output) == 112, "v1 header length changed")
    output.extend(struct.pack(f"<{len(offsets)}I", *offsets))
    for row in entries:
        require(len(row) == 10 and type(row[8]) is int and type(row[9]) is int, "Invalid entry record types")
        output.extend(struct.pack("<10I", *[NULL if value is None else indices[value] for value in row[:8]], *row[8:]))
    start = 0
    for label, values in zip(labels, lists):
        output.extend(struct.pack("<3I", indices[label], start, len(values)))
        start += len(values)
    output.extend(struct.pack(f"<{len(members)}I", *members))
    for word, number in frequency:
        require(type(number) is int, "Frequency NUMBER is not an integer")
        output.extend(struct.pack("<2I", indices[word], number))
    output.extend(pool)
    return bytes(output), counts


def encode_meaning(entries, versions):
    """Encode companion meaning table (LNGMNG01 v1), indexed 1:1 with core lexicon entries."""
    strings = {value for row in entries for value in (row[6], row[7]) if value is not None}
    require(all(type(value) is str for value in strings), "Meaning strings must be text")
    strings = sorted(strings, key=lambda value: value.encode("utf-8"))
    indices = {value: index for index, value in enumerate(strings)}
    pool = bytearray()
    offsets = [0]
    for value in strings:
        pool.extend(value.encode("utf-8"))
        offsets.append(len(pool))
    counts = dict(strings=len(strings), entries=len(entries), labels=0,
                  members=0, frequency_words=0, pool_bytes=len(pool))
    require(all(0 <= value < NULL for value in counts.values()), "v1 u32 capacity exceeded")
    header = [1, len(strings), len(entries), 0, 0, 0, len(pool), 1, 1, 1]
    output = bytearray(b"LNGMNG01" + struct.pack("<10I", *header))
    for version in versions:
        require(len(version) == 64 and set(version) <= set("0123456789abcdef"), "Invalid source data version")
        output.extend(bytes.fromhex(version))
    require(len(output) == 112, "v1 header length changed")
    output.extend(struct.pack(f"<{len(offsets)}I", *offsets))
    for row in entries:
        require(len(row) == 10, "Invalid entry record length")
        output.extend(struct.pack("<2I",
                                  NULL if row[6] is None else indices[row[6]],
                                  NULL if row[7] is None else indices[row[7]]))
    output.extend(pool)
    return bytes(output), counts


def encode_categories(entries, labels, lists, versions):
    """Encode companion category table (LNGCAT01 v1), indexed 1:1 with core lexicon entries."""
    require(len(labels) == len(lists) <= 32, "Label/list count mismatch")
    strings = set(labels)
    require(all(type(value) is str for value in strings), "Category label strings must be text")
    strings = sorted(strings, key=lambda value: value.encode("utf-8"))
    indices = {value: index for index, value in enumerate(strings)}
    pool = bytearray()
    offsets = [0]
    for value in strings:
        pool.extend(value.encode("utf-8"))
        offsets.append(len(pool))
    members = [member for values in lists for member in values]
    counts = dict(strings=len(strings), entries=len(entries), labels=len(labels),
                  members=len(members), frequency_words=0, pool_bytes=len(pool))
    require(all(0 <= value < NULL for value in counts.values()), "v1 u32 capacity exceeded")
    header = [1, len(strings), len(entries), len(labels), len(members), 0, len(pool), 1, 1, 1]
    output = bytearray(b"LNGCAT01" + struct.pack("<10I", *header))
    for version in versions:
        require(len(version) == 64 and set(version) <= set("0123456789abcdef"), "Invalid source data version")
        output.extend(bytes.fromhex(version))
    require(len(output) == 112, "v1 header length changed")
    output.extend(struct.pack(f"<{len(offsets)}I", *offsets))
    for row in entries:
        require(len(row) == 10 and type(row[8]) is int, "Invalid entry bitmap type")
        output.extend(struct.pack("<I", row[8]))
    start = 0
    for label, values in zip(labels, lists):
        output.extend(struct.pack("<3I", indices[label], start, len(values)))
        start += len(values)
    output.extend(struct.pack(f"<{len(members)}I", *members))
    output.extend(pool)
    return bytes(output), counts


def identity(value):
    return {"bytes": len(value), "sha256": hashlib.sha256(value).hexdigest()}


def sources(baseline):
    """Copy recorded source identity and credit statements, without local paths."""
    licenses = installed_licenses()
    for name in ("SOURCES.md", "LICENSE"):
        require(file_record(licenses[name]) == baseline["fingerprints"]["licenses"][name],
                f"Installed upstream notice changed: {name}")
    require(file_record(ROOT / "LICENSE") == baseline["fingerprints"]["licenses"]["LICENSE"],
            "Original license was not preserved")
    cc_by_30 = file_record(CC_BY_30_LICENSE)
    require(cc_by_30["sha256"] == CC_BY_30_SHA256,
            "Bundled CC-BY-3.0 license snapshot changed")
    upstream = baseline["references"].get("lingose-python", {})
    runtime_identity = {key: value for key, value in baseline["fingerprints"]["resources"]["runtime.sqlite"].items() if key != "path"}
    info = baseline["runtime"]["runtime_info"]
    reference_meta = {
        "distribution": "lingose",
        "version": REFERENCE_VERSION,
        "baseline_sha256": BASELINE_SHA256,
    }
    if "head" in upstream:
        reference_meta["source_commit"] = upstream["head"]
    return {
        "format_version": 1,
        "author": "ZHAN Xianjue",
        "homepage": "https://lingose.com/",
        "repository": "https://github.com/englishword/lingose-rust",
        "license": "CC-BY-4.0",
        "license_file": "LICENSE",
        "upstream_notices": {"file": "data/UPSTREAM-SOURCES.md", **baseline["fingerprints"]["licenses"]["SOURCES.md"]},
        "reference": reference_meta,
        "resources": {
            "lexicon.bin": {
                "feature_scope": "core (always bundled, including lingose-cli)",
                "source": "Installed Lingose 1.1.0 runtime.sqlite precomputed read-only snapshot",
                "source_identity": runtime_identity,
                "runtime_info": info,
                "fields": {
                    "ipa": "Phonemizer 3.3.0 and eSpeak NG 1.52.0 generated IPA",
                    "ips/ism/root_lemma": "Original Lingose data",
                    "ipsm": "Stored selected Lingose derivation with valid IPS/ISM dependencies; not recalculated",
                },
                "adaptation": "Core adopted public fields (word, IPA, IPS, ISM, IPSM, root_lemma) and annotation state; UTF-8 v1 binary projection excluding meanings and categories",
            },
            "meaning.bin": {
                "feature_scope": "optional feature: meaning (enabled by default in lingose library; excluded from lingose-cli)",
                "source": "Installed Lingose 1.1.0 runtime.sqlite precomputed read-only snapshot",
                "source_identity": runtime_identity,
                "runtime_info": info,
                "fields": {
                    "meaning_en": "Adapted from ECDICT with extensive rewriting",
                    "meaning_zh": "Translated from the English meanings",
                },
                "adaptation": "Companion English/Chinese meaning table aligned 1:1 with core lexicon entries; UTF-8 LNGMNG01 v1 binary projection",
            },
            "categories.bin": {
                "feature_scope": "optional feature: categories (enabled by default in lingose library; excluded from lingose-cli)",
                "source": "Installed Lingose 1.1.0 runtime.sqlite precomputed read-only snapshot",
                "source_identity": runtime_identity,
                "runtime_info": info,
                "fields": {
                    "categories": "Primarily original Lingose data; some labels rebuilt with external vocabulary lists",
                },
                "adaptation": "Companion boolean category bitmaps and ordered member lists aligned 1:1 with core lexicon entries; UTF-8 LNGCAT01 v1 binary projection",
            },
            "frequency.bin": {
                "feature_scope": "core (always bundled, including lingose-cli)",
                "source": "Lingose English Frequency List (lingose-frequency, Top 5,000, CC BY 4.0, https://github.com/englishword/lingose-frequency), derived from Google Books Ngram Dataset v3 (20200217, English 2010–2019 1-grams) via orgtre/google-books-ngram-frequency (commit e20471c15a758be3362b16d07870b34df4f7ccc3, CC BY 3.0) (via installed Lingose 1.1.0 runtime.sqlite)",
                "source_identity": runtime_identity,
                "metadata": {
                    "frequency_data_version": info["frequency_data_version"],
                    "frequency_max_rank": info["frequency_max_rank"],
                },
                "adaptation": "Exact Python-lowercase ASCII word forms and minimum original NUMBER (1..5000) from lingose-frequency Top 5,000",
            },
        },
        "third_party": [
            {"name": "Phonemizer", "credit": "Mathieu Bernard and Hadrien Titeux, JOSS 6(68), 3958 (2021)",
             "license_reference": "https://github.com/bootphon/phonemizer#licence"},
            {"name": "eSpeak NG", "credit": "eSpeak NG contributors, based on Jonathan Duddington's eSpeak",
             "license_reference": "https://github.com/espeak-ng/espeak-ng/blob/master/COPYING"},
            {"name": "ECDICT", "credit": "Copyright (c) 2025 Linwei", "license": "MIT",
             "license_reference": "https://github.com/skywind3000/ECDICT/blob/master/LICENSE"},
            {"name": "Google Books Ngram Dataset (v3 / 20200217, English 2010–2019 1-grams) via orgtre/google-books-ngram-frequency",
             "credit": "Google LLC (underlying corpus); orgtre/google-books-ngram-frequency commit e20471c15a758be3362b16d07870b34df4f7ccc3 (pre-aggregated compilation); adapted in Lingose English Frequency List (lingose-frequency) by ZHAN Xianjue without endorsement by Google or orgtre",
             "license": "CC-BY-3.0",
             "license_file": "third_party/google-books-ngram/CC-BY-3.0.txt",
             "license_reference": "https://creativecommons.org/licenses/by/3.0/"},
        ],
        "notice_scope": "Preserves pinned upstream assertions, attribution statements, and bundled license texts (including verbatim CC-BY-3.0.txt for the Google Books Ngram / orgtre upstream of lingose-frequency), not a new license grant. Third-party works retain their own licenses. Neither Google nor orgtre is affiliated with, sponsors, or endorses Lingose. The lingose-cli binary builds lingose with default-features = false and excludes meaning.bin and categories.bin.",
    }, licenses["SOURCES.md"].read_bytes()


def rust_constants(resources, versions):
    lines = ["// @generated by tools/export_data.py; do not edit.",
             "// Consumed by the production loader to verify bundled v1 data integrity.",
             "pub(crate) const FORMAT_VERSION: u32 = 1;",
             "pub(crate) const LEXICON_SCHEMA_VERSION: u32 = 1;",
             "pub(crate) const FREQUENCY_SCHEMA_VERSION: u32 = 1;",
             "pub(crate) const IPSM_ALGORITHM_VERSION: u32 = 1;",
             f"pub(crate) const MAX_SKIP_TOP: u32 = {MAX_SKIP_TOP};"]
    for prefix, version in zip(("LEXICON", "FREQUENCY"), versions):
        lines.append(f'pub(crate) const {prefix}_DATA_VERSION: &str = "{version}";')
        metadata = resources[prefix.lower() + ".bin"]
        lines.append(f'pub(crate) const {prefix}_SHA256: &str = "{metadata["sha256"]}";')
        for key in ("bytes", "strings", "entries", "labels", "members", "frequency_words", "pool_bytes"):
            lines.append(f"pub(crate) const {prefix}_{key.upper()}: usize = {metadata[key]};")
    meaning = resources["meaning.bin"]
    lines.append('#[cfg(feature = "meaning")]')
    lines.append(f'pub(crate) const MEANING_SHA256: &str = "{meaning["sha256"]}";')
    for key in ("bytes", "strings", "entries", "pool_bytes"):
        lines.append('#[cfg(feature = "meaning")]')
        lines.append(f"pub(crate) const MEANING_{key.upper()}: usize = {meaning[key]};")
    categories = resources["categories.bin"]
    lines.append('#[cfg(feature = "categories")]')
    lines.append(f'pub(crate) const CATEGORIES_SHA256: &str = "{categories["sha256"]}";')
    for key in ("bytes", "strings", "entries", "labels", "members", "pool_bytes"):
        lines.append('#[cfg(feature = "categories")]')
        lines.append(f"pub(crate) const CATEGORIES_{key.upper()}: usize = {categories[key]};")
    formatted = []
    for line in lines:
        if len(line) > 100 and " = " in line:
            declaration, value = line.split(" = ", 1)
            formatted.extend((declaration + " =", "    " + value))
        else:
            formatted.append(line)
    return ("\n".join(formatted) + "\n").encode("utf-8")


def build_artifacts(projection, baseline):
    info = baseline["runtime"]["runtime_info"]
    versions = (info["lexicon_data_version"], info["frequency_data_version"])
    core_entries = [[row[0], row[1], row[2], row[3], row[4], row[5], None, None, 0, row[9]]
                    for row in projection.entries]
    lexicon, lex_counts = encode(core_entries, [], [], [], versions)
    meaning, meaning_counts = encode_meaning(projection.entries, versions)
    categories, cat_counts = encode_categories(projection.entries, projection.labels, projection.lists, versions)
    frequency, freq_counts = encode([], [], [], projection.frequency, versions)
    resources = {"lexicon.bin": {**lex_counts, **identity(lexicon)},
                 "meaning.bin": {**meaning_counts, **identity(meaning)},
                 "categories.bin": {**cat_counts, **identity(categories)},
                 "frequency.bin": {**freq_counts, **identity(frequency)}}
    provenance, notices = sources(baseline)
    artifacts = {"data/lexicon.bin": lexicon,
                 "data/meaning.bin": meaning,
                 "data/categories.bin": categories,
                 "data/frequency.bin": frequency,
                 "data/SOURCES.json": json_text(provenance).encode("utf-8"),
                 "data/UPSTREAM-SOURCES.md": notices,
                 "src/data_meta.rs": rust_constants(resources, versions)}
    manifest = {
        "format_version": 1, "exporter_version": 3, "lexicon_schema": 1, "frequency_schema": 1,
        "ipsm_algorithm": 1, "max_skip_top": MAX_SKIP_TOP,
        "runtime_data_version": info["data_version"],
        "lexicon_data_version": versions[0], "frequency_data_version": versions[1],
        "baseline_sha256": BASELINE_SHA256, "reference_version": REFERENCE_VERSION,
        "input_identities": {
            "modules": baseline["fingerprints"]["modules"],
            "resources": {name: {k: v for k, v in metadata.items() if k != "path"}
                          for name, metadata in baseline["fingerprints"]["resources"].items()},
            "licenses": baseline["fingerprints"]["licenses"],
        },
        "resources": resources,
        "category_lengths": dict(zip(projection.labels, map(len, projection.lists))),
        "annotation_states": dict(sorted(Counter(str(row[9]) for row in projection.entries).items())),
        "available_fields": {field: sum(row[column] is not None for row in projection.entries)
                             for field, column in TEXT_FIELDS.items()},
        "invalid_selected_ipsm": projection.invalid_selected_ipsm,
        "generated_files": {name: identity(value) for name, value in artifacts.items() if not name.endswith(".bin")},
        "ordering": "Original UTF-8 bytes; labels in configured order; category lists in pinned Python business order",
        "null_string_id": NULL,
    }
    artifacts["data/manifest.json"] = json_text(manifest).encode("utf-8")
    return artifacts


def persist_all(directory, artifacts, write):
    """Preflight every path before creating anything. Never overwrite drift."""
    root = directory.resolve()
    pending = []
    for name, value in artifacts.items():
        path = root / name
        require(path.resolve().is_relative_to(root), "Artifact escapes output root")
        if path.exists():
            require(path.read_bytes() == value, f"Artifact drift: {path}; existing content preserved")
        else:
            require(write, f"Missing artifact: {path}; initial creation requires --write")
            pending.append((path, value))
    for path, value in pending:
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("xb") as stream:
            stream.write(value)


def guarded_artifacts():
    require(sha256(BASELINE) == BASELINE_SHA256, "Approved 1.1.0 baseline digest changed")
    baseline = require_baseline()
    try:
        _, _, runtime, _ = installed()
        with no_restore(), closing(connect(runtime)) as db:
            require(dict(db.execute("SELECT * FROM runtime_info WHERE singleton=1").fetchone())
                    == baseline["runtime"]["runtime_info"], "Runtime metadata drift")
            projection = project(db)
            require(len(projection.entries) == baseline["runtime"]["word_count"], "Entry coverage drift")
            require(hashlib.sha256(b"".join(canonical(row[0]) + b"\n" for row in projection.entries)).hexdigest()
                    == baseline["runtime"]["binary_ordered_words_sha256"], "Exact word keys drift")
            require(len(projection.frequency) == baseline["runtime"]["tables"]["runtime_frequency"]["rows"],
                    "Frequency coverage drift")
        return build_artifacts(projection, baseline)
    finally:
        require(fingerprints() == baseline["fingerprints"], "Input changed during export; no artifacts written")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--check", action="store_true")
    parser.add_argument("--output", type=Path, default=LIB_ROOT, help="Artifact root; alternate roots must be under .local")
    args = parser.parse_args()
    directory = args.output.resolve()
    require(directory == LIB_ROOT or directory.is_relative_to(ROOT / ".local"), "Export root must be the library crate or project .local")
    artifacts = guarded_artifacts()
    # Validate independently before writing, including all structural invariants.
    from verify_data import decode, decode_categories, decode_meaning
    baseline = json.loads(BASELINE.read_text(encoding="utf-8"))
    info = baseline["runtime"]["runtime_info"]
    versions = (info["lexicon_data_version"], info["frequency_data_version"])
    entries, _, _ = decode(artifacts["data/lexicon.bin"], kind="lexicon", versions=versions)
    decode_meaning(artifacts["data/meaning.bin"], entry_count=len(entries), versions=versions)
    decode_categories(artifacts["data/categories.bin"], entries=entries, versions=versions)
    decode(artifacts["data/frequency.bin"], kind="frequency", versions=versions)
    persist_all(directory, artifacts, args.write)
    manifest = json.loads(artifacts["data/manifest.json"])
    print(json_text({"mode": "write" if args.write else "check", "resources": manifest["resources"],
                     "input_fingerprints_unchanged": True, "files": len(artifacts)}))


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        main_error(error)
