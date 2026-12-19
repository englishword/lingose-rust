# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.1.0.md](todo_1.1.0.md)（关联 [todo_winget_compliance.md](todo_winget_compliance.md)；已完成的 `1.0.0` / `0.2.0` / `0.1.0` 计划保持原样）。
- **`1.1.0` 同步、合规收口、全量验证、crates.io 双包、公开 GitHub Release `v1.1.0`、四渠道原生 CI 验收与 WinGet PR #504965 更新回复已全部完成**；仅剩用户本机交互输入隐藏 API key 上传 Chocolatey `1.1.0`（以及跟踪 WinGet PR #504965 / Chocolatey 审核合并）。

## 1.1.0 已完成远端发布与验收状态

- **V1.1.5（CI 候选与 MSRV 1.85）**：`CLI release candidates` run `50451718089`（`e53cb10`）12/12 作业通过（MSRV `1.85.0`、五平台原生构建/测试/核心精简二进制守卫、无源码下载归档运行与汇总）。
- **V1.1.6（crates.io & 公开 GitHub Release `v1.1.0`）**：
  - `lingose 1.1.0`：`4,038,388` B，API/稀疏索引/CDN 三方 SHA-256 `c797c05a72440b5a4e465c1d89b2bcce4f1c9c320d3351d33c82a738d4f205fe`，`yanked: false`，`docs.rs` `doc_status: true`。
  - `lingose-cli 1.1.0`：`17,248` B，三方 SHA-256 `a917abe4217dd47865c30f8f36c29a18da20debad215a69821d68122df4d87cd`，`yanked: false`，`lingose` 依赖 `^1.1.0` 且 `default_features: false`。
  - 公开 GitHub Release `v1.1.0`：标签提交 `042ec90`，Release ID `488828520`，CI run `50452285918` 全部 13 作业通过；全部 6 个资产匿名下载校验并留证于 `docs/cli-github-release-1.1.0-verification.json`（Windows ZIP `2,255,865` B，SHA-256 `2679ad2c...`，5 平台归档均验证 `unresolved_provenance: []` 与 `licenses/google-books-ngram/CC-BY-3.0.txt`；历史 `v1.0.0` 资产未改动）。
  - 注册表与公开 Release 消费验收：`tools/check_registry_consumer_110.py` 通过（收据 `.local/v1165-4387c26c8e87/report.json`，在线/离线空 Cargo home 18 API 库消费、`cargo install lingose-cli --version 1.1.0 --locked`、精简二进制守卫与 75 项 CLI/Release 场景全部通过）。
- **V1.1.7（四渠道更新与 WinGet PR #504965）**：
  - 四渠道 `1.1.0` 清单与工具已更新推送（`5e06db6`），`Package channel acceptance` run `50453465153` 全部 3 平台作业（Windows WinGet/Scoop/Chocolatey、macOS Intel Homebrew、macOS Apple Silicon Homebrew）通过；Scoop（`lingose/lingose`）与 Homebrew（`englishword/lingose/lingose`）已直接上线 `1.1.0`。
  - WinGet PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 已原位快进更新至 `1.1.0` 清单（`Prefee/winget-pkgs` 提交 `b58d8700`，标题更新为 `New package: Lingose.Lingose version 1.1.0`，`license/cla` 通过），并已逐条回复 `denelon`（`#issuecomment-7862304685`）；等待微软自动化验证与审核合并。
  - Chocolatey `1.1.0` 已打包 `.local\community-submit-prep\lingose.1.1.0.nupkg`（3,195 B，SHA-256 `8c5170ad5a58939d80a2058e7528c5ca223fa7951e53663b72f6a054eb5140e8`，纯下载型，无内嵌 exe），`tools/push_chocolatey_with_response.ps1` 默认路径已指向该包。

## 精确下一步

1. 用户在本地 PowerShell 手动执行以下命令输入隐藏 Chocolatey API key 完成 `1.1.0` 上传（切勿将密钥写入仓库或聊天）：
   ```powershell
   Set-Location 'E:\git\claude\words\lingose-rust'
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File '.\tools\push_chocolatey_with_response.ps1'
   ```
2. 上传返回 `HTTP 201 Created` 后，在 `tasks/todo_1.1.0.md`、`README.md`、`docs/cli-package-channels.md` 与 `docs/cli-community-submission_cn.md` 回填上传状态并勾选完成 `V1.1.7`。
3. 跟踪 WinGet PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 的自动化检查与 `denelon` 审核结果，以及 <https://community.chocolatey.org/packages/lingose/1.1.0> 审核进度。
