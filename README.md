# Rust Dioxus 跨平台 Launch Demo

## 简介

演示 Dioxus **一套代码、多平台启动**的核心模式：同一个 `App` 组件 + 同一个 `dioxus::launch(App)` 入口，通过 Cargo feature 或 `dx --platform` 切换 Web / Desktop 渲染器。

## 快速开始

### 环境要求

- Rust 稳定版 + Cargo
- **Dioxus 0.7** + **dx CLI 0.7.x**
- Web：`wasm32-unknown-unknown` 目标
- Desktop：macOS / Windows / Linux 原生编译环境

### 运行 Web

```bash
cd rust-dioxus-cross-platform-launch-demo
dx serve --web
```

### 运行 Desktop

```bash
dx serve --desktop
```

会打开原生窗口，UI 与 Web 版相同。

验证编译：

```bash
cargo check --features web
cargo check --features desktop
```

## 注意事项

- 平台标签由 `cfg!(feature = "...")` **编译期**决定，不是运行时探测
- 同一份 `src/main.rs` 不要写 `#[cfg]` 分支 UI；平台差异交给 feature 和 `launch`
- Desktop 首次编译较慢，需拉取 wgpu/tao 等依赖

## 教程

### 关键概念

Dioxus 0.7 统一了启动 API。以前 web/desktop 各用不同 crate 的 launch，现在：

```rust
fn main() {
    dioxus::launch(App);
}
```

配合 `Cargo.toml` features：

```toml
[features]
default = ["web"]
web = ["dioxus/web"]
desktop = ["dioxus/desktop"]
```

`dx serve --web` 等价于 `cargo build --features web`；`--desktop` 同理。

### Demo 原理

`App` 组件完全平台无关。`platform_label()` 和 `renderer_name()` 仅在页面顶部展示当前编译目标，帮助确认你跑的是哪个平台。

计数器交互两平台一致，证明业务 UI 可零修改复用。

### 关键代码解读

```rust
dioxus::launch(App);
```

`launch` 读取 enabled feature，选择 web（WASM + DOM）或 desktop（原生窗口 + WGPU）渲染器，挂载同一棵组件树。

```toml
web = ["dioxus/web"]
desktop = ["dioxus/desktop"]
```

feature 只启用对应渲染后端依赖，未启用的平台代码不会链入二进制。

## 本 Demo 展示的能力

- 统一 `dioxus::launch` 入口
- Cargo feature 切换 web / desktop
- 平台无关的共用 `App` 组件
- `dx serve --web` / `--desktop` 开发流程
- 编译期平台标识（`cfg!(feature)`）

## 延伸

Mobile（iOS/Android）同样通过 feature 扩展，本 demo 未启用以降低环境门槛。Fullstack 可与 web/desktop 组合，见 `rust-dioxus-fullstack-server-fn-demo`。
