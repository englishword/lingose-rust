# Python 参考基线（1.1.0）

本记录固定本机已安装的 Python Lingose **1.1.0**（包内只读 `runtime.sqlite`），保留原 `0.2.0` 基线 [reference-baseline.json](reference-baseline.json) 与 `1.0.0` 基线 [reference-baseline-1.0.0.json](reference-baseline-1.0.0.json) 不覆盖。机器可读完整记录见 [reference-baseline-1.1.0.json](reference-baseline-1.1.0.json)。

## 环境与实际路径

- Python：`D:\Python\Python312\python.exe`，3.12.4；Unicode 15.0.0；SQLite 3.45.3。
- 安装目录：`D:\Python\Python312\Lib\site-packages\lingose`。
- 实际只读查询库：`D:\Python\Python312\Lib\site-packages\lingose\runtime.sqlite`。
- runtime schema：`user_version=1`、`format_version=1`、`projection_version=1`、`ipsm_algorithm_version=1`。
- `data_version`：`0bc7e9528a2e4b9b159c23cd3387b1bfd6e51f6cb5ebc917acf0bd5dc404faea`。
- `lexicon_data_version`：`a71cace592c49197b83ea1d56dfac6830b4e4603f72d43223cfed820cfb500a1`。
- `frequency_data_version`：`b308b7482f2b136ccd479639593d2afbd6998d6816adb81dafa5f58ee5e9db22`。
- 词条：50,335；布尔分类：24；频率词键：12,048；最大 NUMBER 5000，缺口 [359, 907, 1334, 1393, 1401, 1427, 1434, 1471, 1566, 1780, 1907, 1910, 2069, 2160, 2356, 2414, 2466, 2531, 2567, 2621, 2808, 2874, 2882, 2968, 3004, 3024, 3026, 3028, 3135, 3153, 3174, 3182, 3185, 3211, 3226, 3231, 3334, 3383, 3436, 3448, 3601, 3663, 3719, 3762, 3781, 3782, 3804, 3879, 3984, 4188, 4226, 4248, 4333, 4353, 4355, 4383, 4581, 4584, 4737, 4808, 4827, 4871, 4890, 4961, 4975]。

| 资源 | 字节 | SHA-256 |
| --- | ---: | --- |
| runtime.sqlite | 16,318,464 | `b7b26c5306d2f4c95e64f481ab9c2a3c63e1a4912f123b664f74243041a949c0` |

## 表摘要

| 表 | 行数 | 逻辑 SHA-256 |
| --- | ---: | --- |
| runtime_info | 1 | `43e362313e5e140e02c0c88d52c58cd9a4fca25d84996f5a98275df0c3ed574e` |
| runtime_label | 24 | `2d71e0f6cce0a404ed9b3d04d988de1b2d51ae39978a7dd1d98ae7e2333afc10` |
| runtime_entry | 50,335 | `b6ea324ffe03e64859586e030a4f3e92afd71458fcdb3ee58f1213a35d244a0a` |
| runtime_member | 209,759 | `c9f19f0b408ad3e9ca02a54b5a4cd61e2af7bf1791ae8ee52f9dfae4ef29e731` |
| runtime_frequency | 12,048 | `78ec1267f2e7370b34214eb22de6f8b45311a8282e0642e8e6fa5054595ef849` |

## 验证范围

- 4 个已安装模块、2 份许可/来源声明及 `runtime.sqlite` 在审计前后摘要一致；只读打开并校验回滚日志头，拒绝 WAL/SHM/journal sidecar。
- 通过 `PRAGMA integrity_check` 与 `PRAGMA foreign_key_check`；精确词键按 `word COLLATE BINARY` 枚举并记录摘要。
- 没有执行恢复、源库构建、维护事务或网络请求。

## 只读参考身份

- `lingose-python`：`a6a8291e9ef115a08d2cbdb0b6810eb5ee5b67d4`；工作区状态：`clean`。
- `lingose-typescript`：`6bcffeaa0e99717db4eccb9fa827d9ef19e29ae4`；工作区状态：`clean`。
- `chrome-extension`：`8d3ee896f314c8e0cd1fa7d29ffbe34ac68bf319`；工作区状态：`clean`。

## 重现

```powershell
python -I -B -X utf8 tools/audit_reference.py --check
python -I -B -X utf8 -m unittest discover -s tests -p test_reference.py -v
```
