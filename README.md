# piggy

GPUI + Bevy 的原生猪客户端（alpha 规划中）。

这是全新仓库，不复用旧 Electron/JS 客户端实现。当前处于合同与工程基座阶段。

## 目标

- 桌面 UI：GPUI
- 猪/场景/动画：Bevy
- 扩展：Rust → WASM，能力白名单、默认拒绝
- 联机：新协议 + 自建房间服务
- 一个 Rust 核心，GPUI 原生壳 + DSH WASM 壳（alpha 只做 GPUI）

## 文档

- [开发合同](docs/CONTRACT.md)
- [模块清单与依赖图](docs/ANNEX-A-MODULES.md)
- [性能基准](docs/ANNEX-B-PERF-BASELINE.md)

## 开发

```bash
cargo run -p piggy-gpui
cargo test --workspace
```

## 状态

alpha 合同 v0.1 已确认；M0.1 工程基座已建立，模块清单待冻结。尚未发布。

## 许可证

MIT
