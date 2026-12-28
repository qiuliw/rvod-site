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
                        "Rust · 24/24 Tests Passing"
                        span { "↗" }
                    }
                    p { class: "eyebrow hero-eyebrow",
                        span { class: "tiny-cross", "+" }
                        "Rvod（任播）"
                    }
                    h1 {
                        "面向流媒体的"
                        br {}
                        span { class: "break-word", "点对点" }
                        span { class: "accent", "传输" }
                        br {}
                        "直连"
                        span { class: "instead",
                            "网格"
                            span { class: "heading-dot", "." }
                        }
                    }
                    p { class: "hero-description",
                        "基于 rust-libp2p 与 QUIC 构建的去中心化点播加速与多跳 P2P 直播引擎，本地提供标准 HTTP 206 与 HLS 接口。"
                    }
                    div { class: "hero-actions",
                        a {
                            class: "button primary",
                            href: "#start-building",
                            "快速开始"
                            Icon { name: "arrow" }
                        }
                        a {
                            class: "text-link",
                            href: "https://github.com/qiuliw/rvod",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "查看源码"
                            span { "↗" }
                        }
                    }
                    p { class: "hero-footnote",
                        span { class: "status-dot" }
                        "GPL-3.0 · Rust · HTTP 206 & HLS"
                    }
                }
                Network {}
            }
            section { class: "intro-section wrap section-space", id: "how-it-works",
                div { class: "section-heading",
                    h2 {
                        "在 NAT 之后，"
                        br {}
                        em { "直接建立连接。" }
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
                            p { class: "eyebrow", "单二进制无头服务，内置 SQLite 3，本地 :8031 标准协议输出。" }
                            h2 { "跨平台运行" }
                        }
                        span { class: "platform-spark", "aria-hidden": "true", "✳" }
                    }
                    div { class: "platform-grid",
                        for (label, file) in [
                            ("Linux", "Linux"),
                            ("macOS", "Apple"),
                            ("Windows", "Windows"),
                            ("Raspberry Pi", "RaspberryPi"),
                            ("Android", "Android"),
                            ("Browser", "Browser"),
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
                        p { class: "eyebrow", "GPL-3.0" }
                        h2 {
                            "开放源码，"
                            br {}
                            em { "自主部署。" }
                        }
                    }
                    p { OpenSourceCopy {} }
                }
            }
            section {
                class: "solutions-section wrap section-space",
                id: "solutions",
                div { class: "section-label", "核心能力" }
                div { class: "section-heading",
                    h2 {
                        "适用于点播、"
                        br {}
                        em { "直播与群组分发。" }
                    }
                    Link { class: "text-link", to: Route::Protocols {},
                        "浏览全部模块"
                        span { "↗" }
                    }
                }
                div { class: "solutions-grid", UseCaseCards {} }
            }
            section { class: "production-section",
                div { class: "wrap",
                    div { class: "section-label", "工程规范" }
                    div { class: "section-heading",
                        h2 {
                            "面向长期运行的"
                            br {}
                            em { "系统设计。" }
                        }
                        a {
                            class: "button primary",
                            href: "https://github.com/qiuliw/rvod",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "阅读文档"
                            Icon { name: "arrow" }
                        }
                    }
                    ul { class: "production-grid feature-list", ProductionFeatures {} }
                }
            }
            CodeExamples {}
            section { class: "protocol-section wrap section-space",
                div { class: "section-label", "模块化架构" }
                div { class: "section-heading",
                    div {
                        h2 { "三个核心 Crate。" }
                        p {
                            "控制面、数据面与协议层相互独立，公网普通节点内置限流 Relay v2 与可选 Bridge，无需独立服务端即可自治组网。"
                        }
                    }
                    Link { to: Route::Protocols {}, class: "text-link",
                        "查看全部"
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
                p { class: "eyebrow", "Rust · QUIC · HTTP 206 · HLS" }
                h2 {
                    "开始使用"
                    br {}
                    em { "Rvod。" }
                }
                a {
                    class: "button primary",
                    href: "https://github.com/qiuliw/rvod",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "访问 GitHub"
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
                    p { class: "eyebrow", "Docker / 二进制部署" }
                    h2 {
                        "快速"
                        br {}
                        em { "部署。" }
                    }
                    p {
                        "支持 Docker Compose 与独立二进制运行，无需额外数据库或外部运行时。"
                    }
                    a {
                        class: "text-link",
                        href: "https://github.com/qiuliw/rvod/blob/main/docs/INSTALL.md",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "安装指南"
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
                            "rvod-terminal · :8031"
                        }
                        span { "UTF-8" }
                    }
                }
            }
        }
    }
}
