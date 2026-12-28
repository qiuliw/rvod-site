//! Rvod quick-start & deployment snippets.
use super::Snippet;

pub(super) fn load() -> Vec<Snippet> {
    vec![
        Snippet {
            title: "Docker".into(),
            label: "docker-compose.prod.yml".into(),
            language: "bash".into(),
            code: r###"# 1. 启动 Tracker (:8081) + 本地网关 (:8031) + libp2p (:9001/udp)
docker compose -f docker-compose.prod.yml up -d

# 2. 验证服务与 P2P 控制面状态
curl http://127.0.0.1:8031/health
curl http://127.0.0.1:8031/p2p/status | jq

# 3. 用任意播放器直接打开点播或直播流
mpv http://127.0.0.1:8031/stream/<content_hash>
vlc http://127.0.0.1:8031/live/<channel>/index.m3u8"###
                .into(),
        },
        Snippet {
            title: "NAT Mesh".into(),
            label: "nat-mesh.sh".into(),
            language: "bash".into(),
            code: r###"# 节点 A：公网引导节点（VPS / 云服务器）
rvod-terminal \
  --bind 0.0.0.0:8031 \
  --public-endpoint http://<PUBLIC_IP>:8031 \
  --p2p-listen /ip4/0.0.0.0/udp/9001/quic-v1 \
  --p2p-external-addr /ip4/<PUBLIC_IP>/udp/9001/quic-v1

# 节点 B：家用 NAT 后普通节点（自动完成 DCUtR 打洞直连）
rvod-terminal \
  --bind 127.0.0.1:8031 \
  --p2p-bootstrap /ip4/<PUBLIC_IP>/udp/9001/quic-v1/p2p/<PEER_ID>"###
                .into(),
        },
        Snippet {
            title: "Origin Bridge".into(),
            label: "bridge.sh".into(),
            language: "bash".into(),
            code: r###"# 开启群组委托拉取（Biscuit 离线验票 + Singleflight 单次回源 + P2P 扩散）
rvod-terminal \
  --bind 0.0.0.0:8031 \
  --public-endpoint http://<PUBLIC_IP>:8031 \
  --p2p-listen /ip4/0.0.0.0/udp/9001/quic-v1 \
  --p2p-external-addr /ip4/<PUBLIC_IP>/udp/9001/quic-v1 \
  --enable-bridge \
  --bridge-group film-club \
  --bridge-owner-pubkey <OWNER_BISCUIT_PUBKEY_HEX>

# 查看本地通过 GossipSub 自动发现的群组 Bridge 节点
curl -s "http://127.0.0.1:8031/bridge/peers?group=film-club" | jq"###
                .into(),
        },
        Snippet {
            title: "P2P Live".into(),
            label: "live.sh".into(),
            language: "bash".into(),
            code: r###"# 主播端：推送 TS 分片（自动 Ed25519 签名并经 GossipSub 广播）
curl -X POST --data-binary @seg001.ts \
  http://127.0.0.1:8031/live/push/demo_room

# 观众端：订阅频道（自动多跳拉片与多上游故障切换）
curl -X POST http://127.0.0.1:8031/live/subscribe/demo_room

# 使用 VLC / mpv / Safari 播放标准 HLS 或低延迟连续流
vlc http://127.0.0.1:8031/live/demo_room/index.m3u8
mpv http://127.0.0.1:8031/live/follow/demo_room"###
                .into(),
        },
    ]
}
