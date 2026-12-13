# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。已完成 **V1.0** 与 **V1.1**（Python `1.0.0` `runtime.sqlite` 基线与 311 条 API 向量采集及校验）；当前进入 **V1.2**（数据导出、独立校验与测试向量重建）。
- 1.0.0 基线身份：
  - `docs/reference-baseline-1.0.0.json`: `e483eece73275a41ab3664a43a6e9798305ecab66ef2125235017a08481f5eed`
  - `tests/fixtures/python-api-1.0.0.json`: `47a1eb728048f79bff852a758448f4b14c70c744216c0216c74d24f5b0ec600b`

## 精确下一步

执行 **V1.2**：升级 `tools/export_data.py`、`tools/verify_data.py` 与派生向量生成器至 Python `1.0.0` `runtime.sqlite` 基线，重新导出 `crates/lingose/data/*` 与 `src/data_meta.rs`，重建全部 Rust 派生向量测试并完成全量逐词/逐分类/逐频率独立校验。
