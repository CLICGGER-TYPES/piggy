# GPUI 0.2.2 xattr 兼容补丁

日期：2026-12-02

## 现象

在 Arch Linux + libc 0.2.191 上编译 `gpui 0.2.2` 失败：

```text
error[E0425]: cannot find value `ENOATTR` in crate `libc`
  --> xattr-0.2.3/src/sys/mod.rs
```

依赖链：

```text
gpui 0.2.2
└── gpui_http_client 0.2.2
    └── zed-async-tar 0.5.0-zed
        └── xattr 0.2.3
```

`xattr 0.2.3` 在 Linux 分支引用了 BSD/macOS 的 `ENOATTR`；新版 libc 在 Linux 不再提供该常量。

## 处理

- 将 `xattr 0.2.3` 复制到 `vendor/xattr`。
- Linux/Android 下 `ENOATTR` 映射为 `ENODATA`（Linux 上二者语义等价）。
- 在根 `Cargo.toml` 使用 `[patch.crates-io]` 指向 vendored 版本。

这是上游 GPUI 依赖的临时兼容补丁；GPUI 修复后应移除 vendor 和 patch。
