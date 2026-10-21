# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_CLI.md](todo_CLI.md)。CLI0–CLI7 的实现、发布及渠道准备/原生验收已完成；当前为 **CLI8 用户手动社区提交**。
- 用户于 2026-10-21 表示已注册 Chocolatey 并获得 API key，要求写清 Chocolatey、WinGet 的手动步骤；**Scoop、Homebrew 暂不提交**。外部上传与 PR 由用户操作，本轮未执行。
- 已完成 CLI8.1：[中文手动提交指南](../docs/cli-community-submission_cn.md)。包含 Chocolatey pack/隐藏输入配置 key/push/审核/社区安装；WinGet validate/WingetCreate 浏览器 OAuth/submit/CLA/审核/索引安装。
- 当前 CLI8.2：**用户手动上传已返回 HTTP 201 Created，服务器已接受，等待审核批准**。不再执行 choco push 或排障上传脚本。CLI8.3 已创建 WinGet PR，尚未确认合并或索引安装。

## 材料与状态

- Chocolatey：下载型配置 `packaging/chocolatey/lingose.nuspec` 及 `tools/chocolateyInstall.ps1`；新候选 `.local/community-submit-prep/lingose.0.2.0.nupkg`。依赖 vcredist140，仅 Windows x64，不内嵌 exe。
- WinGet：`packaging/winget/manifests/l/Lingose/Lingose/0.2.0/` 三份 portable ZIP 清单，ID `Lingose.Lingose`；使用官方 WingetCreate 提交已有清单。
- 用户已创建 [WinGet PR #457881](https://github.com/microsoft/winget-pkgs/pull/457881)。此前实时检查为 Open，三份 YAML，CLA 机器人要求回复 agree；不能仅根据描述勾选项认定 CLA 已完成，后续需刷新远端。
- 原 Chocolatey 2.4.3 push 返回 `400 (Bad Request)`，没有服务端原因文本；400 根因未单独确定。源码核实 `(Authenticated)` 只代表本地保存了非空 key。本地包 XML 可解析，ID/version 为 lingose/0.2.0；没有修改版本或包内容来消除 400。
- 用户确认账号没有包或待处理提示，随后反馈网页登录后明确提示不再支持直接上传 nupkg。此前网页上传建议已撤销，指南已纠正；网页功能停用不证明 CLI 400 的根因。
- 本轮只读检查本机 Chocolatey 日志的最近一次 lingose push 错误段：2026-10-21 20:37:11，PUT https://push.chocolatey.org/api/v2/package/ 返回 400；没有响应正文。没有读取凭据/配置，也没有外部上传。
- 新增 `tools/push_chocolatey_with_response.ps1`：用户隐藏输入 key、固定官方端点发送一次真实 NuGet multipart PUT，打印状态和脱敏响应正文；不跟随重定向、不自动重试、不保存 key。支持 -WhatIf，仅检查路径/摘要，不提示 key 或联网。用户手动执行，2xx 时可能直接进入审核，不可再重复 push。
- 用户已执行该脚本并提供结果：`HTTP 201 Created`，`Package has been pushed and will show up once moderated and approved.`。据此记录服务器接受上传；尚无审核批准或社区安装证据，不因成功结果再复现上传来诊断旧 400。凭据未提供给代理。
- Scoop 自有 bucket、Homebrew 自有 macOS tap 已公开可用，社区提交暂缓；现有用法见[渠道说明](../docs/cli-package-channels.md)。

## 验证与限制

- 排障脚本：Windows PowerShell 语法及 -WhatIf 通过（显示默认包路径与 SHA256，不请求 key、不联网）。使用仅在 .local 中替换为 loopback 端点/假 key 的副本，模拟 400/201/307：各仅一次 PUT，multipart 载荷与 nupkg 原字节一致，正文可见且反射的假 key 被遮盖，失败/成功退出码正确，307 未跟随。首次默认参数/WhatIf 摘要问题已修复。真实服务器 HTTP 201 来自用户执行后的终端反馈，代理未执行上传或独立核对账号页面；旧 400 根因仍未确认。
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

用户登录 Chocolatey 账号查看 lingose 0.2.0 的审核状态并留意邮件/审核评论；已收到 HTTP 201，不再执行 push 或排障上传脚本。审核批准后，在干净 Windows x64 环境按指南验证社区源安装，再完成 CLI8.2。WinGet 后续刷新 PR #457881 的 CLA/检查/合并状态，再做索引安装验收。CLI8.2/CLI8.3 均未完成。Scoop、Homebrew 社区提交暂缓。
