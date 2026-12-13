# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。已完成 **V1.0–V1.6**（`lingose 1.0.0` 与 `lingose-cli 1.0.0` 正式上线 crates.io、`docs.rs` 已构建 `lingose 1.0.0`、公开 GitHub Release `v1.0.0` ID `480026775` 发布且 6 个资产匿名下载核验通过、全新 Cargo 缓存注册表消费与 Release 运行验收 `.local/v165-bb3ba92e8d9c/report.json` 通过）。
- 当前进入 **V1.7**：基于公开 Release `v1.0.0` 正式资产更新 Scoop、Homebrew、Chocolatey、WinGet 四渠道清单与校验工具，推送后运行 GitHub Actions `Package channel acceptance` 原生验收，并推进 Chocolatey `1.0.0` 社区提交与 WinGet `1.0.0` PR。

## 关键身份（1.0.0）

- Python `1.0.0` 基线：`docs/reference-baseline-1.0.0.json` (`e483eece73275a41ab3664a43a6e9798305ecab66ef2125235017a08481f5eed`)
- API 向量：`tests/fixtures/python-api-1.0.0.json` (`47a1eb728048f79bff852a758448f4b14c70c744216c0216c74d24f5b0ec600b`)
- `lexicon.bin`: 10,305,083 bytes (`afd4578d40f369064a5b3f7463e8ad471239de1502ec4fe6c084b677c2e8f239`)
- `frequency.bin`: 200,272 bytes (`4134f7acb8b42fe06f8e6390f97fa01f19d22094a46c3455acc155680177aa74`)
- crates.io `lingose 1.0.0`: 4,063,909 bytes (`49ba90af1a9f590b18095bff4e3edc5b5498693978ffd9777f87ab1ae24acf94`，docs.rs `doc_status: true`)
- crates.io `lingose-cli 1.0.0`: 16,623 bytes / 8 files (`03e435c4c4eab6c47901c9a797ee39262dcec16b7e9765d0dc4e4701006217ea`)
- GitHub Release `v1.0.0`: ID `480026775`，Run `49056754844`（commit `88ccbf3`），收据 `docs/cli-github-release-1.0.0-verification.json`
  - `windows-x86_64.zip`: `b5690f7cda12f424189626d90d0592341edceeafa33c0f7e621231908f6f651b`
  - `macos-aarch64.tar.gz`: `0f1f283e537f6edbba1f8aa13ad3096543a511361a314548d0b33a1c97c93c45`
  - `macos-x86_64.tar.gz`: `4262c127e5546b6ebd4362371fde23baf7370d6c959f98f975485b609381a608`
  - `linux-x86_64.tar.gz`: `849b4109ce84fed1bee42eb627a2474828e68728708ad7098f5e293199e9ca18`
  - `linux-aarch64.tar.gz`: `c57597db5c97e7b139961919a409b54dc7d3415a6f54c5a8b5bce50e05d15d65`
- 注册表消费验收：`tools/check_registry_consumer_100.py` → `.local/v165-bb3ba92e8d9c/report.json`
- 历史 `0.2.0` 渠道实时状态：Chocolatey `0.2.0` 已审核上架；WinGet [PR #457881](https://github.com/microsoft/winget-pkgs/pull/457881) 10 项检查与 CLA 已通过但仍 OPEN。

## 精确下一步

1. **V1.7.1**：更新 `bucket/lingose.json`、`Formula/lingose.rb`、`packaging/chocolatey/`、新增 `packaging/winget/manifests/l/Lingose/Lingose/1.0.0/`（保留 `0.2.0/`）、更新 `.github/workflows/package-channels.yml`、`tools/check_package_channels.py`、`tools/push_chocolatey_with_response.ps1`，推送至 `origin/main`。
2. **V1.7.2**：触发并验收 `Package channel acceptance` 工作流（Windows + macOS Intel/ARM 四渠道原生测试）。
3. **V1.7.3**：打包并提交 Chocolatey `1.0.0`；核查 WinGet PR #457881 状态后提交 WinGet `1.0.0` PR；更新最终 README/文档与 `walkthrough.md`。
