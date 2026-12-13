# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。已完成 **V1.0–V1.5** 及 **V1.6.1–V1.6.3**（`lingose 1.0.0` 与 `lingose-cli 1.0.0` 均已正式上线 crates.io 且 `docs.rs` 已构建 `lingose 1.0.0`）。
- 当前进入 **V1.6.4**：推送 `v1.0.0` 注释标签触发公开 GitHub Release `v1.0.0` 自动发布；随后运行 **V1.6.5**（`tools/check_registry_consumer_100.py` 全新缓存验收）并进入 **V1.7**（Scoop、Homebrew、Chocolatey、WinGet 四渠道 1.0.0 更新、原生 CI 验收及外部社区提交）。

## 关键身份（1.0.0）

- Python `1.0.0` 基线：`docs/reference-baseline-1.0.0.json` (`e483eece73275a41ab3664a43a6e9798305ecab66ef2125235017a08481f5eed`)
- API 向量：`tests/fixtures/python-api-1.0.0.json` (`47a1eb728048f79bff852a758448f4b14c70c744216c0216c74d24f5b0ec600b`)
- `lexicon.bin`: 10,305,083 bytes (`afd4578d40f369064a5b3f7463e8ad471239de1502ec4fe6c084b677c2e8f239`)
- `frequency.bin`: 200,272 bytes (`4134f7acb8b42fe06f8e6390f97fa01f19d22094a46c3455acc155680177aa74`)
- crates.io `lingose 1.0.0`: 4,063,909 bytes (`49ba90af1a9f590b18095bff4e3edc5b5498693978ffd9777f87ab1ae24acf94`，docs.rs `doc_status: true`)
- crates.io `lingose-cli 1.0.0`: 16,623 bytes / 8 files (`03e435c4c4eab6c47901c9a797ee39262dcec16b7e9765d0dc4e4701006217ea`)
- 性能收据：`.local/p42-performance-m70jwy7m/report.json`（全部固定预算通过）
- CI 候选验收：Run `49053831306`（commit `454d6afa592b2c02e9cbba98ac26cfe6d53fa05a`，五平台 build/download/aggregate + MSRV `1.85.0` 全通过）
- 历史 `0.2.0` 渠道实时状态：Chocolatey `0.2.0` 已审核上架；WinGet [PR #457881](https://github.com/microsoft/winget-pkgs/pull/457881) 10 项检查与 CLA 已通过但仍 OPEN。

## 精确下一步

1. **V1.6.4–V1.6.5**：推送不带 `[skip ci]` 的发布提交并打 `v1.0.0` 标签以触发 GitHub Actions 发布公开 Release `v1.0.0`，保存发布收据 `docs/cli-github-release-1.0.0-verification.json`，再运行新 `tools/check_registry_consumer_100.py` 完成全新缓存验收。
2. **V1.7**：基于 `v1.0.0` 正式资产更新 Scoop/Homebrew/Chocolatey/WinGet 清单与 `package-channels.yml`，运行 Actions 四渠道原生验收，再提交 Chocolatey 1.0.0 与 WinGet 1.0.0 PR（提交前核实 PR #457881 状态与凭据）。
