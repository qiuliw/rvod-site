use crate::content;
use serde::Serialize;

const SITE: &str = "https://rvod.dev";
const DESCRIPTION: &str = "Rvod（任播）是 100% Safe Rust 编写的去中心化多源流媒体加速与多跳 P2P 直播引擎。支持全 NAT 韧性直连组网、通用委托拉取 Bridge、BLAKE3 逐片校验与本地标准 HTTP 206 / HLS 播放。";

#[derive(Clone, PartialEq, Serialize)]
pub struct Metadata {
    pub title: String,
    pub canonical: Option<String>,
    pub tags: Vec<(String, String, String)>,
}

pub fn for_path(path: &str) -> Metadata {
    let path = path
        .split(['?', '#'])
        .next()
        .unwrap_or("/")
        .trim_end_matches('/');
    let path = match path {
        "" => "/",
        "/solutions/rave" => "/solutions/video",
        "/solutions/delta-chat" => "/solutions/data-sync",
        path => path,
    };
    let page = content::pages().iter().find(|p| p.path == path);
    let protocol = content::protocols()
        .iter()
        .find(|p| path == format!("/proto/{}", p.slug));
    let (title, description) = match path {
        "/" => ("Rvod（任播）— 去中心化流媒体加速与 P2P 直播引擎".into(), DESCRIPTION),
        "/auth" => (
            "Rvod Biscuit Auth — 离线能力委派与吊销".into(),
            "基于 biscuit-auth 的去中心化离线权限校验、衰减转授权与 GossipSub 吊销。",
        ),
        "/blog" => (
            "工程笔记 — Rvod（任播）".into(),
            "Rvod 架构演进、NAT 混沌测试与多跳直播实测记录。",
        ),
        "/proto" => (
            "核心模块 — Rvod（任播）".into(),
            "探索 Rvod 的 4-Crate 无头 Rust 架构与去中心化传输协议。",
        ),
        _ if page.is_some() => {
            let p = page.unwrap();
            (
                format!("{} — Rvod", p.title),
                if p.description.is_empty() {
                    DESCRIPTION
                } else {
                    &p.description
                },
            )
        }
        _ if protocol.is_some() => {
            let p = protocol.unwrap();
            (format!("{} — Rvod", p.title), p.tagline.as_str())
        }
        _ => (
            "页面未找到 — Rvod".into(),
            "该页面可能已移动，返回首页重新连接网络。",
        ),
    };
    let found = matches!(path, "/" | "/blog" | "/proto" | "/auth") || page.is_some() || protocol.is_some();
    let canonical = found.then(|| format!("{SITE}{path}"));
    let image = page
        .map(|p| p.social_image.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("/img/kv/iroh-kv-og-1.png");
    let image = if image.starts_with('/') {
        format!("{SITE}{image}")
    } else {
        image.to_string()
    };
    let mut tags = Vec::new();
    let mut tag = |attribute: &str, name: &str, value: &str| {
        tags.push((attribute.into(), name.into(), value.into()))
    };
    tag("name", "description", description);
    tag("property", "og:title", &title);
    tag("property", "og:description", description);
    tag("property", "og:site_name", "Rvod（任播）");
    tag(
        "property",
        "og:type",
        if page.is_some_and(|p| !p.date.is_empty()) {
            "article"
        } else {
            "website"
        },
    );
    tag("property", "og:image", &image);
    tag("name", "twitter:card", "summary_large_image");
    tag("name", "twitter:title", &title);
    tag("name", "twitter:description", description);
    tag("name", "twitter:image", &image);
    if let Some(url) = &canonical {
        tag("property", "og:url", url);
    }
    if path == "/auth" {
        tag("name", "robots", "noindex, nofollow");
    } else if !found {
        tag("name", "robots", "noindex");
    }
    if let Some(p) = page.filter(|p| !p.date.is_empty()) {
        tag(
            "property",
            "article:published_time",
            &format!("{}T00:00:00Z", p.date),
        );
        if !p.author.is_empty() {
            tag("name", "author", &p.author);
        }
    }
    Metadata {
        title,
        canonical,
        tags,
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(not(target_arch = "wasm32"))]
impl Metadata {
    pub fn html(&self) -> String {
        let mut html = format!("<title>{}</title>\n", escape(&self.title));
        if let Some(url) = &self.canonical {
            html.push_str(&format!(
                "<link data-iroh-meta rel=\"canonical\" href=\"{}\">\n",
                escape(url)
            ));
        }
        for (attribute, name, value) in &self.tags {
            html.push_str(&format!(
                "<meta data-iroh-meta {attribute}=\"{}\" content=\"{}\">\n",
                escape(name),
                escape(value)
            ));
        }
        html
    }
}
