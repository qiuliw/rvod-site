//! Rvod 4-Crate workspace modules & core protocols.
use super::Protocol;

pub(super) fn load() -> Vec<Protocol> {
    vec![
        Protocol {
            title: "rvod-p2p".into(),
            tagline: "NAT-Safe 去中心化控制面：rust-libp2p QUIC / AutoNAT / DCUtR / GossipSub / biscuit-auth 与 Bridge 发现。".into(),
            slug: "rvod-p2p".into(),
            repository: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-p2p".into(),
            href: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-p2p".into(),
            documentation: "https://github.com/qiuliw/rvod/blob/main/docs/DEVELOPMENT.md".into(),
        },
        Protocol {
            title: "rvod-terminal".into(),
            tagline: "本地 :8031 HTTP 206 / HLS 流媒体网关、五层点播调度、多跳 P2P 直播与 --enable-bridge 委托拉取。".into(),
            slug: "rvod-terminal".into(),
            repository: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-terminal".into(),
            href: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-terminal".into(),
            documentation: "https://github.com/qiuliw/rvod/blob/main/docs/API.md".into(),
        },
        Protocol {
            title: "rvod-proto".into(),
            tagline: "256 KiB BLAKE3 Manifest、rvod:// 内容寻址 URI、五层遥测结构与双 STUN / UPnP 原语。".into(),
            slug: "rvod-proto".into(),
            repository: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-proto".into(),
            href: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-proto".into(),
            documentation: "https://github.com/qiuliw/rvod/blob/main/docs/CONFIGURATION.md".into(),
        },
        Protocol {
            title: "rvod-server".into(),
            tagline: "可选独立服务端：rvod-tracker 全局调度、rvod-edge 固定区间缓存（808 Need Cache）与自托管中继。".into(),
            slug: "rvod-server".into(),
            repository: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-server".into(),
            href: "https://github.com/qiuliw/rvod/tree/main/crates/rvod-server".into(),
            documentation: "https://github.com/qiuliw/rvod/blob/main/docs/INSTALL.md".into(),
        },
    ]
}
