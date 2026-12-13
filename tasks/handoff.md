# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。已完成 **V1.0–V1.4**（Python `1.0.0` 基线审计、词库导出与校验、Workspace 升级 `1.0.0`、全量 1,862,690 项零差异差分、性能全预算通过、CLI 26 场景/182 进程验收、`lingose-1.0.0.crate` 真实归档 4,063,901 字节 / 41 文件及 dry-run 通过）。
- 当前进入 **V1.5**：更新 `.github/workflows/cli-release.yml`（`v1.0.0` 标签、归档名、`release/notes-v1.0.0.md` 与新增 MSRV `1.85.0` CI 验证 job），推送 `main` 并触发五平台候选构建与下载后运行验收；随后进入 **V1.6**（crates.io 发布 + GitHub Release `v1.0.0` + 独立注册表消费验收）与 **V1.7**（Scoop、Homebrew、Chocolatey、WinGet 四渠道 1.0.0 更新、原生 CI 验收及外部社区提交）。

## 关键身份（1.0.0）

- Python `1.0.0` 基线：`docs/reference-baseline-1.0.0.json` (`e483eece73275a41ab3664a43a6e9798305ecab66ef2125235017a08481f5eed`)
- API 向量：`tests/fixtures/python-api-1.0.0.json` (`47a1eb728048f79bff852a758448f4b14c70c744216c0216c74d24f5b0ec600b`)
- `lexicon.bin`: 10,305,083 bytes (`afd4578d40f369064a5b3f7463e8ad471239de1502ec4fe6c084b677c2e8f239`)
- `frequency.bin`: 200,272 bytes (`4134f7acb8b42fe06f8e6390f97fa01f19d22094a46c3455acc155680177aa74`)
- 候选 `lingose-1.0.0.crate`: 4,063,901 bytes / 41 files (`2bea728aeb36970cab4b5b3bc774ae3e1312793bd61d9f64593625543fc9eed8`，dry-run 同字节一致；收据 `.local/cli43-wzyih87c/report.json`)
- 性能收据：`.local/p42-performance-m70jwy7m/report.json`（全部固定预算通过）
- 历史 `0.2.0` 渠道实时状态：Chocolatey `0.2.0` 已审核上架；WinGet [PR #457881](https://github.com/microsoft/winget-pkgs/pull/457881) 10 项检查与 CLA 已通过但仍 OPEN。

## 精确下一步

1. **V1.5**：更新 `.github/workflows/cli-release.yml`（切至 `v1.0.0` 并增加 MSRV `1.85.0` 验证 job），提交推送至 `origin/main` 并触发 `CLI release candidates` 工作流验收五平台原生构建、下载后运行与 MSRV 1.85。
2. **V1.6**：对外发布前核对 crates.io 权限与远端空白，依次发布 `lingose 1.0.0` → 验证注册表/docs.rs → 打包/dry-run/发布 `lingose-cli 1.0.0` → 推送 `v1.0.0` tag 发布公开 GitHub Release → 运行新 `tools/check_registry_consumer_100.py` 验收。
3. **V1.7**：基于 `v1.0.0` 正式资产更新 Scoop/Homebrew/Chocolatey/WinGet 清单与 `package-channels.yml`，运行 Actions 四渠道原生验收，再提交 Chocolatey 1.0.0 与 WinGet 1.0.0 PR（提交前核实 PR #457881 状态与凭据）。
