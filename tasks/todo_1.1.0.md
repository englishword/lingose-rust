# Lingose Rust 1.1.0 同步、合规收口与全渠道更新执行计划

行为依据：[TASK.md](../TASK.md)、[TASK_CLI.md](../TASK_CLI.md)、[todo_winget_compliance.md](todo_winget_compliance.md)。开发约束：[AGENTS.md](../AGENTS.md)。恢复点：[handoff.md](handoff.md)。

目标：同步本机已安装的 Python `lingose 1.1.0`（`runtime.sqlite`，集成合规 CC BY 4.0 `lingose-frequency` Top 5,000 词频表）至 `lingose 1.1.0` 与 `lingose-cli 1.1.0`，保持 K1 拆分（`lingose-cli` 以 `default-features = false` 物理排除 `meaning.bin` 与 `categories.bin`），随包提供 Google Books Ngram `CC-BY-3.0.txt` 原文快照并清空 `release/notices.json` 中的 `unresolved_provenance`，完成全量验证后发布 `1.1.0` 至 crates.io、公开五平台 GitHub Release `v1.1.0`、更新四渠道清单并回复 WinGet PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)。

历史 [0.1.0](todo.md)、[0.2.0](todo_CLI.md)、[1.0.0](todo_1.0.0.md) 执行计划及全部历史基线、收据、旧消费者脚本与已发布 `v0.2.0`/`v1.0.0` 资产原样保留，绝不覆盖。

## 已确认的接口与边界

- 两包版本统一 `1.1.0`，Release 标签 `v1.1.0`，沿用 edition 2024、MSRV 1.85（MSRV 在 CI 验证）。
- **保持现有 Rust 库 18 个公共 API、K1 默认特性拆分（`default = ["meaning", "categories"]`）与 `LNGIDX01`/`LNGMNG01`/`LNGCAT01` v1 二进制布局不变**，不新增 `rank()` 或 `lookup()`。
- **保持 `lingose-cli` 6 字段查询契约、`annotate` 与退出码契约及 `default-features = false` 核心精简构建不变**。
- 上游数据源切换为本机已安装 Python `lingose 1.1.0` 包内只读 `runtime.sqlite`（`format_version=1`、`frequency_max_rank=5000`、50,335 词 / 24 分类 / 209,759 成员 / 12,048 频率词键 / 0 特殊多词频率键）。`skip_top` 上限由 `5062` 更新为 `5000`（更大整数仍被接受并按 `5000` 截断）。
- 随库 crate（`crates/lingose/third_party/google-books-ngram/CC-BY-3.0.txt`）与 CLI 发行归档（`release/notices/licenses/google-books-ngram/CC-BY-3.0.txt`）随包附带 verbatim CC BY 3.0 许可原文，清空 `release/notices.json` 的 `unresolved_provenance`。
- 外部发布（crates.io、GitHub Release `v1.1.0`、Scoop/Homebrew/Chocolatey/WinGet 更新）前核对实时远端状态与用户确认，绝不将令牌写入仓库、日志或交接文件。

## V1.1.0：文档与计划准备

- [x] V1.1.0 建立 `tasks/todo_1.1.0.md`，更新根 `AGENTS.md` 与 `tasks/todo_winget_compliance.md`、`tasks/handoff.md`；保留历史计划与收据不动。

## V1.1.1：Python 1.1.0 基线审计与向量采集

- [x] V1.1.1 更新 `tools/reference.py`、`tools/audit_reference.py` 与 `tools/capture_api_vectors.py` 以只读审计已安装 Python `1.1.0` 的 `runtime.sqlite`（`frequency_max_rank = 5000`）。
  - 产出：`docs/reference-baseline-1.1.0.json`（SHA-256 `7a2e8090...`）、`docs/reference-baseline-1.1.0.md`、`tests/fixtures/python-api-1.1.0.json`（313 项，SHA-256 `b76bad28...`），保留 `0.2.0` 与 `1.0.0` 历史基线文件不变。
  - 验收：`audit_reference.py --check`、`capture_api_vectors.py --check`、7 项 `test_reference.py` 与 9 项 `test_api_vectors.py` 全部通过。

## V1.1.2：数据导出、独立验证与测试向量重建

- [x] V1.1.2 附带 `crates/lingose/third_party/google-books-ngram/CC-BY-3.0.txt`，更新 `tools/export_data.py`、`tools/verify_data.py` 与全部向量生成器，导出 `1.1.0` 拆分数据并重建 Rust 派生测试向量。
  - 产出：`crates/lingose/data/{lexicon.bin,meaning.bin,categories.bin,frequency.bin,manifest.json,SOURCES.json,UPSTREAM-SOURCES.md}`、`crates/lingose/src/data_meta.rs`、`crates/lingose/third_party/google-books-ngram/CC-BY-3.0.txt` 及 11 个派生向量测试文件；更新 `cache_tests.rs` 独立 Python 逻辑摘要（`4a368a86...`）与 `MAX_SKIP_TOP = 5000` 断言。
  - 验收：`export_data.py --check`、`verify_data.py` 全量 50,335 词/24 分类/12,048 频率词零差异、37 项导出/校验 Python 单测、6 个向量生成器 `--check` 及 `cargo test -p lingose` 四特性组合 + workspace + doctest 全部通过。

## V1.1.3：Workspace 升级至 1.1.0、合规声明、文档与工具适配

- [x] V1.1.3 将 `crates/lingose` 与 `crates/lingose-cli` 升级至 `1.1.0`（同步 `Cargo.lock` 与探针锁文件），更新全部 README/API/SOURCES、`release/notices/`（含 `CC-BY-3.0.txt` 与清空 `unresolved_provenance: []`）、新增 `release/notes-v1.1.0.md` 与 `tools/package_consumer_110.rs`，更新发布/打包/差分/性能工具与 `.github/workflows/cli-release.yml`。
  - 验收：workspace `fmt`、5 组 `clippy -D warnings`、双模式 `cargo doc`、7 项 doctest、两探针编译检查、107 项 Python 单元测试及活跃文件零旧版权残留审计全部通过。

## V1.1.4：全量回归、差分、性能与本地打包/发行预检

- [x] V1.1.4 执行全量 50,335 词差分（含 24 分类与长文本标注）、性能与内存复核、CLI 进程测试、`lingose 1.1.0` 真实 `.crate` 打包与 dry-run、隔离 CLI 候选验证、以及 Windows 本地发行包 `package`/`verify`（含 `check_core_only_binary` 与零未决来源校验）。
  - 产出：`docs/correctness-regression-verification-1.1.0.json`、`docs/full-differential-verification-1.1.0.json`、`docs/cli-process-verification-1.1.0.json`；性能报告 `.local/p42-performance-apu05z5z/report.json`；打包收据 `.local/cli43-m0uym230/report.json`；Windows 发行预检 `.local/v110-release-20261219-004606/`（不覆盖历史 `0.2.0`/`1.0.0` 证据）。
  - 验收：隔离回归 7 二进制通过；全量差分 **1,862,691** 个结果零差异；性能与内存全部固定预算通过（0 失败，100k 词标注 `skip_top=0/1000/5000` 中位 `113.3/131.0/117.7 ms`）；CLI 26 场景 / 182 进程全文一致；`lingose-1.1.0.crate` 44 文件 / `4,038,338` 字节（SHA-256 `93dd4e76...`，`--dry-run` 同字节），原始数据 `11,142,031` 字节（< 12 MB），隔离 18 API + 25 CLI smoke + 二进制剔除检查通过；Windows `lingose-v1.1.0-windows-x86_64.zip` `2,255,702` 字节 / 45 文件（含 `CC-BY-3.0.txt`、`unresolved_provenance: []`、`lingose.exe` `6,569,984` 字节）、`check_core_only_binary` 与 16/16 解压原生运行通过。

## V1.1.5：GitHub Actions 五平台构建与 MSRV 1.85 验收（需远端推送）

- [x] V1.1.5 推送 `main` 并在 GitHub Actions 运行 `CLI release candidates`（run `50451718089`、`e53cb10`）验收 `MSRV 1.85.0`、五平台原生构建/测试/精简二进制守卫、无源码下载归档运行与汇总，全部 12 项候选作业通过（`Publish verified v1.1.0 Release` 按预期跳过）。

## V1.1.6：正式发布 crates.io 与 GitHub Release v1.1.0（需用户确认）

- [x] V1.1.6 核对实时远端状态后依次发布 `lingose 1.1.0` → 校验索引与 `docs.rs` → 注册表打包/dry-run 并发布 `lingose-cli 1.1.0` → 推送 `v1.1.0` tag 发布五平台公开 Release → 运行 `tools/check_registry_consumer_110.py` 全量注册表与 Release 验收并留证。
  - crates.io：`lingose 1.1.0`（`4,038,388` B，API/稀疏索引/CDN 三方 SHA-256 `c797c05a72440b5a4e465c1d89b2bcce4f1c9c320d3351d33c82a738d4f205fe`，`yanked: false`，`docs.rs` `doc_status: true`）；`lingose-cli 1.1.0`（`17,248` B，三方 SHA-256 `a917abe4217dd47865c30f8f36c29a18da20debad215a69821d68122df4d87cd`，`yanked: false`，`lingose` 依赖 `^1.1.0` 且 `default_features: false`）。
  - 公开 GitHub Release `v1.1.0`（`042ec90`，Release ID `488828520`，CI run `50452285918` 全部 13 作业通过）：全部 6 个资产匿名下载校验并留证于 `docs/cli-github-release-1.1.0-verification.json`（5 平台归档均验证 `unresolved_provenance: []` 与 `licenses/google-books-ngram/CC-BY-3.0.txt`）。
  - 注册表与公开 Release 消费验收：`tools/check_registry_consumer_110.py` 通过（收据 `.local/v1165-4387c26c8e87/report.json`，在线/离线独立空 Cargo home 库消费 18 API、`cargo install lingose-cli --version 1.1.0 --locked`、精简二进制守卫与 75 项 CLI/Release 场景全部通过）。

## V1.1.7：四渠道 1.1.0 更新与 WinGet PR #504965 收口（需用户确认）

- [x] V1.1.7 基于正式 `v1.1.0` 资产更新 Scoop、Homebrew、Chocolatey、WinGet `1.1.0` 清单（保留 `0.2.0` 与 `1.0.0` 清单不变），完成 CI 原生验收、Chocolatey 1.1.0 上传，并更新/回复 WinGet PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)。
  - [x] 四渠道 `1.1.0` 清单与工具更新（提交 `5e06db6`）：`bucket/lingose.json`、`Formula/lingose.rb`、`packaging/chocolatey/`、`packaging/winget/manifests/l/Lingose/Lingose/1.1.0/`（保留 `0.2.0/` 与 `1.0.0/` 不动）、`.github/workflows/package-channels.yml`、`tools/check_package_channels.py`、`tools/push_chocolatey_with_response.ps1`。本地 `winget validate`、`choco pack`（`.local/community-submit-prep/lingose.1.1.0.nupkg`，3,195 B，SHA-256 `8c5170ad...`，纯下载型）及 107/107 Python 单测通过。
  - [x] 四渠道原生 CI 验收：`Package channel acceptance` run `50453465153`（`5e06db6`）全部 3 个平台作业（`WinGet then Scoop then Chocolatey`、`Homebrew (macos-15-intel)`、`Homebrew (macos-15)`）全部 `success`；Scoop 与 Homebrew 已上线 `1.1.0`。
  - [x] WinGet PR #504965 更新与回复：已将 `Prefee/winget-pkgs` 分支快进更新至 `1.1.0` 3 份清单（提交 `b58d8700`，标题更新为 `New package: Lingose.Lingose version 1.1.0`，`license/cla` 及步骤 01–07 均已通过，`Needs-Author-Feedback`/`No-Recent-Activity` 标签已清除），并发表逐条回复（`#issuecomment-7862304685`）响应 `denelon` 的两项合规意见；待步骤 08–10 安装验证及维护者审核合并。
  - [x] Chocolatey `1.1.0` 上传与文档收口：已通过 `.\tools\push_chocolatey_with_response.ps1` 成功上传 `.local\community-submit-prep\lingose.1.1.0.nupkg`（返回 **`HTTP 201 Created`**），<https://community.chocolatey.org/packages/lingose/1.1.0> 已返回 HTTP 200 进入社区审核队列（切勿重复 push）；最终文档与交接已同步更新。
