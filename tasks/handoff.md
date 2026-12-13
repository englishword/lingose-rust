# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。**V1.0–V1.7 全部阶段已完成并收口**。
- 线上发布总览：
  - **crates.io**：`lingose 1.0.0`（docs.rs `doc_status: true`）与 `lingose-cli 1.0.0` 已上线并完成全新空缓存在线/离线验收。
  - **GitHub Release**：公开 [`v1.0.0`](https://github.com/englishword/lingose-rust/releases/tag/v1.0.0)（ID `480026775`，Run `49056754844` 含 MSRV `1.85.0` 全 13 个 job 通过）。
  - **Scoop**：自定义 bucket `lingose/lingose` 已上线 `1.0.0`（Run `49057578734` 原生验收通过）。
  - **Homebrew**：自定义 tap `englishword/lingose/lingose` 已上线 `1.0.0`（Run `49057578734` Intel + Apple Silicon 原生验收通过）。
  - **WinGet**：已提交 `1.0.0` PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)（`license/cla` 与 01–07 检查已通过，等待安装验证与合并入索引）；旧 `0.2.0` PR #457881 已附链接关闭。
  - **Chocolatey**：`0.2.0` 已在社区源上架；`1.0.0` 已通过 `tools/push_chocolatey_with_response.ps1` 上传并返回 **`HTTP 201 Created`**，等待社区审核上架（<https://community.chocolatey.org/packages/lingose/1.0.0>）。

## 关键身份（1.0.0）

- Python `1.0.0` 基线：`docs/reference-baseline-1.0.0.json` (`e483eece73275a41ab3664a43a6e9798305ecab66ef2125235017a08481f5eed`)
- `lexicon.bin`: 10,305,083 bytes (`afd4578d40f369064a5b3f7463e8ad471239de1502ec4fe6c084b677c2e8f239`)
- `frequency.bin`: 200,272 bytes (`4134f7acb8b42fe06f8e6390f97fa01f19d22094a46c3455acc155680177aa74`)
- crates.io `lingose 1.0.0`: 4,063,909 bytes (`49ba90af1a9f590b18095bff4e3edc5b5498693978ffd9777f87ab1ae24acf94`)
- crates.io `lingose-cli 1.0.0`: 16,623 bytes (`03e435c4c4eab6c47901c9a797ee39262dcec16b7e9765d0dc4e4701006217ea`)
- GitHub Release `v1.0.0`: ID `480026775`，Run `49056754844`，收据 `docs/cli-github-release-1.0.0-verification.json`
- 四渠道原生验收：Run `49057578734`（commit `6d79b46`）
- 注册表消费验收：`.local/v165-bb3ba92e8d9c/report.json`
- Chocolatey `1.0.0` 包：`.local/community-submit-prep/lingose.1.0.0.nupkg`（3,196 bytes，`8e141961898128dfc7c32156090652b7b776ded68ebe4e6d8caf314dfd6074dc`，已返回 `HTTP 201 Created`）

## 精确下一步

- 本次 `1.0.0` 发布计划已全部执行完毕；仅需后续关注外部社区审核通知：
  1. Chocolatey `1.0.0`：<https://community.chocolatey.org/packages/lingose/1.0.0>（审核通过后可通过社区源安装验证）。
  2. WinGet `1.0.0`：<https://github.com/microsoft/winget-pkgs/pull/504965>（合并入索引后可通过 `winget install --id Lingose.Lingose -e` 安装验证）。
