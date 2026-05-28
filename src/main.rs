// 引入 Dioxus 预导入
use dioxus::prelude::*;

// 程序入口：同一入口函数，不同 feature 走不同渲染后端
fn main() {
    // @rule 跨平台核心：只改 Cargo feature / dx --platform，App 组件代码不动
    dioxus::launch(App);
}

// 编译期判断当前目标平台，生成静态标签文字
fn platform_label() -> &'static str {
    // desktop feature 启用时为原生窗口
    if cfg!(feature = "desktop") {
        "Desktop（原生窗口 / WGPU）"
    } else {
        // 默认 web feature
        "Web（浏览器 / WASM）"
    }
}

// 编译期判断渲染器名称，便于 README 对照
fn renderer_name() -> &'static str {
    if cfg!(feature = "desktop") {
        "dioxus-desktop"
    } else {
        "dioxus-web"
    }
}

// @rule App 组件在 web/desktop 完全共用，禁止在此写平台分支 UI 逻辑
// 根组件：与平台无关的业务 UI
#[component]
fn App() -> Element {
    // 计数器状态，两平台行为一致
    let mut count = use_signal(|| 0);

    rsx! {
        main {
            style: "font-family: system-ui, sans-serif; max-width: 560px; margin: 0 auto; padding: 24px;",
            h1 {
                style: "margin: 0 0 8px;",
                "Dioxus 跨平台 Launch Demo"
            }
            // 平台信息卡片：标签来自编译期 cfg，非运行时检测
            section {
                style: "background: #eff6ff; border: 1px solid #bfdbfe; border-radius: 12px; padding: 16px; margin-bottom: 24px;",
                p {
                    style: "margin: 0 0 8px; color: #1e40af; font-weight: bold;",
                    "当前编译目标: {platform_label()}"
                }
                p {
                    style: "margin: 0; color: #1d4ed8; font-size: 14px;",
                    "渲染器 crate: {renderer_name()}"
                }
            }
            p {
                style: "color: #64748b; margin: 0 0 24px;",
                "下方计数器 UI 在 Web 与 Desktop 完全相同，仅启动命令不同。"
            }
            // 共用业务 UI
            p {
                style: "font-size: 2rem; font-weight: bold; margin: 0 0 16px;",
                "count = {count()}"
            }
            div {
                style: "display: flex; gap: 8px;",
                button {
                    style: "padding: 8px 16px; cursor: pointer;",
                    onclick: move |_| count += 1,
                    "+1"
                }
                button {
                    style: "padding: 8px 16px; cursor: pointer;",
                    onclick: move |_| count.set(0),
                    "重置"
                }
            }
            // 启动说明
            pre {
                style: "margin-top: 24px; padding: 12px; background: #f8fafc; border-radius: 8px; font-size: 13px; overflow-x: auto;",
                "Web:     dx serve --web\nDesktop: dx serve --desktop"
            }
        }
    }
}
