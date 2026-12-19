"""Capture/check the installed Python 1.1.0 runtime.sqlite reference snapshot."""

from __future__ import annotations

import argparse
from contextlib import closing
import hashlib
from pathlib import Path
import sqlite3
import sys
import unicodedata

sys.path.insert(0, str(Path(__file__).resolve().parent))
from reference import (BASELINE, MODULES, REFERENCE_VERSION, ROOT, ReferenceError, canonical,
                       connect, fingerprints, freeze, installed, json_text, main_error,
                       reference_repositories, require)

MARKDOWN = ROOT / "docs/reference-baseline-1.1.0.md"
TABLES = (
    ("runtime_info", "singleton"),
    ("runtime_label", "position"),
    ("runtime_entry", "word COLLATE BINARY"),
    ("runtime_member", "label_position, entry_position"),
    ("runtime_frequency", "word COLLATE BINARY"),
)


def schema(db) -> list[dict]:
    return [dict(row) for row in db.execute(
        "SELECT type,name,tbl_name,sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY type,name")]


def database_checks(db) -> dict:
    integrity = [row[0] for row in db.execute("PRAGMA integrity_check")]
    violations = [list(row) for row in db.execute("PRAGMA foreign_key_check")]
    require(integrity == ["ok"] and not violations, "SQLite integrity/foreign-key check failed")
    return {"integrity_check": integrity, "foreign_key_violations": violations,
            "query_only": db.execute("PRAGMA query_only").fetchone()[0]}


def table_digest(db, table: str, order_by: str) -> dict:
    digest = hashlib.sha256()
    count = 0
    for row in db.execute(f"SELECT * FROM {table} ORDER BY {order_by}"):
        digest.update(canonical(list(row)) + b"\n")
        count += 1
    return {"rows": count, "sha256": digest.hexdigest()}


def capture() -> dict:
    import lingose

    _, package, runtime, _ = installed()
    print("Fingerprinting installed Python 1.1.0 code and runtime.sqlite...", flush=True)
    before = fingerprints()
    references = reference_repositories()
    if "lingose-python" in references:
        python_ref = references["lingose-python"]
        for name in MODULES:
            key = f"src/lingose/{name}"
            if key in python_ref["files"]:
                require(before["modules"][name] == python_ref["files"][key],
                        f"Installed/source behavior differs: {name}")
        if "src/lingose/runtime.sqlite" in python_ref["files"]:
            require({k: before["resources"]["runtime.sqlite"][k] for k in ("bytes", "sha256")}
                    == python_ref["files"]["src/lingose/runtime.sqlite"],
                    "Installed/source runtime.sqlite differs")

    with closing(connect(runtime)) as db:
        app_id = db.execute("PRAGMA application_id").fetchone()[0]
        require(app_id == 0x4C475254, f"Unexpected application_id: {app_id:#x}")
        version = db.execute("PRAGMA user_version").fetchone()[0]
        require(version == 1, f"Unsupported runtime schema version: {version}")
        rows = db.execute("SELECT * FROM runtime_info LIMIT 2").fetchall()
        require(len(rows) == 1 and rows[0]["singleton"] == 1, "Invalid runtime_info singleton")
        info = dict(rows[0])
        require(info["format_version"] == version == 1 and info["projection_version"] == 1
                and info["ipsm_algorithm_version"] == "1" and info["frequency_max_rank"] == 5000,
                "Runtime metadata version mismatch")
        table_results = {}
        for name, order_by in TABLES:
            table_results[name] = table_digest(db, name, order_by)
            print(f"  {name}: {table_results[name]['rows']:,} rows", flush=True)
        words = hashlib.sha256()
        word_count = 0
        for row in db.execute("SELECT word FROM runtime_entry ORDER BY word COLLATE BINARY"):
            words.update(canonical(row[0]) + b"\n")
            word_count += 1
        require(db.execute("SELECT COUNT(DISTINCT word COLLATE BINARY) FROM runtime_entry").fetchone()[0] == word_count,
                "Duplicate exact lexicon keys")
        labels = [row[0] for row in db.execute("SELECT label FROM runtime_label ORDER BY position")]
        cat_lengths = {
            row["label"]: db.execute(
                "SELECT COUNT(*) FROM runtime_member WHERE label_position=?", (row["position"],)
            ).fetchone()[0]
            for row in db.execute("SELECT position, label FROM runtime_label ORDER BY position")
        }
        annotation_states = {
            str(row[0]): row[1]
            for row in db.execute("SELECT annotation_state, COUNT(*) FROM runtime_entry GROUP BY annotation_state ORDER BY annotation_state")
        }
        available_fields = {
            col: db.execute(f"SELECT COUNT(*) FROM runtime_entry WHERE {col} IS NOT NULL").fetchone()[0]
            for col in ("ipa", "ips", "ism", "ipsm", "root_lemma", "rank", "meaning_en", "meaning_zh")
        }
        freq_range = list(db.execute("SELECT MIN(rank), MAX(rank) FROM runtime_frequency").fetchone())
        present_ranks = {row[0] for row in db.execute("SELECT DISTINCT rank FROM runtime_frequency")}
        rank_gaps = sorted(set(range(1, info["frequency_max_rank"] + 1)) - present_ranks)
        runtime_summary = {
            "application_id": app_id,
            "schema_version": version,
            "runtime_info": info,
            "tables": table_results,
            "schema": schema(db),
            "checks": database_checks(db),
            "word_count": word_count,
            "binary_ordered_words_sha256": words.hexdigest(),
            "labels": labels,
            "category_lengths": cat_lengths,
            "annotation_states": annotation_states,
            "available_fields": available_fields,
            "frequency_rank_range": freq_range,
            "frequency_rank_gaps": rank_gaps,
        }

    after = fingerprints()
    require(before == after, "Installed code/resources changed during audit")
    require(references == reference_repositories(), "Reference checkout changed during audit")
    return {
        "format_version": 2,
        "environment": {
            "python": sys.version,
            "executable": sys.executable,
            "platform": sys.platform,
            "unicode_version": unicodedata.unidata_version,
            "sqlite_version": sqlite3.sqlite_version,
        },
        "installed": {
            "version": lingose.__version__,
            "package": str(package),
            "public_names": lingose.__all__,
            "lowercase_aliases_available": {name: hasattr(lingose, name) for name in ("ipa", "ips", "ism", "ipsm")},
        },
        "fingerprints": before,
        "references": references,
        "runtime": runtime_summary,
        "verification": {"source_files_unchanged": True},
    }


def markdown(data: dict) -> str:
    resources = data["fingerprints"]["resources"]
    rows = "\n".join(f"| {name} | {record['bytes']:,} | `{record['sha256']}` |" for name, record in resources.items())
    tables = "\n".join(f"| {name} | {record['rows']:,} | `{record['sha256']}` |" for name, record in data["runtime"]["tables"].items())
    references = "\n".join(f"- `{name}`：`{record['head']}`；工作区状态：`{'; '.join(record['status']) or 'clean'}`。" for name, record in data["references"].items())
    info = data["runtime"]["runtime_info"]
    return f"""# Python 参考基线（1.1.0）

本记录固定本机已安装的 Python Lingose **{data['installed']['version']}**（包内只读 `runtime.sqlite`），保留原 `0.2.0` 基线 [reference-baseline.json](reference-baseline.json) 与 `1.0.0` 基线 [reference-baseline-1.0.0.json](reference-baseline-1.0.0.json) 不覆盖。机器可读完整记录见 [reference-baseline-1.1.0.json](reference-baseline-1.1.0.json)。

## 环境与实际路径

- Python：`{data['environment']['executable']}`，{data['environment']['python'].split(' (')[0]}；Unicode {data['environment']['unicode_version']}；SQLite {data['environment']['sqlite_version']}。
- 安装目录：`{data['installed']['package']}`。
- 实际只读查询库：`{resources['runtime.sqlite']['path']}`。
- runtime schema：`user_version={data['runtime']['schema_version']}`、`format_version={info['format_version']}`、`projection_version={info['projection_version']}`、`ipsm_algorithm_version={info['ipsm_algorithm_version']}`。
- `data_version`：`{info['data_version']}`。
- `lexicon_data_version`：`{info['lexicon_data_version']}`。
- `frequency_data_version`：`{info['frequency_data_version']}`。
- 词条：{data['runtime']['word_count']:,}；布尔分类：{len(data['runtime']['labels'])}；频率词键：{data['runtime']['tables']['runtime_frequency']['rows']:,}；最大 NUMBER {info['frequency_max_rank']}，缺口 {data['runtime']['frequency_rank_gaps']}。

| 资源 | 字节 | SHA-256 |
| --- | ---: | --- |
{rows}

## 表摘要

| 表 | 行数 | 逻辑 SHA-256 |
| --- | ---: | --- |
{tables}

## 验证范围

- 4 个已安装模块、2 份许可/来源声明及 `runtime.sqlite` 在审计前后摘要一致；只读打开并校验回滚日志头，拒绝 WAL/SHM/journal sidecar。
- 通过 `PRAGMA integrity_check` 与 `PRAGMA foreign_key_check`；精确词键按 `word COLLATE BINARY` 枚举并记录摘要。
- 没有执行恢复、源库构建、维护事务或网络请求。

## 只读参考身份

{references}

## 重现

```powershell
python -I -B -X utf8 tools/audit_reference.py --check
python -I -B -X utf8 -m unittest discover -s tests -p test_reference.py -v
```
"""


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true", help="Create absent records; never replace drift")
    mode.add_argument("--check", action="store_true", help="Check only (default)")
    arguments = parser.parse_args()
    data = capture()
    print(f"JSON: {freeze(BASELINE, json_text(data), arguments.write)}")
    print(f"Markdown: {freeze(MARKDOWN, markdown(data), arguments.write)}")


if __name__ == "__main__":
    try:
        main()
    except (ReferenceError, OSError, ValueError, sqlite3.Error) as error:
        main_error(error)
