# piggy-room

自建联机房间服务（M3.1：协议 v1 + 服务核心）。

- 单进程、内存房间表；默认 `127.0.0.1:47824`
- 协议：TCP + NDJSON（一行一 JSON 帧），`hello` → `create/join/state/leave/ping`
- 房间码 6 位（去掉 `0/O/1/I`）；加入凭证 32 字节随机 token，服务端只存 SHA-256
- 每连接令牌桶限流（20 突发 / 10 帧每秒）、连接/房间/座位上限
- 错误码 1..23 稳定可枚举

设计、状态机和错误码表：`docs/notes/m3.1-room-protocol.md`。

## 构建与测试

```sh
cargo build -p piggy-room --bins --examples
cargo test -p piggy-room
cargo clippy -p piggy-room --all-targets -- -D warnings
cargo fmt --all -- --check
```

## 运行

```sh
piggy-room --addr 127.0.0.1:47824
# 可选：--max-rooms 256 --max-players 2 --max-connections 512
#       --rate 20 --refill 10 --idle-timeout 90 --no-log
```

启动后 stdout 打印一行 `event=start`，之后每个连接/操作打印一行脱敏日志（不打印 token）。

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

## 本机回环

```sh
cargo build -p piggy-room --bins --examples
scripts/m3.1-loopback.sh
```

脚本起一个服务进程，用 `player-a` / `player-b` 两个客户端实例完成
创建 → 加入 → state → leave，并跑两连接事件推送 demo；证据写到
`work/20261202-piggy-gpui/output/m3.1-loopback/`。

## 未验证 / 后续

- M3.2：落盘、重启恢复、健康检查、admin socket、TLS/反代部署
- M3.3：GPUI 客户端接入、两层入口、邀请串
- M3.4：kick/ban/whitelist 与审计
- M3.5：两台真机 1v1、LAN 发现、断线重连体验
- 未验证：跨子网/NAT、TLS、长时间运行、恶意流量压测
