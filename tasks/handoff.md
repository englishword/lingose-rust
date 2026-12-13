# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。已完成 **V1.0**（建立 1.0.0 计划并更新规范与交接）；当前进入 **V1.1**（Python 1.0.0 基线审计与向量采集）。
- 历史计划：[todo.md](todo.md)（0.1.0 已完成）、[todo_CLI.md](todo_CLI.md)（0.2.0 已完成发布及渠道准备；Chocolatey `lingose 0.2.0` 社区源已审核上架，WinGet [PR #457881](https://github.com/microsoft/winget-pkgs/pull/457881) 10 项检查与 CLA 已通过但仍 OPEN）。

## 已确认边界

- 本机已安装 Python `lingose 1.0.0`（`D:\Python\Python312\Lib\site-packages\lingose\runtime.sqlite`）。
- 保持 Rust 库现有公共 API、`LNGIDX01` v1 二进制镜像布局及 CLI 6 字段输出不变，仅同步 1.0.0 词库数据、分类排序与元数据。
- MSRV 1.85 验证在 CI 执行；外部发布（crates.io、GitHub Release `v1.0.0`、Chocolatey 1.0.0 push、WinGet 1.0.0 PR）前核对实时状态与凭据。
- 保留 0.1.0 与 0.2.0 全部历史收据、消费者脚本、旧版 tag/Release 及 WinGet 0.2.0 清单，不覆盖或修改。

## 精确下一步

执行 **V1.1**：更新 `tools/reference.py`、`tools/audit_reference.py` 与 `tools/capture_api_vectors.py` 以只读读取 Python `1.0.0` `runtime.sqlite`，生成 `docs/reference-baseline-1.0.0.json`、`docs/reference-baseline-1.0.0.md` 与 `docs/api-vectors-1.0.0.json` 并通过只读校验。
