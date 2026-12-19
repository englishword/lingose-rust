# WinGet 政策 2.2 合规改造计划（K1 + F1 + 新不可变版本）

背景：[microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 审核中 `denelon` 指出两项合规问题：
1. `lingose.com/about/` 与仓库/manifest 许可声明不一致（用户已将官网更新为 CC BY 4.0 对齐）；
2. `Frequency List`（原件 `Frequency List.xlsx` 为 `CC BY-NC-ND 4.0`）与 `kind` 外部分类词表缺少覆盖转换提取与打包再分发的合规许可（WinGet Policy 2.2）。

已确认采用 **F1 + K1** 方案；历史 [1.0.0 执行计划](todo_1.0.0.md) 与已发布的 `v1.0.0` 资产/收据原样保留，绝不覆盖 `v1.0.0` URL 下的字节。

## 任务清单

- [x] **F1.0 编写 F1 任务规格**：在 `../frequency-list/TASK.md` 写明合规词频表的许可要求（允许商用、衍生与打包再分发，与 CC BY 4.0 兼容）、`NUMBER,LEMMA,INFLECTIONS` 格式契约、ASCII 小写键约束、质量验收标准及交付物清单。
- [x] **K1 剔除 CLI 中未使用的 `kind` 与 `meaning` 数据**：
  - 将 `crates/lingose/data/` 拆分为零重复的 4 个二进制资源：`lexicon.bin`（`LNGIDX01` v1 核心字段：word/IPA/IPS/ISM/IPSM/root_lemma/annotation_state）、`meaning.bin`（`LNGMNG01` v1，可选 `meaning` feature）、`categories.bin`（`LNGCAT01` v1，可选 `categories` feature）、`frequency.bin`（`LNGIDX01` v1）；
  - `crates/lingose` 新增 `default = ["meaning", "categories"]`，保持库默认 18 个公共 API、行为与 P2.1 逻辑摘要（`2a07c5d1...`）完全不变；
  - `crates/lingose-cli` 切换为 `lingose = { ..., default-features = false }`，编译期物理排除 `categories.bin` 与 `meaning.bin`；
  - 更新 `crates/lingose/SOURCES.md`、`crates/lingose-cli/SOURCES.md`、`release/SOURCES.md`、`release/notices/sources/SOURCES.json` 与 `release/notices.json`（移除 CLI 归档中不再适用的 `ECDICT` 与 `UPSTREAM-SOURCES.md`，`unresolved_provenance` 仅剩待 F1 替换的 Frequency List 一项）；
  - 在 `tools/check_cli_release.py`、`tools/package_cli_binary.py` 与 `tools/check_cli_package.py` 增加 `check_core_only_binary` 字节守卫，并通过全套 Rust 四组合测试、107 项 Python 单测、独立 `.crate` 打包与 Windows 发行 zip 端到端验收。
- [x] **F1 在 `../lingose-frequency/` 完成合规英语词频表构建与验收**：已构建并发布 CC BY 4.0 `lingose-frequency`（Top 5,000 连续排名、12,048 词形，源自 CC BY 3.0 Google Books Ngram v3 / `orgtre/google-books-ngram-frequency`），附完整 `SOURCES.md`、`dist/manifest.json` 与 `licenses/CC-BY-3.0.txt`。
- [x] **上游与下游同步 F1 词频表（1.1.0）**：`../lingose-python` 已发布 `1.1.0` 至 PyPI 且本机 pip 已更新至 `1.1.0`；`lingose-rust` 已完成 `V1.1.0`–`V1.1.4` 全部同步与本地验收（导出新 `frequency.bin`、随包附带 `CC-BY-3.0.txt`、`release/notices.json` 中 `unresolved_provenance: []`，全量 1,862,691 差分零差异、性能/打包/Windows 发行 zip 全部通过）。
- [x] **发布新不可变版本 `1.1.0` 并更新 WinGet PR #504965**：已完成 crates.io `lingose 1.1.0` / `lingose-cli 1.1.0` 发布、公开五平台 GitHub Release `v1.1.0`（Release ID `488828520`，`v1.0.0` 资产字节零改动）、四渠道原生 CI 验收（Run `50453465153`），并将 [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 更新至 `1.1.0`（提交 `b58d8700`）并逐条回复 `denelon`（`#issuecomment-7862304685`）；当前等待 WinGet 自动验证与维护者审核合并。
