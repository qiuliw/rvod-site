use dioxus::prelude::*;
use crate::{content, Icon, Route};
use crate::network::{AdaptivePaths, Network};
mod sections;
use sections::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/home.css") }
        document::Stylesheet { href: asset!("/assets/hosting.css") }
        main { id: "content", class: "home-page",
            section { class: "hero wrap",
                div { class: "hero-copy",
                    a {
                        class: "release-note",
                        href: "https://github.com/qiuliw/rvod",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        span { class: "release-tag", "v0.1" }
                        "100% Safe Rust · 24/24 Tests Passing"
                        span { "↗" }
                    }
                    p { class: "eyebrow hero-eyebrow",
                        span { class: "tiny-cross", "+" }
                        "Rvod（任播）· 去中心化流媒体加速 & P2P 直播引擎"
                    }
                    h1 {
                        "NAT 阻断"
                        br {}
                        span { class: "break-word", "中心链路" }
                        span { class: "accent", "，" }
                        br {}
                        "直连网格 "
                        span { class: "instead",
                            "自愈扩网"
                            span { class: "heading-dot", "." }
                        }
                    }
                    p { class: "hero-description",
                        "基于 rust-libp2p 与 quinn 构建 NAT 后韧性直连网格，融合 BLAKE3 逐片校验、通用委托拉取（Bridge）与多跳 P2P 直播，本地 :8031 即插即播。"
                    }
                    div { class: "hero-actions",
                        a {
                            class: "button primary",
                            href: "#start-building",
                            "快速部署"
                            Icon { name: "arrow" }
                        }
                        a {
                            class: "text-link",
                            href: "https://github.com/qiuliw/rvod",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "GitHub 源码"
                            span { "↗" }
                        }
                    }
                    p { class: "hero-footnote",
                        span { class: "status-dot" }
                        "#![forbid(unsafe_code)] · GPL-3.0 · 零外部数据库依赖"
                    }
                }
                Network {}
            }
            section { class: "intro-section wrap section-space", id: "how-it-works",
                div { class: "section-heading",
                    h2 {
                        "多路径自适应传输，"
                        br {}
                        em { "不依赖公网重中继。" }
                    }
                }
                div { class: "resilience-grid",
                    AdaptivePaths {}
                    ul { class: "feature-list", ConnectionFeatures {} }
                }
            }
            section { class: "quotes-section",
                div { class: "wrap quotes-grid", Testimonials {} }
            }
            section { class: "platform-section",
                div { class: "wrap",
                    div { class: "platform-heading",
                        div {
                            p { class: "eyebrow", "单二进制无头内核，内嵌 SQLite 3 WAL，播放器通过 :8031 即插即播。" }
                            h2 { "跨平台原生运行" }
                        }
                        span { class: "platform-spark", "aria-hidden": "true", "✳" }
                    }
                    div { class: "platform-grid",
                        for (label, file) in [
                            ("Linux", "Linux"),
                            ("macOS / Apple", "Apple"),
                            ("Windows", "Windows"),
                            ("Raspberry Pi", "RaspberryPi"),
                            ("Android", "Android"),
                            ("Browser HLS", "Browser"),
                        ]
                        {
                            div {
                                span {
                                    class: "platform-icon",
                                    "aria-hidden": "true",
                                    style: "mask-image: url('/img/platform-logos/{file}.svg')",
                                }
                                span { "{label}" }
                            }
                        }
                    }
                }
            }
            section { class: "savings-section section-space",
                div { class: "savings-content wrap", SavingsContent {} }
            }
            section { class: "open-section",
                div { class: "open-content wrap",
                    div {
                        p { class: "eyebrow", "GNU General Public License v3.0" }
                        h2 {
                            "开源自治，"
                            br {}
                            em { "永不锁死。" }
                        }
                    }
                    p { OpenSourceCopy {} }
                }
            }
            section {
                class: "solutions-section wrap section-space",
                id: "solutions",
                div { class: "section-label", "核心场景与架构能力" }
                div { class: "section-heading",
                    h2 {
                        "普通节点即网络，"
                        br {}
                        em { "按需插拔能力。" }
                    }
                    Link { class: "text-link", to: Route::Protocols {},
                        "查看 4-Crate 模块"
                        span { "↗" }
                    }
                }
                div { class: "solutions-grid", UseCaseCards {} }
            }
            section { class: "production-section",
                div { class: "wrap",
                    div { class: "section-label", "实测工程底线" }
                    div { class: "section-heading",
                        h2 {
                            "拒绝纸面参数，"
                            br {}
                            em { "混沌实验验证。" }
                        }
                        a {
                            class: "button primary",
                            href: "https://github.com/qiuliw/rvod",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "查看测试与代码"
                            Icon { name: "arrow" }
                        }
                    }
                    ul { class: "production-grid feature-list", ProductionFeatures {} }
                }
            }
            CodeExamples {}
            section { class: "protocol-section wrap section-space",
                div { class: "section-label", "4-Crate 100% Safe Rust" }
                div { class: "section-heading",
                    div {
                        h2 { "清晰克制的模块划分。" }
                        p {
                            "控制面与数据面严格隔离，GossipSub 绝不传输大流量媒体字节，所有外部数据写盘前强制通过 BLAKE3 或 Ed25519 校验。"
                        }
                    }
                    Link { to: Route::Protocols {}, class: "text-link",
                        "全部模块"
                        span { "↗" }
                    }
                }
                div { class: "protocol-grid",
                    for (i, p) in content::protocols().iter().take(3).enumerate() {
                        a { href: p.href.clone(), target: "_blank", rel: "noopener noreferrer",
                            span { class: "protocol-symbol",
                                if i == 0 {
                                    "▧"
                                } else if i == 1 {
                                    "⁙"
                                } else {
                                    "▤"
                                }
                            }
                            span { class: "card-arrow", "↗" }
                            h3 { "{p.title}" }
                            p { "{p.tagline}" }
                        }
                    }
                }
            }
            section { class: "closing wrap",
                p { class: "eyebrow", "100% Safe Rust · HTTP 206 / HLS · Origin Bridge" }
                h2 {
                    "立刻接入"
                    br {}
                    em { "Rvod 网格。" }
                }
                a {
                    class: "button primary",
                    href: "https://github.com/qiuliw/rvod",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "前往 GitHub"
                    Icon { name: "arrow" }
                }
                span { class: "closing-star", "✳" }
            }
        }
    }
}

#[component]
fn CodeExamples() -> Element {
    let mut active = use_signal(|| 0usize);
    let mut copied = use_signal(|| String::from("Copy"));
    let snippet = &content::snippets()[active()];
    let highlighted = crate::highlight::highlight(&snippet.code, &snippet.language);
    rsx! {
        section { class: "code-section wrap section-space", id: "start-building",
            div { class: "code-layout",
                div { class: "code-copy",
                    p { class: "eyebrow", "开箱即用 · Docker / 原生二进制" }
                    h2 {
                        "快速"
                        br {}
                        em { "启动。" }
                    }
                    p {
                        "从单机 Docker Compose 到公网 NAT 自治网格与 Biscuit 鉴权 Bridge，几条命令即可拉起。"
                    }
                    a {
                        class: "text-link",
                        href: "https://github.com/qiuliw/rvod/blob/main/docs/INSTALL.md",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "阅读完整安装指南"
                        span { "↗" }
                    }
                }
                div { class: "code-window",
                    div {
                        class: "code-tabs",
                        role: "tablist",
                        "aria-label": "Deployment example",
                        for (i, s) in content::snippets().iter().enumerate() {
                            button {
                                role: "tab",
                                id: "code-tab-{i}",
                                "aria-controls": "code-panel",
                                "aria-selected": active() == i,
                                class: if active() == i { "active" } else { "" },
                                onclick: move |_| {
                                    active.set(i);
                                    copied.set("Copy".into());
                                },
                                "{s.title}"
                            }
                        }
                    }
                    div { class: "code-title mono",
                        span { "{snippet.label}" }
                        button {
                            onclick: move |_| async move {
                                let json = serde_json::to_string(&content::snippets()[active()].code).unwrap();
                                let mut eval = document::eval(
                                    &format!("dioxus.send(await window.iroh.copy({json}))"),
                                );
                                let ok = eval.recv::<bool>().await.unwrap_or(false);
                                copied.set(if ok { "Copied ✓" } else { "Select code to copy" }.into());
                            },
                            "{copied}"
                        }
                    }
                    pre {
                        id: "code-panel",
                        role: "tabpanel",
                        "aria-labelledby": "code-tab-{active}",
                        tabindex: "0",
                        code {
                            for (n, tokens) in highlighted.iter().enumerate() {
                                span { class: "code-line",
                                    span {
                                        class: "line-number",
                                        "aria-hidden": "true",
                                        "{n+1:02}"
                                    }
                                    span {
                                        for token in tokens {
                                            span { class: token.class, "{token.text}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "code-status",
                        span {
                            i { class: "status-dot" }
                            "rvod-terminal · HTTP 206 & HLS :8031"
                        }
                        span { "UTF-8" }
                    }
                }
            }
        }
    }
}
