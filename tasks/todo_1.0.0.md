# Lingose Rust 1.0.0 同步、发布与全渠道更新执行计划

行为依据：[TASK.md](../TASK.md)、[TASK_CLI.md](../TASK_CLI.md)。开发约束：[AGENTS.md](../AGENTS.md)。恢复点：[handoff.md](handoff.md)。

目标：同步本机已安装的 Python `lingose 1.0.0`（`runtime.sqlite`）数据至 `lingose 1.0.0` 与 `lingose-cli 1.0.0`，上线 crates.io、发布五平台公开 GitHub Release `v1.0.0`，并完成 Scoop、Homebrew、Chocolatey、WinGet 四个渠道的 1.0.0 更新、CI 原生验收及外部社区提交。

历史 [0.1.0 执行计划](todo.md) 与 [0.2.0 执行计划](todo_CLI.md) 原样保留，不修改或覆盖历史发布收据、旧消费者脚本或旧版清单。

## 已确认的接口与边界

- 两包版本统一 `1.0.0`，Release 标签 `v1.0.0`，沿用 edition 2024、MSRV 1.85（MSRV 在 CI 验证）。
- **保持现有 Rust 库公共 API 与 `LNGIDX01` v1 二进制镜像布局不变**，不新增 `rank()` 或 `lookup()`，仅同步 Python `1.0.0` 词库数据、排序与元数据。
- **保持 `lingose-cli` 的 6 个固定查询字段不变**（`word`、`ipa`、`ips`、`ism`、`ipsm`、`root_lemma`），`annotate` 与退出码契约不变。
- 上游数据源切换为已安装 Python `lingose 1.0.0` 包内只读 `runtime.sqlite`（`user_version=1`、`format_version=1`），导出时保留原字节级不可变保护与完整验证。
- 外部发布（crates.io、GitHub Release `v1.0.0`、Chocolatey 1.0.0 push、WinGet 1.0.0 PR）前均核对实时远端状态与凭据，绝不将令牌写入仓库、日志或交接文件。

## V1.0：文档与计划准备

- [x] V1.0 建立 `tasks/todo_1.0.0.md`，更新根 `AGENTS.md` 与 `tasks/handoff.md` 恢复点；保留历史 0.1.0/0.2.0 计划与收据不动。

## V1.1：Python 1.0.0 基线审计与向量采集

- [x] V1.1 升级 `tools/reference.py`、`tools/audit_reference.py` 与 `tools/capture_api_vectors.py` 以只读读取已安装 Python `1.0.0` 的 `runtime.sqlite`。
  - 产出：`docs/reference-baseline-1.0.0.json`（SHA-256 `e483eece...`）、`docs/reference-baseline-1.0.0.md`、`tests/fixtures/python-api-1.0.0.json`（311 项，SHA-256 `47a1eb72...`）；保留旧 0.2.0 基线文件不变。
  - 验收：`audit_reference.py --check`、`capture_api_vectors.py --check`、7 项 `test_reference.py` 与 9 项 `test_api_vectors.py` 全部通过。

## V1.2：数据导出、独立验证与测试向量重建

- [x] V1.2 升级 `tools/export_data.py`、`tools/verify_data.py` 与全部向量生成器，导出 1.0.0 数据并重建 Rust 派生测试向量。
  - 产出：`crates/lingose/data/{lexicon.bin,frequency.bin,manifest.json,SOURCES.json,UPSTREAM-SOURCES.md}`、`crates/lingose/src/data_meta.rs` 及 11 个派生向量测试文件；更新 `cache_tests.rs` 独立 Python 逻辑摘要（`2a07c5d1...`）。
  - 验收：`export_data.py --check`、`verify_data.py` 全量 50,335 词/24 分类/10,620 频率词比对、36 项 Python 单元测试、6 个向量生成器 `--check` 及 `cargo test -p lingose`（102 项 Rust + 7 项文档测试）全部通过。

## V1.3：Workspace 升级至 1.0.0、测试与文档/工具适配

- [x] V1.3 将 `crates/lingose` 与 `crates/lingose-cli` 升级至 `1.0.0`（同步 `Cargo.lock` 与探针锁文件），适配库/CLI 测试、README/API/来源声明及发布/打包/差分/性能工具与 `release/` 清单。
  - 验收：workspace 131 项 Rust 测试、7 项文档测试、`fmt`、`clippy -D warnings`、`doc` 和 105 项 Python 回归全部通过。

## V1.4：全量回归、差分、性能与本地打包预检

- [x] V1.4 执行全量 50,335 词差分（含全部 24 分类词表和长文本标注）、性能与内存复核、CLI 进程测试、`lingose 1.0.0` 真实 `.crate` 打包与 dry-run、以及隔离 CLI 候选验证。
  - 产出：`docs/correctness-regression-verification-1.0.0.json`、`docs/full-differential-verification-1.0.0.json`、`docs/cli-process-verification-1.0.0.json`；性能原始报告 `.local/p42-performance-m70jwy7m/report.json`；打包收据 `.local/cli43-wzyih87c/report.json`。
  - 验收：隔离回归 7 二进制通过；全量差分 **1,862,690** 个结果零差异；性能全部固定预算通过（0 失败）；CLI 26 场景 / 182 进程全文一致；`lingose-1.0.0.crate` 41 文件 / 4,063,901 字节（SHA-256 `2bea728a...`），隔离消费 + 25 项 CLI smoke + `cargo publish -p lingose --dry-run --locked` 同字节通过。

## V1.5：GitHub Actions 五平台构建与 MSRV 1.85 验收

- [x] V1.5 更新 `.github/workflows/cli-release.yml`（含 `v1.0.0` 与 MSRV `1.85.0` 验证 job），推送并在主分支运行候选构建，验收五平台原生测试、下载后运行及 MSRV 1.85 通过。
  - 验收：提交 `454d6afa592b2c02e9cbba98ac26cfe6d53fa05a`，GitHub Actions Run `49053831306`（`CLI release candidates`）12 个候选验证 job 全部 `success`（`MSRV 1.85.0 (ubuntu-24.04)`、5 个原生 build/test/smoke/package、5 个无源码下载归档原生运行校验、1 个五平台聚合与 `SHA256SUMS` 生成；`Publish verified v1.0.0 Release` 按预期 `skipped`）。

## V1.6：正式发布 crates.io 与 GitHub Release v1.0.0

- [x] V1.6.1 发布前实时核对 crates.io 与 GitHub 条件。
  - 验收：`lingose 1.0.0` 与 `lingose-cli 1.0.0` 发布前均返回 404，两包 owner 均为 `Prefee`；仓库 `englishword/lingose-rust` 为 `public`，`gh` 具备 `repo`/`workflow` 权限。
- [x] V1.6.2 发布 `lingose 1.0.0` 至 crates.io 并验证索引、归档 SHA-256、docs.rs 与注册表依赖可解析。
  - 验收：`cargo publish -p lingose --locked` 发布成功；`4,063,909` 字节，API / 稀疏索引 / CDN 下载 SHA-256 三方一致为 `49ba90af1a9f590b18095bff4e3edc5b5498693978ffd9777f87ab1ae24acf94`（`yanked: false`）；`docs.rs` 构建成功（`doc_status: true`）。
- [x] V1.6.3 使用注册表 `lingose 1.0.0` 完成 `lingose-cli 1.0.0` 真实打包、dry-run 并发布至 crates.io。
  - 验收：`cargo package -p lingose-cli --list/--locked` 与 `cargo publish -p lingose-cli --dry-run --locked` 均从 crates.io 解析并编译 `lingose v1.0.0`（规范化 `Cargo.toml` 无 `path` 依赖）；`cargo publish -p lingose-cli --locked` 发布成功，`16,623` 字节 / 8 文件，API / 稀疏索引 / CDN 下载 SHA-256 三方一致为 `03e435c4c4eab6c47901c9a797ee39262dcec16b7e9765d0dc4e4701006217ea`（`yanked: false`）。
- [x] V1.6.4 推送 `v1.0.0` tag，由 GitHub Actions 自动构建并发布公开 GitHub Release `v1.0.0`（五平台资产 + `SHA256SUMS`）。
  - 验收：提交 `88ccbf3`、标签 `v1.0.0`，GitHub Actions Run `49056754844` 全部 13 个 job（含 `MSRV 1.85.0`、五平台原生 build/download/aggregate 及 `Publish verified v1.0.0 Release`）通过；公开 Release `v1.0.0`（ID `480026775`，`https://github.com/englishword/lingose-rust/releases/tag/v1.0.0`）全部 6 个资产匿名下载校验与 `SHA256SUMS` 一致，收据写入 `docs/cli-github-release-1.0.0-verification.json`。
- [x] V1.6.5 运行 `tools/check_registry_consumer_100.py`，在仓库外全新 Cargo cache 验证注册表安装、离线复跑及 Release 下载运行。
  - 验收：`.local/v165-bb3ba92e8d9c/report.json`（`status: registry_and_release_accepted`）：两套空 Cargo cache 在线/离线编译 `lingose = "=1.0.0"`（18 API 全通过）、在线/离线 `cargo install lingose-cli --version 1.0.0 --locked` 及公开 `v1.0.0` Windows Release 二进制运行（合计 75 项 CLI 场景 + 2 项库运行）全部通过。

## V1.7：Scoop、Homebrew、Chocolatey、WinGet 1.0.0 更新与验收

- [x] V1.7.1 基于正式 `v1.0.0` 资产与 `SHA256SUMS` 更新 `bucket/lingose.json`、`Formula/lingose.rb`、`packaging/chocolatey/`、`packaging/winget/manifests/l/Lingose/Lingose/1.0.0/`、`.github/workflows/package-channels.yml`、`tools/check_package_channels.py` 和 `tools/push_chocolatey_with_response.ps1`。
  - 验收：保留 `packaging/winget/manifests/l/Lingose/Lingose/0.2.0/` 不动；本地 `winget validate` 通过；`choco pack` 生成 `.local/community-submit-prep/lingose.1.0.0.nupkg`（3,196 字节，SHA-256 `8e141961...`，无内嵌 exe）；提交 `6d79b46` 推送至 `origin/main`。
- [x] V1.7.2 运行 GitHub Actions `Package channel acceptance`，在 Windows 与 macOS Intel/Apple Silicon 原生验收四个渠道。
  - 验收：Run `49057578734`（commit `6d79b46`）全部 3 个 job（`WinGet then Scoop then Chocolatey`、`Homebrew (macos-15-intel)`、`Homebrew (macos-15)`）全部 `success`。Scoop（`lingose/lingose`）与 Homebrew（`englishword/lingose/lingose`）已直接上线 `1.0.0`。
- [x] V1.7.3 打包并提交 Chocolatey `1.0.0` 至社区源，记录状态；实时核查 WinGet PR #457881 后提交 WinGet `1.0.0` PR，更新最终 README、文档与交接。
  - WinGet：已同步 `Prefee/winget-pkgs` fork，通过 `wingetcreate submit` 提交 `1.0.0` PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)（`license/cla` 及 01–07 检查已通过，安装验证执行中），并按用户确认关闭旧 `0.2.0` PR #457881（附新 PR 链接）。
  - Chocolatey：已通过 `.\tools\push_chocolatey_with_response.ps1` 成功上传 `lingose.1.0.0.nupkg`（`HTTP 201 Created`），当前在 <https://community.chocolatey.org/packages/lingose/1.0.0> 等待社区审核上架（切勿重复 push）。
  - 文档：已更新 `README.md`、`docs/cli-package-channels.md`、`docs/cli-community-submission_cn.md` 与 `tasks/handoff.md`。
