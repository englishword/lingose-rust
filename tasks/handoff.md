# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.1.0.md](todo_1.1.0.md)（关联 [todo_winget_compliance.md](todo_winget_compliance.md)；已完成的 `1.0.0` / `0.2.0` / `0.1.0` 计划保持原样）。
- **`1.1.0` 本地同步、合规收口与全量验证（`V1.1.0`–`V1.1.4`）已全部完成**：
  - 数据基线已同步至本机已安装 Python `lingose 1.1.0`（`runtime.sqlite` SHA-256 `b7b26c53...`，16,318,464 B），采用原厂 CC BY 4.0 `lingose-frequency` Top 5,000 词频表（12,048 词形、0 特殊多词键、`MAX_SKIP_TOP = 5000`，更大 `skip_top` 如 `5062` 仍兼容截断至 `5000`）。
  - K1 特性拆分保持完整：`lingose` 默认特性 `default = ["meaning", "categories"]` 保留全部 18 个公共 API；`lingose-cli` 以 `default-features = false` 物理排除 `meaning.bin`（ECDICT）与 `categories.bin`（`kind`）。
  - 随库 crate（`crates/lingose/third_party/google-books-ngram/CC-BY-3.0.txt`）与 CLI 发行归档（`release/notices/licenses/google-books-ngram/CC-BY-3.0.txt`）附带 verbatim CC BY 3.0 原文快照（19,467 B，SHA-256 `e6bc9e9c...`），`release/notices.json` 中 **`unresolved_provenance = []`**，活跃源码/文档/发行通知中已彻底清除旧 `Frequency List` 版权残留。
- **远端发布进展（`V1.1.5` 与 `V1.1.6` 全部完成）**：
  - `V1.1.5`：GitHub Actions `CLI release candidates` run `50451718089`（`e53cb10`）全部 12 项作业通过。
  - `V1.1.6`（crates.io）：`lingose 1.1.0`（`4,038,388` B，三方 SHA-256 `c797c05a72440b5a4e465c1d89b2bcce4f1c9c320d3351d33c82a738d4f205fe`，`docs.rs` `doc_status: true`）与 `lingose-cli 1.1.0`（`17,248` B，三方 SHA-256 `a917abe4217dd47865c30f8f36c29a18da20debad215a69821d68122df4d87cd`，`default_features: false`）均已发布并核验通过。
  - `V1.1.6`（GitHub Release `v1.1.0` & 消费验收）：Release ID `488828520`（CI run `50452285918` 全部 13 作业通过，收据 `docs/cli-github-release-1.1.0-verification.json`）；`tools/check_registry_consumer_110.py` 全量通过（`.local/v1165-4387c26c8e87/report.json`）。
  - **进行中（`V1.1.7`）**：基于正式 `v1.1.0` 资产更新 Scoop、Homebrew、Chocolatey、WinGet `1.1.0` 清单并运行四渠道 CI 验收，随后提交 Chocolatey `1.1.0` 与更新/回复 WinGet PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)（绝不触碰已发布的 `v1.0.0` 资产字节）。

## 1.1.0 验证状态与关键指纹

- 基线与向量：
  - `docs/reference-baseline-1.1.0.json`（SHA-256 `7a2e8090...`）、`docs/reference-baseline-1.1.0.md`
  - `tests/fixtures/python-api-1.1.0.json`（313 项，SHA-256 `b76bad28...`）
- 导出与独立校验（50,335 词 / 7 字段 / 24 分类 / 209,759 成员 / 12,048 频率词键零差异；独立 Python 逻辑摘要 `4a368a86...`）：
  - `lexicon.bin`: 5,509,912 B (`1696a96b8ab5e55470131e96cb1b8a198e3ce5129c48aef8ccee163a5926c898`)
  - `meaning.bin`: 4,358,411 B (`07aa7cb620cb2d32c3edcd79ac30be305298ddda70425bff0e2956f8a0b489fc`)
  - `categories.bin`: 1,041,012 B (`152d2bfaf80c8340260ff50e639b20fe58b145e155da6fb0872bdbcf937fd505`)
  - `frequency.bin`: 232,696 B (`c4ae83a5cbd1230bc078f27d1cb00d0e400cca334c90d297de8fe27696d2f3c5`)
  - 原始资源总计：`11,142,031` B（< 12,000,000 B 预算）
- 单测与代码检查：107/107 Python 单测、6 个向量生成器 `--check`、`cargo fmt --all -- --check`、5 组 `clippy -D warnings`、双模式 `cargo doc`、四特性组合 `lingose` 测试、workspace 全量测试与 7 项 doctest、两探针编译检查全部通过。
- 全量差分、性能与 CLI 进程：
  - `docs/correctness-regression-verification-1.1.0.json`（隔离 7 二进制全通过）
  - `docs/full-differential-verification-1.1.0.json`（**1,862,691** 完整结果零差异）
  - `.local/p42-performance-apu05z5z/report.json`（全部固定预算通过，0 失败；冷启中位 25.5 ms，100k 词标注 `0/1000/5000` 中位 113.3/131.0/117.7 ms）
  - `docs/cli-process-verification-1.1.0.json`（26 场景 / 182 进程全输出匹配）
- 打包与 Windows 发行归档预检：
  - `.local/cli43-m0uym230/report.json`：`lingose-1.1.0.crate` 44 文件 / `4,038,338` B（SHA-256 `93dd4e76...`，< 5 MB 预算，`cargo publish -p lingose --dry-run --locked --all-features` 同字节），隔离 18 API + 25 CLI smoke + 核心二进制守卫通过；
  - `.local/v110-release-20261219-004606/`：`lingose-v1.1.0-windows-x86_64.zip` `2,255,702` B / 45 文件（含 `CC-BY-3.0.txt`、`unresolved_provenance = []`、`lingose.exe` `6,569,984` B），`check_core_only_binary` 与 16/16 解压原生运行通过。

## 精确下一步

待用户确认远端推送与发布后依次执行：
1. **V1.1.5**：推送 `main`（去掉 `[skip ci]` 或手动触发 `CLI release candidates`），在 GitHub Actions 验收 `MSRV 1.85.0`、五平台原生构建/测试/精简二进制守卫与无源码下载归档运行。
2. **V1.1.6**：按 `lingose 1.1.0` → crates.io 索引/`docs.rs` → `lingose-cli 1.1.0` 注册表打包/dry-run/发布 → 推送 `v1.1.0` tag 发布五平台公开 GitHub Release → 新增并运行 `tools/check_registry_consumer_110.py` 全量验收。
3. **V1.1.7**：基于 `v1.1.0` 正式资产更新 Scoop、Homebrew、Chocolatey、WinGet `1.1.0` 清单（保留 `0.2.0`/`1.0.0` 不动），CI 四渠道原生验收、上传 Chocolatey `1.1.0`，并更新与逐条回复 WinGet PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)。
