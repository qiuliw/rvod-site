mod auth;
use dioxus::prelude::*;
mod contact;
mod contact_fields;
mod content;
mod enterprise;
mod highlight;
mod home;
mod hosting;
mod metadata;
mod network;
mod observability;
mod pages;
#[cfg(not(target_arch = "wasm32"))]
pub mod prerender;
mod pricing;
mod service_art;
mod solutions;
use home::Home;
use pages::{Blog, Content, Protocols};
use pricing::Pricing;
use solutions::Solutions;

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/blog")]
    Blog {},
    #[route("/proto")]
    Protocols {},
    #[route("/pricing")]
    Pricing {},
    #[route("/solutions")]
    Solutions {},
    #[route("/:..segments")]
    Content { segments: Vec<String> },
}

#[component]
pub fn App() -> Element {
    use_effect(|| {
        document::eval("window.iroh.activate()");
    });
    rsx! {
        document::Stylesheet { href: asset!("/assets/style.css") }
        document::Stylesheet { href: asset!("/assets/contact.css") }
        Router::<Route> {}
    }
}
#[component]
fn Shell() -> Element {
    let route = use_route::<Route>().to_string();
    let metadata = metadata::for_path(&route);
    use_effect(use_reactive((&metadata,), |(metadata,)| {
        document::eval(&format!(
            "window.iroh.setMetadata({})",
            serde_json::to_string(&metadata).unwrap()
        ));
    }));
    let mut search_open = use_signal(|| false);
    let contact = use_signal(|| None::<&'static str>);
    use_context_provider(|| contact);
    rsx! {
        a { class: "skip-link", href: "#content", "Skip to content" }
        header { class: "site-header",
            div { class: "nav-inner",
                Link { to: Route::Home {}, class: "wordmark", "aria-label": "Rvod home",
                    RvodWordmark {}
                }
                nav { class: "desktop-nav", "aria-label": "Main navigation",
                    a { href: "/#how-it-works", "网络传输" }
                    Link { to: Route::Protocols {}, "核心模块" }
                    a { href: "/#start-building", "快速开始" }
                    a { href: "/#solutions", "使用场景" }
                    a { href: "https://github.com/qiuliw/rvod", target: "_blank", rel: "noopener noreferrer", "GitHub" span { class: "external", "↗" } }
                }
                div { class: "nav-actions",
                    button { class: "icon-button search-trigger", title: "Search the site", "aria-label": "Search the site", onclick: move |_| search_open.set(true), Icon { name: "search" } }
                    a { class: "icon-button github-link", href: "https://github.com/qiuliw/rvod", target: "_blank", rel: "noopener noreferrer", "aria-label": "Rvod on GitHub", Icon { name: "github" } }
                    button { class: "icon-button theme-toggle", title: "Switch color theme", "aria-label": "Switch color theme", onclick: |_| { document::eval("window.iroh.toggleTheme()"); },
                        span { class: "theme-dark", Icon { name: "sun" } }
                        span { class: "theme-light", Icon { name: "moon" } }
                    }
                    a { class: "button nav-cta", href: "/#start-building", "立即部署" span { "↗" } }
                    details { class: "mobile-nav",
                        summary { "aria-label": "Open navigation", Icon { name: "menu" } }
                        nav { class: "nav-menu", "aria-label": "Mobile navigation",
                            a { href: "/#how-it-works", "韧性组网" }
                            Link { to: Route::Protocols {}, "核心模块" }
                            a { href: "/#start-building", "快速开始" }
                            a { href: "/#solutions", "应用场景" }
                            a { href: "https://github.com/qiuliw/rvod", "GitHub ↗" }
                        }
                    }
                }
            }
        }
        Outlet::<Route> {}
        Footer {}
        if search_open() { SearchDialog { onclose: move |_| search_open.set(false) } }
        if let Some(source) = contact() { contact::ContactDialog { source } }
    }
}
#[component]
fn RvodWordmark() -> Element {
    rsx! {
        svg {
            class: "rvod-wordmark-svg",
            view_box: "0 0 340 112",
            width: 102,
            height: 34,
            fill: "none",
            "aria-label": "Rvod",
            g {
                transform: "translate(-14, -4) scale(0.51)",
                stroke: "var(--accent)",
                stroke_width: "14",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                fill: "none",
                path { d: "M 46 210 L 46 82 A 62 62 0 0 1 108 20 A 56 56 0 0 1 164 76 A 50 50 0 0 1 114 126 A 44 44 0 0 1 70 82 A 38 38 0 0 1 108 44 A 32 32 0 0 1 140 76 A 26 26 0 0 1 114 102 A 20 20 0 0 1 94 82 A 14 14 0 0 1 108 68 A 8 8 0 0 1 116 76" }
                path { d: "M 74 128 Q 96 180 156 198" }
                path { d: "M 68 158 Q 84 188 118 204" }
                path { d: "M 64 188 Q 72 199 88 210" }
            }
            g {
                stroke: "currentColor",
                stroke_width: "11",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                fill: "none",
                path { d: "M 86 44 L 114 101 L 142 44" }
                circle { cx: "194", cy: "72.5", r: "28.5" }
                circle { cx: "278", cy: "72.5", r: "28.5" }
                path { d: "M 306.5 16 L 306.5 101" }
            }
        }
    }
}

#[component]
fn Icon(name: &'static str) -> Element {
    let path = match name {
        "chevron-down" => "M6 9l6 6 6-6",
        "sun" => {
            "M12 3v1m0 16v1M3 12h1m16 0h1M5.6 5.6l.7.7m11.4 11.4.7.7M5.6 18.4l.7-.7M17.7 6.3l.7-.7M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z"
        }
        "moon" => "M20.5 14A8.6 8.6 0 0 1 10 3.5 8.6 8.6 0 1 0 20.5 14Z",
        "search" => "M21 21l-5-5M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z",
        "menu" => "M4 7h16M4 12h16M4 17h16",
        "github" => {
            "M9 19c-4 1-4-2-6-2m12 5v-4c0-1 .1-1.5-.5-2 3-.3 6-1.5 6-6a5 5 0 0 0-1.3-3.5 4.5 4.5 0 0 0-.1-3.5s-1.1-.4-3.6 1.3a12 12 0 0 0-6.5 0C6.5 2.6 5.4 3 5.4 3a4.5 4.5 0 0 0-.1 3.5A5 5 0 0 0 4 10c0 4.5 3 5.7 6 6-.6.5-.6 1.5-.6 2v4"
        }
        _ => "M5 12h14m-6-6 6 6-6 6",
    };
    rsx! { svg { width: 20, height: 20, view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", path { d: path } } }
}
#[component]
fn Footer() -> Element {
    rsx! {
        footer { class: "site-footer",
            div { class: "footer-main wrap",
                div { class: "footer-brand",
                    Link { to: Route::Home {}, class: "wordmark",
                        RvodWordmark {}
                    }
                    p { "去中心化流媒体加速与 P2P 直播引擎。" }
                    a { class: "mono footer-made", href: "https://github.com/n0-computer/iroh.computer", target: "_blank", rel: "noopener noreferrer", "Site template adapted from n0-computer/iroh.computer (CC-BY 4.0) ↗" }
                }
                div {
                    h3 { "架构" }
                    a { href: "/#how-it-works", "韧性直连组网" }
                    Link { to: Route::Protocols {}, "4-Crate 模块" }
                    a { href: "/#start-building", "快速部署" }
                    a { href: "/#solutions", "应用场景" }
                }
                div {
                    h3 { "文档" }
                    a { href: "https://github.com/qiuliw/rvod/blob/main/docs/INSTALL.md", target: "_blank", rel: "noopener noreferrer", "安装指南 ↗" }
                    a { href: "https://github.com/qiuliw/rvod/blob/main/docs/CONFIGURATION.md", target: "_blank", rel: "noopener noreferrer", "配置说明 ↗" }
                    a { href: "https://github.com/qiuliw/rvod/blob/main/docs/API.md", target: "_blank", rel: "noopener noreferrer", "API 参考 ↗" }
                    a { href: "https://github.com/qiuliw/rvod/blob/main/docs/ROADMAP.md", target: "_blank", rel: "noopener noreferrer", "演进路线图 ↗" }
                }
                div {
                    h3 { "联系" }
                    a { href: "https://github.com/qiuliw/rvod", target: "_blank", rel: "noopener noreferrer", "GitHub ↗" }
                    a { href: "https://github.com/qiuliw/rvod/issues", target: "_blank", rel: "noopener noreferrer", "Issues ↗" }
                    a { href: "https://github.com/qiuliw/rvod/discussions", target: "_blank", rel: "noopener noreferrer", "Discussions ↗" }
                    a { href: "mailto:qiuliweia@gmail.com", "qiuliweia@gmail.com" }
                }
            }
            div { class: "footer-bottom wrap mono",
                span { "© 2026 Rvod（任播） · GPL-3.0" }
                span { class: "footer-status", i { class: "status-dot" } "100% Safe Rust · #![forbid(unsafe_code)]" }
                a { href: "https://github.com/qiuliw/rvod/blob/main/LICENSE", target: "_blank", rel: "noopener noreferrer", "GPL-3.0 License ↗" }
            }
        }
    }
}
#[component]
fn SearchDialog(onclose: EventHandler<()>) -> Element {
    let mut query = use_signal(String::new);
    let needle = query().to_lowercase();
    let results: Vec<_> = content::pages()
        .iter()
        .filter(|p| {
            p.path != "/"
                && (p.title.to_lowercase().contains(&needle)
                    || p.description.to_lowercase().contains(&needle))
        })
        .take(12)
        .collect();
    rsx! {
        dialog { class: "search-dialog", "aria-label": "Search iroh", onmounted: |_| {document::eval("const d=document.querySelector('.search-dialog');d.showModal();d.querySelector('input').focus()");}, oncancel: move |_| onclose.call(()),
            div { class: "search-head", Icon { name: "search" } input { placeholder: "Search articles, docs, and more…", "aria-label": "Search content", value: query, oninput: move |e| query.set(e.value()) } button { class: "icon-button", onclick: move |_| onclose.call(()), "aria-label": "Close search", "×" } }
            div { class: "search-results",
                if results.is_empty() { p { "No results. Try another search." } }
                for page in results {
                    a { href: page.path.clone(), span { class: "mono", "{page.path}" } strong { "{page.title}" } }
                }
            }
        }
    }
}
