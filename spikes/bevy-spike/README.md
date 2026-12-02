# Bevy spike

M0.2/G0 的一次性验证程序：512×512 透明窗口、Bevy 2D 猪、帧间隔统计。

```bash
cargo run --release --manifest-path spikes/bevy-spike/Cargo.toml
```

环境变量：

- `PIGGY_PRESENT=fifo|immediate|mailbox`
- `PIGGY_X` / `PIGGY_Y`：X11 窗口位置
- 默认跑 600 帧后打印 `FRAME_MS n=... p50=... p95=... p99=...` 并退出

它不属于主 workspace，不参与主 CI；Linux 产物由 `.github/workflows/bevy-spike.yml` 按需构建。
