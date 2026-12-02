# piggy-scene

M0.5 猪场景检查点：透明 512×512 Bevy 窗口、猪立绘、待机浮动、悬停放大、点击弹跳。

```bash
cargo run --release --manifest-path apps/piggy-scene/Cargo.toml
```

环境变量：

- `PIGGY_PRESENT=fifo|immediate|mailbox`
- `PIGGY_FRAMES=600`：跑 600 帧后打印 `FRAME_MS` 并退出；默认 0 常驻
