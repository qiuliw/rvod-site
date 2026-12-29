mod network;
mod page;

use std::{fs, io, path::Path};

const ASSETS: &[(&str, &[u8])] = &[
    ("rvod.svg", include_bytes!("../static/rvod.svg")),
    (
        "space-grotesk.ttf",
        include_bytes!("../../public/fonts/space-grotesk.ttf"),
    ),
    (
        "ibm-plex-mono.ttf",
        include_bytes!("../../public/fonts/ibm-plex-mono.ttf"),
    ),
    (
        "space-grotesk-LICENSE.txt",
        include_bytes!("../static/space-grotesk-LICENSE.txt"),
    ),
    (
        "plex-LICENSE.txt",
        include_bytes!("../static/plex-LICENSE.txt"),
    ),
    ("LICENSE.txt", include_bytes!("../../LICENSE")),
    ("network.css", include_bytes!("../../assets/network.css")),
    ("site.css", include_bytes!("../static/site.css")),
    ("site.js", include_bytes!("../static/site.js")),
    ("demo.css", include_bytes!("../static/demo.css")),
    ("demo.js", include_bytes!("../static/demo.js")),
];

// One revision for all dependencies, including the fonts referenced from CSS.
fn asset_path() -> String {
    let mut hash = blake3::Hasher::new();
    for (name, data) in ASSETS {
        hash.update(name.as_bytes()).update(data);
    }
    format!("assets/rvod-{}", &hash.finalize().to_hex()[..16])
}

fn main() -> io::Result<()> {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("dist");
    let assets = asset_path();
    fs::create_dir_all(dist.join(&assets))?;
    for (name, data) in ASSETS {
        fs::write(dist.join(&assets).join(name), data)?;
    }
    let page = dioxus_ssr::render_element(page::Home());
    let html =
        format!("<!doctype html>\n<html lang=\"zh-CN\" data-theme=\"light\">{page}</html>\n")
            .replace("@assets", &format!("/{assets}"));
    fs::write(
        dist.join("robots.txt"),
        "User-agent: *\nAllow: /\nSitemap: https://zaofan.org/sitemap.xml\n",
    )?;
    fs::write(
        dist.join("sitemap.xml"),
        r#"<?xml version="1.0" encoding="utf-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>https://zaofan.org/</loc></url></urlset>
"#,
    )?;
    fs::write(dist.join("index.html"), html)?;
    println!("Built {} with {assets}", dist.display());
    Ok(())
}
