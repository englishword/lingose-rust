# Lingose Rust 任务交接

## 当前恢复点

- 活动计划：[todo_1.0.0.md](todo_1.0.0.md)。已完成 **V1.0–V1.2**（1.0.0 基线审计、二进制词库导出、`verify_data.py` 全量交叉校验、6 个向量生成器重建及 `lingose` 102 项 Rust / 7 项文档测试全通过）；当前进入 **V1.3**（Workspace 版本升级至 `1.0.0`、CLI 测试、文档、来源声明与发布工具适配）。
- 1.0.0 资源身份：
  - `lexicon.bin`: 10,305,083 bytes, SHA-256 `afd4578d40f369064a5b3f7463e8ad471239de1502ec4fe6c084b677c2e8f239`
  - `frequency.bin`: 200,272 bytes, SHA-256 `4134f7acb8b42fe06f8e6390f97fa01f19d22094a46c3455acc155680177aa74`

## 精确下一步

执行 **V1.3**：将 `crates/lingose` 与 `crates/lingose-cli` 升级至 `1.0.0` 并同步 `Cargo.lock`，适配 CLI 测试、README/API/来源声明、`release/` 清单及验证/打包/发布脚本。
