# M2.3 合成旧档迁移与回滚

日期：2026-12-04

## 目标

用脱敏合成旧档验证三条路径：

1. 缺字段旧档：迁移后补默认值、写 native、保留 legacy 源
2. 多字段旧档：未知顶层字段进入 `legacy_opaque`，不丢数据
3. 损坏旧档：导入失败时不写 native/backups，`state.json` 字节不变
4. 回滚：native 损坏时从 native 备份恢复，旧档源仍不动

真实旧档仍需主人只读副本，继续挂起。

## 合成样例

| 样例 | `state.json` 内容 |
| --- | --- |
| `missing` | `{"version":15,"name":"缺字段猪","coins":777}` |
| `extra` | `{"version":15,"name":"多字段猪","coins":888,"futureTopLevel":{"hello":"world"}}` |
| `corrupt` | `{"version":`（无效 JSON） |

脚本：`work/20261202-piggy-gpui/output/m2.3/run-migration.sh`（222，重复跑）。

## 结果

| 样例 | native | 名称 / 金币 | legacy 版本 | `legacy_opaque` | 源 `state.json` |
| --- | --- | --- | --- | --- | --- |
| missing | 写入 | 缺字段猪 / 777 | 15 | 空 | SHA 前后一致 |
| extra | 写入 | 多字段猪 / 888 | 15 | 含 `futureTopLevel` | SHA 前后一致 |
| corrupt | 不写 | 演示档（未迁移） | — | — | SHA 前后一致 |

- `missing` / `extra` 都写 `backups/state-v15-*.json`，内容与源 `state.json` 字节一致。
- `missing` 迁移后 `provenance.legacy_version=15`，`migration_chain=["v15->native-v1"]`。
- `extra` 的未知顶层字段保留在 `legacy_opaque.futureTopLevel`。
- `corrupt` 不创建 `piggy.save.json`、不创建 `backups/`，面板显示「旧档导入失败，保留 state.json 未改动」。
- 回滚测试：把 migration 后的 `piggy.save.json` 写成 `{broken:`，重启后面板从 `backups/piggy.save-v1-*.json` 恢复，保留 `piggy.save-corrupt-*.json`，名称/金币仍为缺字段猪/777。

CSV：`docs/notes/m2.3-migration.csv`

截图：

- `docs/notes/m2.3-missing.png`
- `docs/notes/m2.3-extra.png`
- `docs/notes/m2.3-corrupt.png`
- `docs/notes/m2.3-recover.png`

## 单测

新增 `piggy-core`：

- `corrupt_legacy_import_leaves_native_and_source_untouched`
  - 坏 JSON
  - 断言 native 不存在、backups 不存在、源文件字节不变

既有覆盖：

- `imports_v15_and_splits_owner_pig_opaque`（缺字段/多字段/opaque）
- `imports_v4_structural_chain`
- `rejects_pre_v4_and_defaults_missing_version_to_v7`
- store `legacy_import_copies_source_and_writes_native`

## 边界

- 仅合成旧档；真实旧档需主人只读副本，未验
- 迁移链覆盖 v4–v15；更老版本拒绝
- 损坏旧档不会自动清空源，也不会创建新档；面板用演示档
- 回滚是 native 备份恢复，不是“撤销导入”按钮
- 发布包未重打；v0.1.1 不受影响
