# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_CLI.md](todo_CLI.md)。CLI0–CLI7 的实现、发布及渠道准备/原生验收已完成；当前为 **CLI8 用户手动社区提交**。
- 用户于 2026-10-21 表示已注册 Chocolatey 并获得 API key，要求写清 Chocolatey、WinGet 的手动步骤；**Scoop、Homebrew 暂不提交**。外部上传与 PR 由用户操作，本轮未执行。
- 已完成 CLI8.1：[中文手动提交指南](../docs/cli-community-submission_cn.md)。包含 Chocolatey pack/隐藏输入配置 key/push/审核/社区安装；WinGet validate/WingetCreate 浏览器 OAuth/submit/CLA/审核/索引安装。
- 当前 CLI8.2：用户实际 push 返回 HTTP 400，原因未定位，等待账号/网页校验结果；CLI8.3 已创建 WinGet PR，尚未确认合并或索引安装。不要把已提交记为已上架。

## 材料与状态

- Chocolatey：下载型配置 `packaging/chocolatey/lingose.nuspec` 及 `tools/chocolateyInstall.ps1`；新候选 `.local/community-submit-prep/lingose.0.2.0.nupkg`。依赖 vcredist140，仅 Windows x64，不内嵌 exe。
- WinGet：`packaging/winget/manifests/l/Lingose/Lingose/0.2.0/` 三份 portable ZIP 清单，ID `Lingose.Lingose`；使用官方 WingetCreate 提交已有清单。
- 用户已创建 [WinGet PR #457881](https://github.com/microsoft/winget-pkgs/pull/457881)。此前实时检查为 Open，三份 YAML，CLA 机器人要求回复 agree；不能仅根据描述勾选项认定 CLA 已完成，后续需刷新远端。
- 用户执行 Chocolatey 2.4.3 push 返回 `400 (Bad Request)`，没有服务端原因文本；目前未确认接收。源码核实 `(Authenticated)` 只代表本地保存了非空 key，不能据此断言服务器鉴权成功或 key 有效。本地包 XML 可解析，ID/version 为 lingose/0.2.0；不推测 400 根因、不自动改版本。
- 用户随后确认：账号页面没有包，也没有邮箱验证/条款等待处理提示。下一步为用户网页上传同一 nupkg，取得具体校验信息。
- 指南新增 400 排查：先检查账号已有版本及邮箱/账号提示；无已有版本时由用户网页登录上传同一 nupkg，读取具体校验提示。代理没有执行凭据读取或外部上传。凭据不写入聊天、仓库或交接。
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

用户已确认账号没有包或待处理提示；由用户打开 packages/upload 上传同一 nupkg，并反馈服务器具体校验文本。根据证据定位 HTTP 400 后再修复；不要盲目重复 push。WinGet 后续刷新 PR #457881 的 CLA/检查/合并状态，再做索引安装验收。CLI8.2/CLI8.3 均未完成。Scoop、Homebrew 社区提交继续暂缓。
