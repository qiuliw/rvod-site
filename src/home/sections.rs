//! Rvod homepage copy and verified benchmark sections.
use dioxus::prelude::*;
use crate::Icon;

#[component]
pub(super) fn Testimonials() -> Element {
    rsx! {
        figure {
            blockquote {
                p {
                    "“10 节点真实 Linux 内核 NAT 混沌实测：6/6 锥形 NAT 全部完成 DCUtR 打洞（0 失败），强杀唯一 Seed 后新节点经普通公网成员自动入网，GossipSub 投递率 100%。”"
                }
            }
            figcaption {
                div {
                    div { "10-Node Linux NAT Chaos" }
                    div { "unshare -Urmn · iptables MASQUERADE · tc netem" }
                }
            }
        }
        figure {
            blockquote {
                p {
                    "“8 节点强制多跳直播实测：iptables 封死观众直连主播并叠加 1% 丢包，途中 kill -9 中继 1，全部 5 名观众 20/20 零丢片自动切换，ffmpeg 连续解码 298 帧无中断。”"
                }
            }
            figcaption {
                div {
                    div { "8-Node Multi-Hop Live Chaos" }
                    div { "Ed25519 Signed · Per-Seq Failover · HLS .m3u8" }
                }
            }
        }
        figure {
            blockquote {
                p {
                    "“东京 AWS 轻量云公网实测：NAT 后客户端经 9001/udp 自动发现 Bridge，冷启动代拉外部 MP4 落盘校验 SHA-256 逐字节一致，二次拉取 100% 命中缓存（0 新增回源）。”"
                }
            }
            figcaption {
                div {
                    div { "AWS Tokyo WAN Bridge Test" }
                    div { "Singleflight · BLAKE3 · 88.4% Cold-Play Offload" }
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
                h3 { id: "resilient-nat-mesh", "NAT 后韧性直连扩网" }
                p {
                    "基于 rust-libp2p 0.56 的 AutoNAT + DCUtR + 限流 Relay v2（单隧道 128 KiB 仅用于打洞信令），Seed 宕机后自动向普通公网成员故障转移，不依赖昂贵的公网中继服务器。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "delegated-origin-bridge", "通用委托拉取（Origin Bridge）" }
                p {
                    "不再区分“边缘节点”，任意拥有外部源站可达性的普通 rvod-terminal 均可开启 --enable-bridge：通过 biscuit-auth 离线验票防白嫖，Singleflight 单次回源校验后立刻扩散给全群。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "zero-trust-verification", "零信任强校验与万能插座" }
                p {
                    "点播 256 KiB 分片落盘前强制 BLAKE3 校验，直播分片强制 Ed25519 主播验签；本地 :8031 提供标准 HTTP 206 与 HLS 接口，mpv、VLC 与浏览器直接播放和拖拽。"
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
                p { "ORIGIN OFFLOAD & SINGLEFLIGHT" }
                h2 { id: "offload-origin-bandwidth",
                    "一次回源，全群复用。"
                }
                p {
                    "本地稀疏缓存、QUIC 邻居池与 Singleflight 合并回源协同工作：热门片源或跨境回源只需拉取一次，其余群成员全部走群内 P2P 直连复用。"
                }
                a {
                    href: "https://github.com/qiuliw/rvod/blob/main/docs/API.md",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "查看五层调度与 Bridge API "
                    Icon { name: "arrow" }
                }
            }
            div {
                div {
                    div {
                        p { "实测冷启动点播样本" }
                        p { "720p H.264/AAC 尾部 moov MP4 · 4.15 MiB" }
                    }
                }
                div {
                    div {
                        div {
                            p { "传统直连源站" }
                            p { "100% 流量压向中心源站" }
                        }
                        div {
                            p { "4,149 KiB" }
                            p { "全量回源" }
                        }
                    }
                    div {
                        div {
                            p { "Rvod 多源协同 · 16/16 BLAKE3 校验" }
                            p { "起播加速 + 分片缓存 + P2P 邻居卸载" }
                        }
                        div {
                            p { "468 KiB" }
                            p { "44ms TTFB" }
                        }
                    }
                }
                div {
                    p { "源站带宽卸载率" }
                    p { "88.4%" }
                }
                p {
                    "以上为真实 6 进程端到端 MP4 冷启动实测数据；多跳直播与 Bridge 场景下，N 名群友并发拉取同一未缓存分片经 Singleflight 合并为 1 次回源。"
                }
            }
        }
    }
}

#[component]
pub(super) fn OpenSourceCopy() -> Element {
    rsx! {
        "Rvod（任播）全仓采用 "
        a { href: "https://github.com/qiuliw/rvod", target: "_blank", rel: "noopener noreferrer", "GPL-3.0 开源协议" }
        " 与 100% Safe Rust（#![forbid(unsafe_code)]）构建，内嵌 SQLite 3（WAL）零外部数据库依赖。支持纯 P2P 无中心自治组网，也可按需搭配可选的调度与固定区间缓存服务，不绑死任何云厂商。"
    }
}

#[component]
pub(super) fn UseCaseCards() -> Element {
    rsx! {
        a { href: "#start-building",
            UseCaseMark { kind: "video" }
            div {
                div {
                    p { "多源协同点播加速" }
                    Icon { name: "arrow" }
                }
                p {
                    "按播放进度 play_pos 动态调度本地稀疏缓存、QUIC/HTTP/WebSocket 邻居、BitTorrent 与 WebSeed，自动优先拉取 MP4 尾 moov 索引。"
                }
            }
        }
        a { href: "#how-it-works",
            UseCaseMark { kind: "access" }
            div {
                div {
                    p { "通用委托拉取 Bridge" }
                    Icon { name: "arrow" }
                }
                p {
                    "拥有外部源站可达性的群成员开启 --enable-bridge 后，替持 Biscuit 票据的受限群友按需 Singleflight 回源，并自动通过 P2P 扩散。"
                }
            }
        }
        a { href: "#how-it-works",
            UseCaseMark { kind: "sync" }
            div {
                div {
                    p { "多跳 P2P 直播与 HLS" }
                    Icon { name: "arrow" }
                }
                p {
                    "CoolStreaming 风格网格接力，主播 Ed25519 签名公告，观众边看边转发，多上游候选故障切换，原生输出标准 .m3u8 与连续流。"
                }
            }
        }
        a { href: "https://github.com/qiuliw/rvod/blob/main/docs/API.md", target: "_blank", rel: "noopener noreferrer",
            UseCaseMark { kind: "payments" }
            div {
                div {
                    p { "离线权限与私密群组" }
                    Icon { name: "arrow" }
                }
                p {
                    "内置 biscuit-auth 实现离线签发、衰减转授权与 GossipSub 实时吊销，支持加密私密频道 Epoch 密钥轮换与踢人后保密。"
                }
            }
        }
        a { href: "https://github.com/qiuliw/rvod/blob/main/docs/API.md", target: "_blank", rel: "noopener noreferrer",
            UseCaseMark { kind: "ai" }
            div {
                div {
                    p { "去中心化群组片单与发现" }
                    Icon { name: "arrow" }
                }
                p {
                    "基于群组 GossipSub 传播的 Ed25519 签名防回滚片单快照与社群推荐，结合本地标签实时重排，无需中心目录服务器即可发现内容。"
                }
            }
        }
        a { href: "https://github.com/qiuliw/rvod/blob/main/docs/INSTALL.md", target: "_blank", rel: "noopener noreferrer",
            UseCaseMark { kind: "devices" }
            div {
                div {
                    p { "小内存 VPS 与全平台" }
                    Icon { name: "arrow" }
                }
                p {
                    "单二进制常驻内存仅几十 MB，1 GB 双栈 VPS 即可稳定运行控制面与 Bridge；提供 amd64 / arm64 多架构 Docker 镜像。"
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
                h3 { id: "cancellation-safe", "取消安全与前台优先" }
                p {
                    "Singleflight 与调度并发槽由独立任务持有并释放，播放器高频拖拽绝不泄漏槽位；GlobalDownloadCoordinator 保障正在播放任务优先直通。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "storm-and-ssrf-guard", "防风暴与 SSRF 默认收敛" }
                p {
                    "GossipSub 启用 Peer Scoring 与按节点 StormController 限流；Bridge 默认拦截回环与私网地址，支持源站白名单与 Biscuit 离线吊销。"
                }
            }
        }
        li {
            span { FeatureCheck {} }
            div {
                h3 { id: "zero-unsafe-ci", "零 unsafe 与严格静态检查" }
                p {
                    "全仓强制 #![forbid(unsafe_code)]，clippy -D warnings 零警告，覆盖 NAT、直播、Bridge、SQLite WAL 与 QUIC 的 24 项端到端测试全通。"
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
