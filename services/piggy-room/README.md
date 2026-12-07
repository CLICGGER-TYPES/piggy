# piggy-room

自建联机房间服务（M3.1 协议 v1 + 服务核心；M3.2 持久化/健康/管理面）。

- 单进程、内存房间表；默认 `127.0.0.1:47824`
- 协议：TCP + NDJSON（一行一 JSON 帧），`hello` → `create/join/state/leave/ping`
- 房间码 6 位（去掉 `0/O/1/I`）；加入凭证 32 字节随机 token，服务端只存 SHA-256
- 每连接令牌桶限流（20 突发 / 10 帧每秒）、连接/房间/座位上限
- 错误码 1..23 稳定可枚举
- 可选持久化：原子 `state.json`（0600）、损坏档留档、重启恢复座位/token
- `/health` HTTP 探针 + 本地 0600 admin socket（ping/stats/dump，只读）

设计：`docs/notes/m3.1-room-protocol.md`、`docs/notes/m3.2-persist.md`。

## 构建与测试

```sh
cargo build -p piggy-room --bins --examples
cargo test -p piggy-room
cargo clippy -p piggy-room --all-targets -- -D warnings
cargo fmt --all -- --check
```

当前 77 条测试：47 lib（协议/房间码/token/限流/房间表/store）+ 8 CLI + 5 持久化/健康/admin
集成 + 17 TCP 协议集成。

## 运行

```sh
# 纯内存（M3.1 行为）
piggy-room --addr 127.0.0.1:47824

# 持久化 + 健康 + admin（推荐）
piggy-room --addr 127.0.0.1:47824 \
  --data-dir /var/lib/piggy-room \
  --health-listen 127.0.0.1:47825
```

`--data-dir DIR` 自动使用 `DIR/state.json` 与 `DIR/admin.sock`；也可用 `--state-file`、
`--admin-socket` 单独覆盖。`--no-persist` / `--no-health` / `--no-admin` 关闭对应服务。
启动后 stdout 每个连接/操作一行脱敏日志（不打印 token）。

```sh
curl -fsS http://127.0.0.1:47825/health
roomctl --socket /var/lib/piggy-room/admin.sock admin ping
roomctl --socket /var/lib/piggy-room/admin.sock --pretty admin dump
```

健康判据：`200 ok` 正常；`200 degraded` 表示本次启动从损坏档恢复（历史状态已留档）；
`503 unhealthy` 表示最近一次写盘失败（内存仍服务，但重启会丢数据）。

## LAN 发现（M3.5）

- UDP 47826，广播自身 + 响应客户端查询；报文含 `addr/port/rooms`。
- 启动参数：`--discovery-port N`（默认 47826）、`--no-discovery`、`--advertise-addr IP`。
- 只在同一广播域有效；发现列表由客户端联机页消费。

## 管理面（M3.4，本地 socket 0600）

```sh
roomctl --socket /var/lib/piggy-room/admin.sock admin kick --room ABC234 --player 00000001
roomctl --socket ... admin ban --scope global --player 乙 --duration 1h
roomctl --socket ... admin unban --id ban-...
roomctl --socket ... admin list-bans
roomctl --socket ... admin whitelist on|off|list
roomctl --socket ... admin whitelist add --player 丙
```

- kick 发送 `KICKED`（410 语义）并断开；客户端 Fatal 不自动重连。
- ban 支持 global/单房、player id/昵称/显式 IP、可选时长；落盘 `admin.json`。
- whitelist 开启后非白名单 join → `WHITELIST_DENIED`；create 不受限。
- 审计写 `audit.log`（0600，1 MiB 轮转保留 5 份）；审计不可写时变更拒绝。
- admin/审计文件由 `--data-dir` 自动派生，也可 `--policy-file` / `--audit-log`。

## 一键脚本

```sh
PIGGY_ROOM_DATA=/var/lib/piggy-room scripts/room-serve.sh start
scripts/room-serve.sh status
scripts/room-serve.sh backup
scripts/room-serve.sh stop
```

pid 文件、`/health` 等待、日志 1 MiB 轮转保留 5 份、备份名唯一保留 10 份；
脚本不使用 `rm -rf`。

## roomctl（调试客户端）

```sh
roomctl create --name 甲
roomctl join --code ABC234 --name 乙
roomctl state --code ABC234 --token <token>
roomctl leave --code ABC234 --token <token>
roomctl ping
```

`--addr` 默认 `127.0.0.1:47824`；`--field /data/room/code` 只打印 JSON 指针字段；
出错时退出码 1 并打印 `{"op":"error",...}`。

## 本机回环与 M3.2 证据

```sh
cargo build -p piggy-room --bins --examples
scripts/m3.1-loopback.sh          # 协议回环 13 项
scripts/m3.2-evidence.sh          # 持久化/重启/损坏档/admin/幂等 + M3.1 回归
```

证据：`work/20261202-piggy-gpui/output/m3.1-loopback/`、
`work/20261202-piggy-gpui/output/m3.2-persist/`。

## 恢复边界

能恢复：房间码、seq、host、玩家 id/名字/座位/角色、token hash、next_player。
不能恢复：TCP 连接、在线状态（统一按离线载入）、未发送事件、请求重放窗口、限流桶、
未落盘的宽限剩余时间。对局内状态（比分/回合）尚不存在，M3.4/M3.5 加字段时需升 schema。

## 未验证 / 后续

- M3.3：GPUI 客户端接入、两层入口、邀请串
- M3.4：kick/ban/whitelist 与审计
- M3.5：两台真机 1v1、LAN 发现、断线重连体验
- 跨子网/NAT、TLS、长时间运行、恶意流量压测
