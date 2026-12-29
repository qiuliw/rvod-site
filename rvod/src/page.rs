use crate::network::Network;
use dioxus::prelude::*;

const TITLE: &str = "任播 Rvod · 点对点视频点播与直播";
const DESCRIPTION: &str =
    "任播把视频切成小块，从其他设备获取你正在看的那一段。支持边下边播、跳转播放和 HLS 直播。";

#[component]
pub fn Home() -> Element {
    rsx! {
        head {
            meta { charset: "utf-8" }
            meta { name: "viewport", content: "width=device-width, initial-scale=1" }
            title { "{TITLE}" }
            meta { name: "description", content: DESCRIPTION }
            meta { property: "og:title", content: TITLE }
            meta { property: "og:description", content: DESCRIPTION }
            meta { property: "og:type", content: "website" }
            meta { property: "og:url", content: "https://zaofan.org/" }
            link { rel: "canonical", href: "https://zaofan.org/" }
            link { rel: "icon", href: "@assets/rvod.svg", r#type: "image/svg+xml" }
            link { rel: "preload", href: "@assets/space-grotesk.ttf", r#as: "font", r#type: "font/ttf", crossorigin: "anonymous" }
            script { dangerous_inner_html: "try {{ if (localStorage.getItem('rvod-theme') === 'dark') document.documentElement.dataset.theme = 'dark' }} catch {{}}" }
            for file in ["network.css", "site.css", "demo.css"] {
                link { rel: "stylesheet", href: "@assets/{file}" }
            }
            script { defer: true, src: "@assets/site.js" }
            script { defer: true, src: "@assets/demo.js" }
        }
        body { id: "top", class: "home-page",
            a { class: "skip", href: "#main", "跳到正文" }
            Header {}
            main { id: "main",
                Hero {}
                div { class: "stack", "aria-label": "使用的技术和兼容的播放器",
                    div { class: "wrap",
                        for name in ["Rust", "libp2p", "QUIC", "BLAKE3", "WebSeed", "HLS", "mpv", "VLC"] {
                            span { "{name}" }
                        }
                    }
                }
                Demo {}
                Features {}
                Api {}
                Faq {}
            }
            footer { class: "wrap",
                Wordmark {}
                p {
                    "布局与网络图改编自 n0, Inc. 的 "
                    a { href: "https://github.com/n0-computer/iroh.computer", "iroh.computer" }
                    " · "
                    a { href: "https://creativecommons.org/licenses/by/4.0/", "CC BY 4.0" }
                }
                a { href: "#top", "回到顶部 ↑" }
            }
        }
    }
}

#[component]
fn Wordmark() -> Element {
    rsx! {
        a { href: "#top", class: "wordmark", "aria-label": "任播 Rvod 首页",
            img { src: "@assets/rvod.svg", width: "34", height: "41", alt: "" }
            "Rvod"
        }
    }
}

#[component]
fn Arrow() -> Element {
    rsx! {
        svg { width: "20", height: "20", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", "aria-hidden": "true",
            path { d: "M4 12h15M12 5l7 7-7 7" }
        }
    }
}

#[component]
fn Header() -> Element {
    rsx! {
        header {
            div { class: "wrap bar",
                Wordmark {}
                nav { id: "nav", "aria-label": "网站导航",
                    a { href: "#features", "产品功能" }
                    a { href: "#demo", "工作原理" }
                    a { href: "#api", "开发者" }
                    a { href: "#faq", "常见问题" }
                }
                div { class: "tools",
                    button { id: "search", "aria-label": "搜索本站", "aria-haspopup": "dialog", title: "搜索本站 ⌘ K",
                        svg { view_box: "0 0 24 24", "aria-hidden": "true",
                            circle { cx: "10.5", cy: "10.5", r: "6.9" }
                            path { d: "m16 16 5 5" }
                        }
                    }
                    button { id: "theme", "aria-label": "深色模式", "aria-pressed": "false", title: "切换配色",
                        svg { view_box: "0 0 24 24", "aria-hidden": "true",
                            path { class: "moon", d: "M21 13a9 9 0 0 1-10-10 9 9 0 1 0 10 10Z" }
                            g { class: "sun",
                                circle { cx: "12", cy: "12", r: "4" }
                                path { d: "M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5" }
                            }
                        }
                    }
                    a { class: "button primary compact", href: "#demo", "试一试" Arrow {} }
                    button { id: "menu", "aria-label": "切换菜单", "aria-controls": "nav", "aria-expanded": "false",
                        svg { view_box: "0 0 24 24", "aria-hidden": "true",
                            path { class: "bars", d: "M3 6h18M3 12h18M3 18h18" }
                            path { class: "cross", d: "M5 5l14 14M19 5 5 19" }
                        }
                    }
                }
            }
        }
        dialog { "aria-label": "搜索本站",
            form { method: "dialog",
                input { r#type: "search", placeholder: "搜索功能、接口和常见问题", "aria-label": "搜索关键词", autocomplete: "off" }
                button { "aria-label": "关闭搜索", "Esc" }
            }
            div { id: "results" }
        }
    }
}

#[component]
fn Hero() -> Element {
    rsx! {
        section { class: "hero wrap",
            div { class: "hero-copy",
                a { class: "release-note", href: "#features",
                    span { class: "release-tag", "Rvod" }
                    "任播的点播与直播"
                    span { "↗" }
                }
                p { class: "eyebrow hero-eyebrow", span { class: "tiny-cross", "+" } "任播 · 点对点视频传输" }
                h1 {
                    "视频还没下完，" br {}
                    span { class: "break-word", "拖到哪" }
                    span { class: "accent", "," } br { class: "desktop-break" }
                    "就从那里" br { class: "mobile-break" }
                    span { class: "instead", "接着播" span { class: "heading-dot", "." } }
                }
                p { class: "hero-description", "任播把视频切成小块，从其他设备优先取回你想看的那一段，让你边下边播。" }
                div { class: "hero-actions",
                    a { class: "button primary", href: "#demo", "体验点播" Arrow {} }
                    a { class: "text-link", href: "#api", "查看 API 接入示例" span { "↗" } }
                }
                p { class: "hero-footnote", span { class: "status-dot" } "本机缓存 · 分片校验 · 多源传输" }
            }
            Network {}
        }
    }
}

#[component]
fn Demo() -> Element {
    rsx! {
        section { id: "demo", class: "section wrap split",
            div {
                div { class: "eyebrow", "工作原理" }
                h2 { "拖动进度条，" br {} "看看视频从哪来。" }
                p { "跳到" button { class: "jump", "data-seek": "40", "第 40 秒" } "看看节点怎样传来分片。再跳到" button { class: "jump", "data-seek": "70", "第 70 秒" } "看看节点缺少分片时，HTTP 源站怎样补上。" }
                p { "绿色是已经缓存的分片。拖回去，任播就能直接从本机读取。" }
            }
            div { id: "piece-demo",
                noscript { "开启 JavaScript 后即可在浏览器中试用分片点播模拟器。" }
            }
        }
    }
}

const FEATURES: [(&str, &str, &str); 3] = [
    (
        "点播",
        "从上次停下的地方开始",
        "把视频拖到想看的时间，任播会优先请求附近的分片。每片通过 BLAKE3 校验后，才会写入本机缓存。",
    ),
    (
        "直播",
        "用熟悉的播放器看直播",
        "任播把直播频道提供给支持 HLS 的播放器。复制频道地址到 VLC 或 mpv，就能接着看。",
    ),
    (
        "分享",
        "和朋友分享自己的视频",
        "把自己的作品加入任播，把资源链接发给朋友。只想给固定成员看时，可以用私有群组管理观看权限。",
    ),
];

#[component]
fn Features() -> Element {
    rsx! {
        section { id: "features", class: "section band",
            div { class: "wrap",
                div { class: "eyebrow", "产品功能" }
                h2 { "从一段视频到一场直播。" }
                div { class: "features",
                    for (i, (tag, title, text)) in FEATURES.iter().enumerate() {
                        article {
                            span { "0{i+1} / {tag}" }
                            h3 { "{title}" }
                            p { "{text}" }
                        }
                    }
                }
            }
        }
    }
}

const EXAMPLES: [(&str, &str, &str, &str); 3] = [
    (
        "status",
        "任务",
        "查看本机任务列表。没有任务时，接口会返回空数组。",
        "curl http://127.0.0.1:8031/status",
    ),
    (
        "vod",
        "点播",
        "替换资源哈希后，请求视频开头的 1024 字节。成功时可在响应头看到 206 和 Content-Range。",
        "HASH='替换为资源哈希'\ncurl -sS -D - -o /dev/null --range 0-1023 \\\n  \"http://127.0.0.1:8031/stream/$HASH\"",
    ),
    (
        "live",
        "直播",
        "替换频道标识后，用本机安装的 mpv 打开 HLS 播放列表。",
        "CHANNEL='替换为频道标识'\nmpv \"http://127.0.0.1:8031/live/$CHANNEL/index.m3u8\"",
    ),
];

#[component]
fn Api() -> Element {
    rsx! {
        section { id: "api", class: "section wrap split",
            div {
                div { class: "eyebrow", "开发者 · HTTP API" }
                h2 { "用本地接口" br {} "接入你的播放器。" }
                p { "启动任播节点后，在同一台电脑的终端运行示例。点播支持 HTTP Range 请求，直播使用 HLS 播放列表。" }
            }
            div { class: "terminal",
                div { class: "examples",
                    for (i, (id, label, _, _)) in EXAMPLES.iter().enumerate() {
                        button { "data-example": "{id}", "aria-pressed": if i == 0 { "true" } else { "false" }, "{label}" }
                    }
                    button { id: "copy", "aria-live": "polite", "复制命令" }
                }
                for (i, (id, _, hint, code)) in EXAMPLES.iter().enumerate() {
                    div { class: "sample", hidden: i != 0,
                        pre { id: "{id}", code { "{code}" } }
                        p { "{hint}" }
                    }
                }
            }
        }
    }
}

const FAQ: [(&str, &str); 4] = [
    (
        "需要先把整个视频下载到本机吗？",
        "不用。播放器请求一段数据时，任播会先检查本机缓存，再向其他节点请求缺少的分片。能否立即开始播放，取决于视频格式、可用来源和网络速度。",
    ),
    (
        "分享视频的人关掉电脑后，还能继续看吗？",
        "如果本机或其他在线节点有你要看的分片，就能继续播放。资源配置了 WebSeed 时，也可以从 HTTP 源站补齐。所有来源都不可用时，需要等待节点重新上线。",
    ),
    (
        "哪些播放器能接入任播？",
        "支持 HTTP Range 的播放器可以读取点播地址，支持 HLS 的播放器可以打开直播地址。可以用 mpv 或 VLC 试播，具体格式取决于播放器的解码能力。",
    ),
    (
        "网页演示会连接我的设备或上传文件吗？",
        "不会。演示在浏览器里模拟了一段 96 秒的视频，不会读取本机文件、调用本地任播节点或传输真实视频。",
    ),
];

#[component]
fn Faq() -> Element {
    rsx! {
        section { id: "faq", class: "section wrap split",
            div {
                div { class: "eyebrow", "FAQ" }
                h2 { "常见问题" }
            }
            div { class: "answers",
                for (question, answer) in FAQ {
                    details {
                        summary { "{question}" }
                        p { "{answer}" }
                    }
                }
            }
        }
    }
}
