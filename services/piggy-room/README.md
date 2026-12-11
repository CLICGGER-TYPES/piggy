# piggy-room

自建联机房间服务（M3.1 协议 v1 + 服务核心；M3.2 持久化/健康/管理面）。

- 单进程、内存房间表；默认 `127.0.0.1:47824`
- 协议：`piggy-room/1`，TCP 或 TLS + NDJSON（一行一 JSON 帧）
- 房间码 6 位（去掉 `0/O/1/I`）；加入凭证 32 字节随机 token，服务端只存 SHA-256
- 每连接令牌桶限流（20 突发 / 10 帧每秒）、连接/房间/座位上限
- 旧错误码 1..26 保持原编号；`BAD_PASSWORD` 为 27，`BAD_ACCESS_KEY` 为 28
- 可选持久化：原子 `state.json`（0600）、损坏档留档、重启恢复座位/token
- `/health` HTTP 探针、本地 0600 admin socket、可选的远程 Web 管理台

设计：`docs/notes/m3.1-room-protocol.md`、`docs/notes/m3.2-persist.md`。

## 构建与测试

```sh
cargo build -p piggy-room --bins --examples
cargo test -p piggy-room
cargo clippy -p piggy-room --all-targets -- -D warnings
cargo fmt --all -- --check
```

TLS 集成测试使用 `openssl` 生成临时证书。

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

## 多人房与 TLS

- `--max-players N` 设置新房间的默认容量（2–4，默认 2），`create.data.max_players` 可覆盖。
- `create.data.password` 去除首尾空白后最多 32 字，`join.data.password` 用于首次加入。有效座位凭证可直接恢复。
- `chat` 支持文字和表情，`interact` 支持 `pet/feed/gift/wave`，`game` 支持 `start/move/cancel`。三类房间事件都发给包括发起者在内的在线成员，事件的 `room` 是房间码。
- `room_game` 和房间快照在结算时公开出拳。取消回合会发送 `game: null`，比分会带入下一轮。
- 同时设置 `--tls-cert`（PEM 证书链）和 `--tls-key`（PEM 私钥）即可启用游戏 TLS。`PIGGY_ROOM_ACCESS_KEY` 或 `--access-key` 配置访问密钥，客户端在 `hello.data.access_key` 提交。

## LAN 发现（M3.5）

- UDP 47826，广播自身 + 响应客户端查询；报文含 `addr/port/rooms/tls`。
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

## Web 管理台

`--admin-http IP:PORT` 开启管理台。通过 `PIGGY_ROOM_ADMIN_TOKEN` 或 `--admin-token` 配置至少 8 个可见 ASCII 字符的 Bearer token。浏览器打开监听地址的根路径后输入 token。传入 `--admin-https` 时，管理台复用游戏 TLS 证书和私钥。

`GET /api/stats`、`/api/rooms`、`/api/bans`、`/api/whitelist` 和 `/api/audit?limit=100` 提供状态与审计记录。管理台的踢人、封禁、解封和白名单修改需要 `--data-dir` 或显式的 `--audit-log`，审计操作人记为 `http:<peer_ip>`。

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

能恢复：房间码、容量、密码哈希、seq、host、玩家 id/名字/座位/角色、token hash、next_player。
不能恢复：TCP 连接、在线状态（统一按离线载入）、未发送事件、请求重放窗口、限流桶、
未落盘的宽限剩余时间、聊天记录和对局比分。

## 未验证 / 后续

- M3.3：GPUI 客户端接入、两层入口、邀请串
- M3.4：kick/ban/whitelist 与审计
- M3.5：两台真机 1v1、LAN 发现、断线重连体验
- 跨子网/NAT、长时间运行、恶意流量压测
