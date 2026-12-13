# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。已完成 **V1.0–V1.3**（Workspace 升级 `1.0.0`，131 项 Rust / 7 项文档 / 105 项 Python 测试及 `fmt`/`clippy`/`doc` 全绿）；当前进入 **V1.4**（全量 50,335 词差分、隔离回归、性能复核、CLI 进程测试与本地 `lingose 1.0.0` 打包预检）。

## 精确下一步

执行 **V1.4**：依次运行隔离回归 `check_queries.py --full-correctness`、全量 50,335 词差分 `check_full_differential.py`、性能复核 `check_performance.py`、CLI 进程测试 `check_cli_process.py` 以及 `lingose 1.0.0` 真实 `.crate` 打包与 dry-run 验收。
