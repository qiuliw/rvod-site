use dioxus::prelude::*;

const LOCAL_LEFT: &str = "M120 125 C120 175 160 195 220 195";
const LOCAL_RIGHT: &str = "M425 240 C480 240 520 260 520 310";
const DIRECT: &str = "M220 195 C290 85 380 110 425 240";
const LAPTOP_DIRECT: &str = "M120 125 C220 25 365 30 425 240";
const RELAY: &str = "M220 195 C200 260 215 335 275 335 C350 335 405 320 425 240";
const CELLULAR_RELAY: &str = "M150 280 C175 310 215 335 275 335 C350 335 405 320 425 240";

#[component]
pub fn Network() -> Element {
    rsx! {
        figure {
            class: "peer-explorer",
            "data-path": "direct",
            "data-network": "wifi",
            "data-playing": "false",
            "aria-label": "网络变化时的分片传输路径示意图",

            div { class: "peer-scene", role: "img", "aria-label": "设备之间优先直连，无法直连时可通过中继传输视频分片。",
                div { class: "peer-neighborhood peer-neighborhood-home",
                    span { "家庭局域网" }
                }
                div { class: "peer-neighborhood peer-neighborhood-cellular",
                    span { "移动网络" }
                }
                div { class: "peer-neighborhood peer-neighborhood-away",
                }
                div { class: "peer-distance-note", span { "同一段视频，" } span { "在设备之间传递。" } }

                svg { class: "peer-routes", view_box: "0 0 600 400", fill: "none", "aria-hidden": "true",
                    path { class: "peer-route peer-route-local peer-route-ble peer-wifi-only", d: LOCAL_LEFT }
                    path { class: "peer-route peer-route-local", d: LOCAL_RIGHT }
                    path { class: "peer-route peer-route-laptop", d: LAPTOP_DIRECT }
                    path { class: "peer-route peer-route-direct", d: DIRECT }
                    path { class: "peer-route peer-route-relay", d: RELAY, "data-wifi": RELAY, "data-cellular": CELLULAR_RELAY }
                    Packet { route: LOCAL_LEFT, class: "peer-packet peer-packet-local peer-packet-ble peer-wifi-only", delay: "0s" }
                    Packet { route: LOCAL_RIGHT, class: "peer-packet peer-packet-local", delay: "-1.2s" }
                    Packet { route: LAPTOP_DIRECT, class: "peer-packet peer-packet-laptop", delay: "-1.5s" }
                    Packet { route: DIRECT, class: "peer-packet peer-packet-direct", delay: "-.8s" }
                    Packet { route: DIRECT, class: "peer-packet peer-packet-direct", delay: "-2.8s" }
                    Packet { route: RELAY, class: "peer-packet peer-packet-relay", delay: "-.8s" }
                    Packet { route: RELAY, class: "peer-packet peer-packet-relay", delay: "-2.8s" }
                }

                div { class: "peer-local-label peer-local-label-ble peer-wifi-only", "Wi-Fi" }
                div { class: "peer-local-label peer-local-label-lan", "LAN" }
                div { class: "peer-laptop-path-label", "Direct" }
                Peer { class: "peer-device peer-laptop", letter: "A", name: "笔记本" }
                Peer { class: "peer-device peer-phone", letter: "B", name: "手机端" }
                Peer { class: "peer-device peer-remote-tablet", letter: "C", name: "媒体库" }
                Peer { class: "peer-device peer-tablet", letter: "D", name: "电视端" }
                div { class: "peer-relay", span { "R" } small { "Relay" } }
            }

            div { class: "peer-explorer-controls",
                div { class: "peer-path-label", "手机直连 · 接收分片" }
                button { r#type: "button", "aria-label": "播放网络动画",
                    svg { view_box: "0 0 12 12", fill: "currentColor", "aria-hidden": "true",
                        path { d: "M3 1l8 5-8 5z" }
                    }
                    span { "播放" }
                }
            }
        }
    }
}

#[component]
fn Peer(class: &'static str, letter: &'static str, name: &'static str) -> Element {
    rsx! { div { class, span { "{letter}" } strong { "{name}" } } }
}

#[component]
fn Packet(route: &'static str, class: &'static str, delay: &'static str) -> Element {
    rsx! { circle { class, r: "3", style: "offset-path: path('{route}'); animation-delay: {delay};" } }
}
