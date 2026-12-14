# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_winget_compliance.md](todo_winget_compliance.md)（已完成的 `1.0.0` 计划 [todo_1.0.0.md](todo_1.0.0.md) 保持原样）。
- 针对 [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 中 `denelon` 的审核意见（WinGet Policy 2.2），已确定采用 **F1 + K1** 方案：
  - **F1 规格已完成**：已写入 `../frequency-list/TASK.md`（要求用允许商用、衍生与打包再分发的合规词频源替换原 `CC BY-NC-ND 4.0` Frequency List）。
  - **K1 已全部完成并验证**：`lingose` 已按零重复拆分 `lexicon.bin`（核心 5,509,912 B）+ `meaning.bin`（4,358,411 B，`feature = "meaning"`）+ `categories.bin`（1,041,012 B，`feature = "categories"`）+ `frequency.bin`（200,272 B），`default = ["meaning", "categories"]` 保持库 18 个公共 API 零破坏；`lingose-cli` 已切换为 `default-features = false`，物理剔除 `categories.bin`（`kind`）与 `meaning.bin`（`ECDICT`），并已更新所有声明、CLI-scoped `release/notices/sources/SOURCES.json` 与二进制载荷守卫。
- **暂未升版、暂未打 tag、暂未推送远端发布**：当前版本仍维持 `1.0.0`（绝不触碰已发布的 `v1.0.0` 资产），待 `../frequency-list/` 完成 F1 并同步 `frequency.bin` 后，再统一升版发布新的不可变版本（如 `v1.0.1` / `v1.1.0`）并更新 WinGet PR #504965。

## K1 验证状态与关键指纹

- `tools/export_data.py --check` & `tools/verify_data.py`：全量 50,335 词 / 7 字段 / 24 分类 / 209,759 成员 / 10,620 频率词与已安装 Python `1.0.0` 零差异；
  - `lexicon.bin`: 5,509,912 B (`936b100f4a8c939938a1e9aba0454cdc9ca3d410aea636f6eadc7e2dcc38b6e3`)
  - `meaning.bin`: 4,358,411 B (`269db06b847c26e73388cddaa6dc05788ed55bd04b14877db8c5b3ed293a6a54`)
  - `categories.bin`: 1,041,012 B (`5bb27170343c32d6f4429de84759f8133a5595210986ec5b9d07dc1edb49558a`)
  - `frequency.bin`: 200,272 B (`4134f7acb8b42fe06f8e6390f97fa01f19d22094a46c3455acc155680177aa74`，未变)
- Python 单元测试：`tests/test_*.py` 全部 **107 项通过**。
- Rust 检查：`cargo fmt --all -- --check`、5 组 `clippy -D warnings`、`cargo doc`（全特性 + `--no-default-features`）、`lingose` 4 种特性组合测试、workspace 全量测试（133 项 + 7 项 doctest）、`lingose-cli` 29 项测试、`differential-probe` 与 `performance-probe` 编译检查全部通过。
- 打包与二进制载荷审计：
  - `tools/check_cli_package.py`（`.local/cli43-o7o4sje0/report.json`）：`lingose` `.crate` 4,020,722 B（< 5 MB 预算），原始数据 11,109,607 B（< 12 MB 预算），隔离 `current-cli.exe` 6,537,728 B（较原 ~11.4 MB 减少约 4.9 MB），25 项 CLI smoke 及零泄露检查通过；
  - `tools/check_cli_release.py` + `tools/package_cli_binary.py package/verify`（`.local/k1-release-20261214-103554/`）：Windows 独立归档 `lingose-v1.0.0-windows-x86_64.zip` 2,237,811 B（44 文件），`excluded_optional_library_resources = ["meaning.bin", "categories.bin"]`，`unresolved_provenance` 仅剩 Frequency List 1 项，`check_core_only_binary`（不含 `LNGCAT01`/`LNGMNG01`/`OXFORD_3000`/`OXFORD_5000`/`COCA_20000`/`CET4_CET6`/ECDICT 释义）与 16 项原生解压运行检查通过。

## 精确下一步

1. 在 `../frequency-list/` 中按照 `../frequency-list/TASK.md` 执行 F1，生成合规、可商用、可衍生再分发的英语词频表及完整来源/许可材料。
2. F1 完成后，先在 `../lingose-python` 替换频率表并导出新 `runtime.sqlite`，再回到本仓库同步导出新 `frequency.bin`、清空 `release/notices.json` 中的最后一项 `unresolved_provenance`，统一升级版本号发布新不可变版本（如 `v1.0.1` / `v1.1.0`）并更新 WinGet PR #504965。
