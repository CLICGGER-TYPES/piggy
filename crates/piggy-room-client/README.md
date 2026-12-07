# piggy-room-client

M3.3a 客户端联机网络层（纯逻辑，不含 GPUI 界面）。

- 复用 `piggy-room` 的协议帧/错误码，不复制协议实现
- 状态机：`Disconnected / Connecting / Joined / Reconnecting / Fatal`
- 断线重连：250ms 起指数退避、30s 封顶、token 重新 `join`、重连后 diff 座位/成员
- 事件：`StateChanged` / `PlayerJoined` / `PlayerLeft` / `SeatChanged` /
  `RoomState` / `Escalation` / `Left`
- 错误映射：18 个 `ClientErrorCode`，中英文案集中在 `src/error.rs`
- 时钟 `Clock` 与传输 `Transport` 可注入；真实实现 `SystemClock` / `TcpTransport`

设计：`docs/notes/m3.3a-client.md`。

## 用法

```rust
use std::sync::Arc;
use piggy_room_client::client::{ClientConfig, RoomClient};
use piggy_room_client::clock::SystemClock;
use piggy_room_client::transport::TcpTransport;

let mut client = RoomClient::new(
    ClientConfig::default(),
    Box::new(TcpTransport::new()),
    Arc::new(SystemClock),
);

client.connect_create("127.0.0.1:47824", "甲")?; // 或 connect_join / connect_resume / connect_invite

loop {
    for event in client.poll() {
        // UI 消费事件；单测用假 Tick
        let _ = event;
    }
    std::thread::sleep(std::time::Duration::from_millis(16));
}
```

- `poll()` 由 UI 定时器驱动，不阻塞；握手超时/重连均由注入时钟判定。
- `leave()` 发请求，结果通过 `poll()` 的 `Left` 事件返回。
- `request_state()` 主动刷新快照。
- `room_invite()` 只含地址+房间码，**不包含座位 token**。

## 初始化 / 恢复

- `connect_create(addr, name)`
- `connect_join(addr, code, name)`
- `connect_resume(addr, code, token)`（已有凭证，如应用保存后重开）
- `connect_invite(&RoomInvite, name)`；邀请串格式
  `piggy-room://<addr>/<CODE>[?token=<64hex>]`

M3.3a 不持久化 token；应用重启后的恢复由 M3.3b 决定是否保存到本地。

## LAN 发现

```rust
let found = piggy_room_client::discovery::discover_on(47826, Duration::from_millis(900))?;
for packet in found {
    println!("{}:{} {:?}", packet.addr, packet.port, packet.rooms);
}
```

UDP 广播查询 + 900ms 收集，按 `instance` 去重取最新；只接受
`piggy-room-discovery` v1 且字段合法的包。示例：`examples/discover.rs`。

## 测试

```sh
cargo test -p piggy-room-client
cargo clippy -p piggy-room-client --all-targets -- -D warnings
cargo fmt --all -- --check
```

21 条测试：错误/邀请串 9 条 lib + 12 条假钟/假传输行为测试（握手超时、连接失败、
服务端断开自动重连、重连期间 state 保留、座位变化、被踢不重连、退避封顶、
满房/版本不匹配、leave、state 同步）。回环见 `scripts/m3.3a-evidence.sh`。

## UI（M3.3b）

GPUI「联机」页已接入本 crate（`apps/piggy-gpui/src/pages/online.rs`），
两层入口/状态视图/事件接线见 `docs/notes/m3.3b-ui.md`。

## M3.3b 需要的 UI 入口清单

- 入口：面板「联机」两层 —— 本地 `127.0.0.1` / 服务器地址；「创建房间」「加入房间」
  「粘贴邀请串」。
- 输入：猪名、服务器地址、6 位房间码或邀请串；地址/邀请串校验失败用
  `ClientError::zh()`。
- 状态显示：Connecting 转圈；Joined 展示房间码/邀请串/玩家列表/自己的座位；
  Reconnecting 顶部条 + 下次重试倒计时（`next_retry_at_ms()`）；
  Fatal 弹层显示错误文案和「重试 / 返回」。
- 事件接线：`RoomState` 刷新列表；`PlayerJoined/Left` toast；
  `SeatChanged` 高亮自己座位；`Escalation` 横幅/弹层；`Left` 关闭房间页。
- 操作：创建、加入、离开、复制邀请串、手动断开；M3.3b 不接 kick/ban 按钮。

## 未验证

- GPUI UI（M3.3b）、真机/跨子网/TLS
- 被踢的真实服务端实现（M3.4 才返回 `KICKED`）
- 应用重启后的 token 持久化/恢复
