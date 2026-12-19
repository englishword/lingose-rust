# Lingose Rust 任务交接

## 当前状态

- **`lingose 1.1.0` 与 `lingose-cli 1.1.0` 全流程发布、合规收口及四渠道更新（`V1.1.0`–`V1.1.7`）已全部完成**。
- 活动计划 [todo_1.1.0.md](todo_1.1.0.md) 与 [todo_winget_compliance.md](todo_winget_compliance.md) 所有项目均已勾稽完成；历史 `1.0.0`、`0.2.0`、`0.1.0` 计划、收据、清单及已发布 `v1.0.0` 资产均原样保留。

## 1.1.0 最终交付摘要

- **核心库与 CLI（crates.io）**：
  - `lingose 1.1.0`：`4,038,388` B，三方 SHA-256 `c797c05a72440b5a4e465c1d89b2bcce4f1c9c320d3351d33c82a738d4f205fe`，`yanked: false`，`docs.rs` `doc_status: true`；保持 18 公共 API 与 `default = ["meaning", "categories"]` K1 特性拆分。
  - `lingose-cli 1.1.0`：`17,248` B，三方 SHA-256 `a917abe4217dd47865c30f8f36c29a18da20debad215a69821d68122df4d87cd`，`yanked: false`，`default_features: false` 物理排除 `meaning.bin`（ECDICT）与 `categories.bin`（`kind`）。
  - 数据源同步 Python `lingose 1.1.0`（CC BY 4.0 `lingose-frequency` Top 5,000，12,048 词形，附 verbatim `CC-BY-3.0.txt`，`unresolved_provenance: []`），全量 1,862,691 差分零差异。
- **公开五平台 GitHub Release `v1.1.0`**：
  - 标签提交 `042ec90`，Release ID `488828520`（CI run `50452285918` 全部 13/13 作业通过；V1.1.5 候选 run `50451718089` 12/12 含 MSRV `1.85.0` 通过）；匿名下载收据 `docs/cli-github-release-1.1.0-verification.json`。
  - 注册表与公开 Release 消费验收：`tools/check_registry_consumer_110.py` 全量通过（`.local/v1165-4387c26c8e87/report.json`）。
- **四渠道分发与社区审核**：
  - CI 原生四渠道验收：`Package channel acceptance` run `50453465153`（`5e06db6`）3/3 平台作业通过。
  - **Scoop**（`lingose/lingose`）与 **Homebrew**（`englishword/lingose/lingose`）：已直接上线 `1.1.0`。
  - **Chocolatey**：`lingose.1.1.0.nupkg`（3,195 B，SHA-256 `8c5170ad...`，纯下载型）已上传并获 **`HTTP 201 Created`**，当前于 <https://community.chocolatey.org/packages/lingose/1.1.0>（HTTP 200）等待社区审核上架（切勿重复 push）。
  - **WinGet**：PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 已原位更新至 `1.1.0`（fork 提交 `b58d8700`）并发表逐条回复（`#issuecomment-7862304685`）；`license/cla` 及步骤 01–07 均已通过，`Needs-Author-Feedback`/`No-Recent-Activity` 标签已清除，等待步骤 08–10 安装验证与维护者审核合并。

## 后续跟进（外部审核驱动）

- 跟踪 WinGet PR [microsoft/winget-pkgs#504965](https://github.com/microsoft/winget-pkgs/pull/504965) 合并入库及 <https://community.chocolatey.org/packages/lingose/1.1.0> 审核通过；如外部审核提出新反馈再按需处理。
