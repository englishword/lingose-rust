# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_CLI.md](todo_CLI.md)。CLI0–CLI7 的实现、发布及渠道准备/原生验收已完成；当前为 **CLI8 用户手动社区提交**。
- 用户于 2026-10-21 表示已注册 Chocolatey 并获得 API key，要求写清 Chocolatey、WinGet 的手动步骤；**Scoop、Homebrew 暂不提交**。外部上传与 PR 由用户操作，本轮未执行。
- 已完成 CLI8.1：[中文手动提交指南](../docs/cli-community-submission_cn.md)。包含 Chocolatey pack/隐藏输入配置 key/push/审核/社区安装；WinGet validate/WingetCreate 浏览器 OAuth/submit/CLA/审核/索引安装。
- 下一项 CLI8.2；用户若先执行 WinGet，则按实际反馈记录 CLI8.3。不要把手动指南完成记为已经上架。

## 材料与状态

- Chocolatey：下载型配置 `packaging/chocolatey/lingose.nuspec` 及 `tools/chocolateyInstall.ps1`；新候选 `.local/community-submit-prep/lingose.0.2.0.nupkg`。依赖 vcredist140，仅 Windows x64，不内嵌 exe。
- WinGet：`packaging/winget/manifests/l/Lingose/Lingose/0.2.0/` 三份 portable ZIP 清单，ID `Lingose.Lingose`；使用官方 WingetCreate 提交已有清单。
- 没有本轮 Chocolatey 上传或 WinGet PR；后续从用户反馈核实远端实际状态。凭据不写入聊天、仓库或交接；网络失败先查远端，不盲目重复提交。
- Scoop 自有 bucket、Homebrew 自有 macOS tap 已公开可用，社区提交暂缓；现有用法见[渠道说明](../docs/cli-package-channels.md)。

## 验证与限制

- 本轮在线复核了官方 Chocolatey API key/push/moderation、微软提交流程、WingetCreate submit/token 文档。Chocolatey 2.4.3 真实 pack 成功；nupkg 的 5 项 ZIP 载荷无 exe，安装脚本与当前源码逐字节一致。
- 四份文档 UTF-8/本地链接、指南 11 个 PowerShell 代码块语法及 git diff --check 通过；凭据配置、上传、登录、PR 与安装命令仅写入指南，未执行。
- 本轮匿名 Release API 成功读取并核对 ID 416347193、非 draft/prerelease。完整 Windows ZIP 下载共四次因 IncompleteRead 中断，未获得本轮新的完整下载摘要通过结果；此前 CLI7 完整匿名下载证据保持独立。
- 本轮代理终端 PATH 未找到 WinGet；缓存 `.local/cli7/wingetcreate.exe` 的 help 调用因旧 .NET hostfxr 3.1.10 失败，未成功运行。指南要求安装官方 WingetCreate，未把缓存工具调用记为成功验证。
- 本轮仅文档与本地 pack，未重跑社区安装、完整 Rust/差分/性能/MSRV。
- CLI7 既有[验收收据](../docs/cli-package-channels-verification.json)：[Actions 39126125352](https://github.com/englishword/lingose-rust/actions/runs/39126125352)，候选 `d237147e5e0bf5b0042e1d11a714bde712d06dc6`，三 job 全成功，五实例共 40 项命令。原始日志 `.local/cli7-final-39126125352/`；服务 artifact 保留 14 天。
- 既有 WinGet validate/安装/卸载和 Chocolatey pack/本地 feed 安装/重装/卸载通过，不代表社区审核或索引验收。WinGet 候选以 --scope user 安装，portable 清单不写 Scope；社区索引前本地注册以 --name Lingose --exact 卸载。
- Windows exe 未签名；macOS 签名/公证/Gatekeeper、来源许可缺口、CLI4.1 首启超预算等边界见渠道说明及 [CLI6 最终验收](../docs/cli-final-acceptance.md)。

## 发布身份与保护

- 仓库已 public；CLI7 的六份匿名下载与 CLI6 正式资产身份一致。历史 private 收据保留原文。
- 不重传 lingose/lingose-cli 的 0.1.0/0.2.0，不移动 tag，不替换 Release 资产或修改历史收据、源词库、相邻参考项目。
- tag `9507ff12eac425612a7f9125ecdd65ffb7cb4095` → `cf11a604c8f998a1b4ac67737b3e826cadd40530`；Release ID **416347193**。

## 精确下一步

用户按指南在自己的 PowerShell 中配置 Chocolatey API key 并 push，再提交 WinGet PR。恢复时先核对 Git 和本文件，按用户反馈检查 Chocolatey 审核页面/WinGet PR，分别记录上传、审核、合并、索引和实际社区安装结果。没有用户操作结果时保持 CLI8.2/CLI8.3 未完成。Scoop、Homebrew 社区提交继续暂缓。
