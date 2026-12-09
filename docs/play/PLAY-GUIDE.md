# 一键试玩指南（M4.4 play 包）

## 解包

```sh
tar -xzf piggy-0.1.0-alpha.0-linux-x86_64.tar.gz
cd piggy-0.1.0-alpha.0-linux-x86_64
```

## 启动（隔离存档，推荐）

```sh
./run.sh              # 面板 + 桌面小猪一起起（默认）
./run.sh --no-scene   # 只开面板
./run.sh --scene-only # 只开桌面小猪
```

`run.sh` 启动前先对要起的二进制跑 `bin/check-deps.sh` 依赖检查（失败会把原因打到终端并退出），
再同时启动桌面小猪场景与面板（`--no-scene` 只开面板，`--scene-only` 只开场景，
面板退出后场景子进程会被一并收掉，不留孤儿进程），
存档默认建在解包目录下的 `./save-data/`（脚本相对自身目录定位，不写死绝对路径）。
两边共用同一份存档：关掉面板窗口后桌面猪也会退出。

## ⚠️ 不要指向你现有存档目录

这个 play 包是**全新隔离**的试玩包，第一次启动会在你指定的目录里新建空档。
请不要把 `PIGGY_SAVE_DIR` 指到你现有猪的存档目录，也不要把旧存档拷进来覆盖，
以免把现有档弄乱。想用旧档时，先在本目录 `save-data/` 里试好，再另行备份迁移。

## 直接运行二进制（不用 run.sh）

```sh
./run.sh --no-scene            # 面板（bin/piggy-panel，即 piggy-gpui 二进制）
./bin/run-scene.sh            # 只开桌面小猪
# 联机房间服务（可选，本地默认 127.0.0.1:47824）：
./bin/piggy-room --addr 127.0.0.1:47824 --data-dir ./room-data
```

## 恢复 / 删除隔离档

- 删掉再玩：`rm -rf save-data`，下次启动重新建档。
- 找回来：`save-data/backups/` 里有迁移/导入前的备份 JSON，
  复制回 `save-data/piggy.save.json` 并重启面板即可。
- 本地云副本：设置页「云存档（本地目录）」点「立即同步」后，
  副本在 `save-data/cloud-save/`，可用来恢复。

## 环境变量速查

| 变量 | 作用 |
|---|---|
| `PIGGY_SAVE_DIR` | 存档目录（试玩时务必指到隔离目录） |
| `PIGGY_X` / `PIGGY_Y` | 面板窗口左上角坐标 |
| `PIGGY_START_ROUTE=online` | 启动直接进联机页 |
| `PIGGY_ROOM_AUTO=地址\|房间码\|名字` | 自动建房/加入（码为空为建房） |

完整功能见 `FEATURES.md`，已知限制见 `KNOWN-LIMITS.md`。
