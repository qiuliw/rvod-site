//! Rvod homepage sections.
use dioxus::prelude::*;
use crate::Icon;

#[component]
pub(super) fn Testimonials() -> Element {
    rsx! {
        figure {
            blockquote {
                p {
                    "10 节点 Linux 网络命名空间 NAT 测试：6/6 锥形 NAT 完成 DCUtR 打洞，移除引导节点后新节点通过公网成员接入，GossipSub 投递率 100%。"
                }
            }
            figcaption {
                div {
                    div { "NAT 穿透测试" }
                    div { "iptables MASQUERADE · tc netem" }
                }
            }
        }
        figure {
            blockquote {
                p {
                    "8 节点多跳直播测试：限制观众直连主播并注入 1% 丢包，中途终止中继节点 1，5 名观众自动切换上游，20/20 分片完整解码。"
                }
            }
            figcaption {
                div {
                    div { "多跳直播故障切换" }
                    div { "Ed25519 · HLS .m3u8" }
                }
            }
        }
        figure {
            blockquote {
                p {
                    "公网 Bridge 转发测试：NAT 后节点通过 9001/udp 发现上游 Bridge，首次代拉外部 MP4 校验 SHA-256 一致，二次请求全部命中本地缓存。"
                }
            }
            figcaption {
                div {
                    div { "公网委托拉取测试" }
                    div { "Singleflight · BLAKE3" }
                }
            }
        }
    }
}

#[component]
pub(super) fn ConnectionFeatures() -> Element {
    rsx! {
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "resilient-nat-mesh", "NAT 穿透与直连扩网" }
                p {
                    "使用 rust-libp2p 的 AutoNAT、DCUtR 与限流 Relay v2（单隧道限制 128 KiB，仅用于打洞信令），引导节点离线后可自动切换至其他公网成员。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "delegated-origin-bridge", "群组委托桥接（Bridge）" }
                p {
                    "用朋友的 VPN 或外网出口一起看片：群内任一具备外部源站可达性的节点开启 --enable-bridge 后，结合 biscuit-auth 离线鉴权与 Singleflight 合并回源，拉取一次即可在群内 P2P 复用。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "zero-trust-verification", "逐片校验与标准播放接口" }
                p {
                    "点播 256 KiB 分片写入前校验 BLAKE3 哈希，直播分片校验主播 Ed25519 签名；本地 :8031 提供标准 HTTP 206 与 HLS 接口，兼容 mpv、VLC 与浏览器。"
                }
            }
        }
    }
}

#[component]
pub(super) fn SavingsContent() -> Element {
    rsx! {
        div { class: "content-grid",
            div {
                p { "ORIGIN OFFLOAD" }
                h2 { id: "offload-origin-bandwidth",
                    "降低源站带宽消耗。"
                }
                p {
                    "本地稀疏缓存、QUIC 邻居传输与 Singleflight 合并回源协同调度，减少对中心源站的重复拉取。"
                }
                a {
                    href: "https://github.com/qiuliw/rvod/blob/main/docs/API.md",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "查看接口文档 "
                    Icon { name: "arrow" }
                }
            }
            div {
                div {
                    div {
                        p { "测试样本" }
                        p { "720p H.264/AAC 尾部 moov MP4 · 4.15 MiB" }
                    }
                }
                div {
                    div {
                        div {
                            p { "直接回源" }
                            p { "全部流量由源站承担" }
                        }
                        div {
                            p { "4,149 KiB" }
                            p { "100% 源站" }
                        }
                    }
                    div {
                        div {
                            p { "Rvod 多源协同" }
                            p { "16/16 分片 BLAKE3 校验通过" }
                        }
                        div {
                            p { "468 KiB" }
                            p { "44ms TTFB" }
                        }
                    }
                }
                div {
                    p { "源站卸载比例" }
                    p { "88.4%" }
                }
                p {
                    "数据来自 6 进程冷启动 MP4 播放实测；群组 Bridge 场景下同一未缓存分片的并发请求经 Singleflight 合并为单次回源。"
                }
            }
        }
    }
}

#[component]
pub(super) fn OpenSourceCopy() -> Element {
    rsx! {
        "Rvod 采用 "
        a { href: "https://github.com/qiuliw/rvod", target: "_blank", rel: "noopener noreferrer", "GPL-3.0 协议" }
        " 开源，使用 Rust 编写，内嵌 SQLite 3（WAL 模式）。支持去中心化运行，也可按需搭配独立调度服务。"
    }
}

#[component]
pub(super) fn UseCaseCards() -> Element {
    rsx! {
        a { href: "#start-building",
            UseCaseMark { kind: "video" }
            div {
                div {
                    p { "多源点播调度" }
                    Icon { name: "arrow" }
                }
                p {
                    "根据播放位置 play_pos 调度本地稀疏缓存、QUIC/HTTP/WebSocket 邻居、BitTorrent 与 WebSeed，优先拉取 MP4 尾 moov 索引。"
                }
            }
        }
        a { href: "#how-it-works",
            UseCaseMark { kind: "access" }
            div {
                div {
                    p { "用朋友 VPN 看片（Bridge）" }
                    Icon { name: "arrow" }
                }
                p {
                    "群内有外网或 VPN 出口的朋友开启 --enable-bridge 后，替持有效 Biscuit 票据的成员按需回源拉片，落盘后经 PeerSliceAnnounce 在群内 P2P 扩散，不重复消耗出口流量。"
                }
            }
        }
        a { href: "#how-it-works",
            UseCaseMark { kind: "sync" }
            div {
                div {
                    p { "多跳 P2P 直播" }
                    Icon { name: "arrow" }
                }
                p {
                    "主播通过 Ed25519 签名广播分片公告，观众校验后接力转发，维护多上游故障切换队列并输出标准 HLS 与连续流。"
                }
            }
        }
        a { href: "https://github.com/qiuliw/rvod/blob/main/docs/API.md", target: "_blank", rel: "noopener noreferrer",
            UseCaseMark { kind: "payments" }
            div {
                div {
                    p { "离线权限与私密频道" }
                    Icon { name: "arrow" }
                }
                p {
                    "集成 biscuit-auth 支持离线签发、衰减委派与 GossipSub 吊销，私密群组支持 Epoch 密钥轮换与成员移除后前向保密。"
                }
            }
        }
        a { href: "https://github.com/qiuliw/rvod/blob/main/docs/API.md", target: "_blank", rel: "noopener noreferrer",
            UseCaseMark { kind: "ai" }
            div {
                div {
                    p { "群组片单与发现" }
                    Icon { name: "arrow" }
                }
                p {
                    "基于群组 GossipSub 传播 Ed25519 签名防回滚片单快照与成员推荐，支持本地标签重排，无需中心目录服务器。"
                }
            }
        }
        a { href: "https://github.com/qiuliw/rvod/blob/main/docs/INSTALL.md", target: "_blank", rel: "noopener noreferrer",
            UseCaseMark { kind: "devices" }
            div {
                div {
                    p { "轻量容器化部署" }
                    Icon { name: "arrow" }
                }
                p {
                    "单二进制常驻内存仅数十 MB，1 GB 内存 VPS 即可稳定运行；提供 linux/amd64 与 linux/arm64 多架构镜像。"
                }
            }
        }
    }
}

#[component]
fn UseCaseMark(kind: &'static str) -> Element {
    let path = match kind {
        "access" => "M9 15l6-6M10 7l2-2a5 5 0 0 1 7 7l-2 2M14 17l-2 2a5 5 0 0 1-7-7l2-2",
        "ai" => "M12 3v4m0 10v4M3 12h4m10 0h4M5 5l3 3m8 8 3 3M19 5l-3 3M8 16l-3 3M12 7l5 5-5 5-5-5Z",
        "video" => "M8 5l11 7-11 7Z",
        "sync" => "M4 10a8 8 0 0 1 14-4l2 2M20 3v5h-5M20 14a8 8 0 0 1-14 4l-2-2M4 21v-5h5",
        "payments" => "M3 7a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2ZM3 10h18M7 15h3",
        _ => "M8 8h8v8H8ZM8 3v3m8-3v3M8 18v3m8-3v3M3 8h3m12 0h3M3 16h3m12 0h3",
    };
    rsx! {
        span { class: "use-case-mark", "aria-hidden": "true",
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.5",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                path { d: path }
            }
        }
    }
}

#[component]
pub(super) fn ProductionFeatures() -> Element {
    rsx! {
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "cancellation-safe", "取消安全与带宽协调" }
                p {
                    "Singleflight 与调度槽位由独立任务管理，客户端频繁拖拽不会造成资源泄漏；活跃播放任务享有优先下载带宽。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "storm-and-ssrf-guard", "限流与边界防护" }
                p {
                    "GossipSub 启用节点评分与按节点速率限制；Bridge 默认拦截回环及私网地址，支持源站白名单与 Biscuit 离线吊销。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "ci-tests", "静态检查与完整测试" }
                p {
                    "全仓通过 clippy -D warnings 静态检查，包含 24 项覆盖 NAT、直播、Bridge、SQLite 与 QUIC 的集成测试。"
                }
            }
        }
    }
}

#[component]
fn FeatureCheck() -> Element {
    rsx! {
        svg {
            width: "24",
            height: "24",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect {
                width: "18",
                height: "18",
                x: "3",
                y: "3",
                rx: "2",
            }
            path { d: "m9 12 2 2 4-4" }
        }
    }
}
