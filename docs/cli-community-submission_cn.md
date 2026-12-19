# Chocolatey 与 WinGet 手动提交（Lingose 1.1.0 / 1.0.0 / 0.2.0）

## 1.1.0 最新状态（2026-12-19）

- **四渠道原生 CI 验收已全部通过**：[Run #50453465153](https://github.com/englishword/lingose-rust/actions/runs/50453465153)（commit `5e06db6`），Scoop（`lingose/lingose`）与 Homebrew（`englishword/lingose/lingose`）已直接上线 `1.1.0`。
- **WinGet `1.1.0` 已原位更新社区 PR 并回复审核意见**：[microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 已更新至 `1.1.0` 清单（fork 提交 `b58d8700`，仅包含 `manifests/l/Lingose/Lingose/1.1.0/` 3 份 YAML，`license/cla` 通过），并已发表逐条回复（[comment #7862304685](https://github.com/microsoft/winget-pkgs/pull/504965#issuecomment-7862304685)）说明 `lingose.com/about/` CC BY 4.0 对齐、K1 物理剔除未用数据集、F1 替换为 CC BY 4.0 `lingose-frequency`（附 CC BY 3.0 原文、`unresolved_provenance: []`）及新不可变 Release `v1.1.0`；当前等待微软自动化验证与审核合并。
- **Chocolatey `1.1.0` 已完成本地打包待用户隐藏密钥上传**：`.local\community-submit-prep\lingose.1.1.0.nupkg`（3,195 字节，SHA-256 `8c5170ad5a58939d80a2058e7528c5ca223fa7951e53663b72f6a054eb5140e8`，纯下载型，无内嵌 exe）已构建并由 CI 验证通过。由于本机 Chocolatey 2.4.3 的 `choco push` 此前持续返回 HTTP 400 且 API key 不得交由代理处理，请在你的本地 PowerShell 运行以下单行命令手动输入隐藏 API key 上传（成功后检查 <https://community.chocolatey.org/packages/lingose/1.1.0>，切勿重复上传）：

```powershell
Set-Location 'E:\git\claude\words\lingose-rust'
powershell.exe -NoProfile -ExecutionPolicy Bypass -File '.\tools\push_chocolatey_with_response.ps1'
```

---

## 1.0.0 历史状态（2026-12-12）

- **四渠道原生 CI 验收已全部通过**：[Run #49057578734](https://github.com/englishword/lingose-rust/actions/runs/49057578734)（commit `6d79b46`），Scoop（`lingose/lingose`）与 Homebrew（`englishword/lingose/lingose`）已直接上线 `1.0.0`。
- **WinGet `1.0.0` 已提交社区 PR**：[microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965)（`license/cla` 及步骤 01–07 均已通过，旧 `0.2.0` PR #457881 已附新链接关闭），当前等待微软安装验证与维护者合并入索引。
- **Chocolatey `1.0.0` 已成功上传等待审核**：`0.2.0` 已审核上架社区源；`1.0.0` 包 `.local\community-submit-prep\lingose.1.0.0.nupkg`（3,196 字节，SHA-256 `8e141961898128dfc7c32156090652b7b776ded68ebe4e6d8caf314dfd6074dc`，纯下载型，无内嵌 exe）已通过 `.\tools\push_chocolatey_with_response.ps1` 上传并返回 **`HTTP 201 Created`**。现在只需在 <https://community.chocolatey.org/packages/lingose/1.0.0> 跟踪审核通过并验证社区安装，切勿重复上传。

---

## 0.2.0 历史提交指南与记录

本指南于 2026-10-21 根据当前仓库及官方文档整理。用户自行完成账号登录、上传与 PR 提交；Scoop、Homebrew 社区提交暂缓。已有安装验证见 [CLI7 渠道说明](cli-package-channels.md)及[收据](cli-package-channels-verification.json)。本指南完成不代表已经上架。

**当前状态（2026-10-21 用户反馈）：Chocolatey 上传已返回 HTTP 201 Created，服务器说明包将在审核批准后展示。现在只跟踪账号页面和审核通知，不要再次执行本指南的 push 或排障上传脚本。审核通过及社区源安装仍待验证。** WinGet 已创建 [PR #457881](https://github.com/microsoft/winget-pkgs/pull/457881)，合并和索引安装状态另行确认。

两渠道继续使用正式 `v0.2.0` Windows x64 ZIP，不需要重新编译、创建标签或重传 GitHub Release。Chocolatey 包名为 `lingose`；WinGet ID 为 `Lingose.Lingose`。

## 1. 准备终端

在你自己的 Windows PowerShell 中执行。Chocolatey 默认安装在系统目录，配置 API key 和安装软件时使用管理员 PowerShell；WinGet 提交清单和 GitHub 登录使用普通 PowerShell 即可。每个代码块执行成功后再进入下一步。

```powershell
Set-Location 'E:\git\claude\words\lingose-rust'
choco --version
winget --version
```

如果找不到 `winget`，从 [Microsoft Store 的 App Installer](https://apps.microsoft.com/detail/9nblggh4nns1) 安装或更新“应用安装程序”，重新打开 PowerShell 再检查。WinGet 随 App Installer 提供，参见[微软安装说明](https://learn.microsoft.com/en-us/windows/package-manager/winget/)。本次代理终端找到了 Chocolatey 2.4.3，但在其 PATH 中未找到 WinGet；你的交互终端可能不同。

## 2. 提交 Chocolatey

### 2.1 打包

在项目根目录执行：

```powershell
New-Item -ItemType Directory -Force '.local\community-submit-prep' | Out-Null
choco pack '.\packaging\chocolatey\lingose.nuspec' --output-directory '.local\community-submit-prep'
if ($LASTEXITCODE -ne 0) { throw 'Chocolatey 打包失败，请先处理错误' }
Get-Item '.local\community-submit-prep\lingose.0.2.0.nupkg'
```

应生成 `lingose.0.2.0.nupkg`。当前包固定下载正式 ZIP、校验 SHA256，依赖 `vcredist140`，仅支持 Windows x64；无需把 ZIP 或 exe 手动放进包中。

### 2.2 在本机配置 API key（首次需要）

使用你已经获得的 Chocolatey API key。下面通过隐藏输入读取，不把真实 key 写进命令历史或仓库；不要把 key 发到聊天中。该命令会把 key 配置到本机 Chocolatey，后续 push 可复用。官方配置源为 `https://push.chocolatey.org/`，与安装包查询源不同，见 [API key 官方说明](https://docs.chocolatey.org/en-us/create/commands/api-key/)。

```powershell
$chocoSecureKey = Read-Host '请粘贴 Chocolatey API key，然后按 Enter' -AsSecureString
$chocoPlainKey = [System.Net.NetworkCredential]::new('', $chocoSecureKey).Password
try {
    choco apikey add --source 'https://push.chocolatey.org/' --api-key $chocoPlainKey
    if ($LASTEXITCODE -notin @(0, 2)) { throw 'API key 配置失败' }
}
finally {
    Remove-Variable chocoPlainKey, chocoSecureKey -ErrorAction SilentlyContinue
}
```

隐藏输入不会显示粘贴内容；粘贴后直接按 Enter。不要添加 `--debug` 或把凭据操作的终端记录对外分享。

### 2.3 上传（这一步实际提交）

```powershell
choco push '.local\community-submit-prep\lingose.0.2.0.nupkg' --source 'https://push.chocolatey.org/'
if ($LASTEXITCODE -ne 0) { throw '上传未确认成功；先检查账号页面和错误信息，不要盲目重传' }
```

参见 [choco push 官方说明](https://docs.chocolatey.org/en-us/create/commands/push/)。上传成功后，在 [Chocolatey 账号页面](https://push.chocolatey.org/account)及[包页面](https://community.chocolatey.org/packages/lingose/0.2.0)跟踪验证/审核状态和邮件，按审核意见处理。上传成功与审核通过是两个状态，审核耗时不作保证，见[审核流程](https://docs.chocolatey.org/en-us/community-repository/moderation/)。

如果遇到 403，核对 key、账号及包名所有权；遇到超时或“版本已存在”，先登录确认服务器是否已接收。不要为了消除重复版本错误而随意递增版本、使用 `--force` 或改 Release 资产。若需修正包，按审核反馈确认同版本重传或修订版本的处理方式。

如果只显示 `400 (Bad Request)`，该状态码不足以判断具体原因。`choco apikey --source ...` 显示的 `(Authenticated)` 仅表示本机存在非空 key，不是服务器验权结果，见 [Chocolatey 2.4.3 源码](https://github.com/chocolatey/choco/blob/2.4.3/src/chocolatey/infrastructure.app/commands/ChocolateyApiKeyCommand.cs#L200-L202)。先登录账号页面，检查已有包、邮箱验证及其他账号提示；若已出现该版本，先查看状态，不再上传。

**网页直接上传 nupkg 已停用。** 用户已在登录后的页面看到 `Directly uploading nupkg files through the Chocolatey Community Repository Website is no longer supported.`，此前建议网页上传的步骤撤销。继续使用上传 API，不能把网页停用提示当作 CLI 返回 400 的原因。

本机最新 push 日志已确认请求为 `PUT https://push.chocolatey.org/api/v2/package/`，该次返回 HTTP 400，日志没有提供响应正文。如果账号中没有该版本、没有待处理提示，可由用户手动运行项目的[保留响应正文上传脚本](../tools/push_chocolatey_with_response.ps1)：

```powershell
Set-Location 'E:\git\claude\words\lingose-rust'
powershell.exe -NoProfile -ExecutionPolicy Bypass -File '.\tools\push_chocolatey_with_response.ps1'
```

这会**实际上传一次**同一 nupkg，并显示 HTTP 状态和响应正文；成功时可能直接进入审核队列。脚本采用 [NuGet 的 multipart PUT 格式](https://github.com/NuGet/NuGet.Client/blob/dev/src/NuGet.Core/NuGet.Protocol/Resources/PackageUpdateResource.cs#L591-L622)，固定上述官方端点，隐藏输入 API key，不写入文件，不跟随重定向，不自动重试。它是本项目的排障辅助工具，不是 Chocolatey 官方客户端。输入 key 后按 Enter；不要把 key 发到聊天中。

若需先检查本地路径/摘要而不提示 key、不联网，可在同一命令末尾加 `-WhatIf`。原始包保持不变。把状态码及经检查不含凭据的正文用于定位；若仍无具体原因，则联系 Chocolatey 支持并提供包 ID/版本、时间和错误文本。成功接收后检查账号页面，不再执行同版本 push。网络错误可能发生在服务器已接收之后，同样先查账号。不能仅凭 400 修改版本或重置 key。

### 2.4 审核通过后验证社区安装

在干净的 Windows x64 测试机或虚拟机中，以管理员 PowerShell 执行；不要在已通过其他渠道安装 Lingose 的环境中据此判断安装来源。

```powershell
choco info lingose --version 0.2.0 --source 'https://community.chocolatey.org/api/v2/'
choco install lingose --version 0.2.0 --source 'https://community.chocolatey.org/api/v2/' -y
```

安装成功后新开 PowerShell：

```powershell
Get-Command lingose | Select-Object Source
lingose --version
lingose word hello --json
lingose annotate --text 'Hello world!'
```

版本应为 `0.2.0`，命令来源应指向 Chocolatey shim。记录包页面、审核状态和测试结果，之后才将 `choco install lingose` 作为已上架的安装方式。

## 3. 提交 WinGet

WinGet 使用 GitHub 账号和社区 PR，不使用 Chocolatey API key。已有三份清单在 `packaging\winget\manifests\l\Lingose\Lingose\0.2.0`。官方 WingetCreate 支持直接提交现有清单，无需重新生成、手动 fork 或克隆整个仓库。

### 3.1 安装官方提交工具

在普通 PowerShell 中执行：

```powershell
winget install --id Microsoft.WingetCreate --exact --source winget --accept-package-agreements --accept-source-agreements
```

请使用上述安装后的命令。项目缓存中的独立版 `.local/cli7/wingetcreate.exe` 在本次代理终端因旧 .NET hostfxr 3.1.10 无法启动；不要直接复用它。如果安装后的工具也提示缺少运行时，按该工具的错误提示及[官方安装说明](https://github.com/microsoft/winget-create#install-from-the-github-repo)处理，再继续登录和提交。

成功后重新打开普通 PowerShell：

```powershell
Set-Location 'E:\git\claude\words\lingose-rust'
wingetcreate --help
$lingoseManifest = Join-Path (Get-Location).Path 'packaging\winget\manifests\l\Lingose\Lingose\0.2.0'
Get-ChildItem -LiteralPath $lingoseManifest -Filter '*.yaml'
winget validate --manifest $lingoseManifest
if ($LASTEXITCODE -ne 0) { throw 'WinGet 清单验证失败，请先处理错误' }
```

应看到 installer、locale 和 version 三份 YAML，随后清单验证成功。如果现有 WinGet 客户端不支持清单 schema，先更新 App Installer 再验证。

### 3.2 登录 GitHub

```powershell
wingetcreate token --store
```

不传 `--token`，按终端提示打开浏览器，输入设备代码（如有），登录有权代表你提交的 GitHub 账号并完成授权。官方建议本地使用 OAuth 流程，见 [WingetCreate token 说明](https://github.com/microsoft/winget-create/blob/main/doc/token.md)。无需在命令里粘贴 GitHub token，也不要使用 Chocolatey API key。

### 3.3 提交清单 PR（这一步实际提交）

在同一个 PowerShell 中执行：

```powershell
wingetcreate submit --prtitle 'New package: Lingose.Lingose version 0.2.0' $lingoseManifest
if ($LASTEXITCODE -ne 0) { throw '提交未确认成功；先检查是否已创建 PR，再决定是否重试' }
```

根据[官方 submit 说明](https://github.com/microsoft/winget-create/blob/main/doc/submit.md)，工具会提交到 `microsoft/winget-pkgs` 并打开 PR 页面。确认目标仓库为 `microsoft/winget-pkgs`，新增文件路径为 `manifests/l/Lingose/Lingose/0.2.0/`，只有这三份 YAML；记录 PR 链接。

首次贡献时，如果 PR 的 CLA 机器人要求签署 Contributor License Agreement，按机器人链接完成。检查 PR 描述和自动检查结果，按维护者意见补充资料或修正清单；没有真实执行的检查不要勾选为通过。官方要求及流程见[贡献指南](https://github.com/microsoft/winget-pkgs/blob/master/CONTRIBUTING.md)和[微软提交说明](https://learn.microsoft.com/en-us/windows/package-manager/package/repository)。提交前若已出现相同 ID/版本的 PR 或清单，处理已有提交，避免重复 PR。

若网络报错或工具异常，先在 [Lingose PR 搜索](https://github.com/microsoft/winget-pkgs/pulls?q=is%3Apr+Lingose.Lingose)中确认是否已创建，不要连续重复 submit。清单的本地安装及卸载已在 CLI7 原生 runner 验证；微软服务端检查和审核仍以本次 PR 结果为准。

### 3.4 合并并进入索引后验证

PR 合并后可能还需等待索引更新。在干净的 Windows x64 测试环境执行：

```powershell
winget source update --name winget
winget show --id Lingose.Lingose --exact --source winget
winget install --id Lingose.Lingose --exact --version 0.2.0 --source winget --scope user --accept-package-agreements --accept-source-agreements
```

找不到包时先确认 PR 已合并及索引已更新，不要用本地清单安装的结果代替社区索引验收。安装后新开 PowerShell，执行前述四条命令检查版本、命令路径、查询及标注；来源应属于 WinGet 的 portable 安装/链接目录。

## 4. 完成后记录

- Chocolatey：包页面链接、上传结果、审核状态，以及社区源实际安装结果。
- WinGet：PR 链接、CLA/检查结果、合并状态，以及社区索引实际安装结果。
- 更新 `tasks/handoff.md` 和 `tasks/todo_CLI.md`，只有实际通过的状态才标记完成；凭据不写入记录。
- Scoop 与 Homebrew 社区提交继续暂缓。
