# 任播官网

[zaofan.org](https://zaofan.org/) 使用 Rust 和 Dioxus 在构建时生成 HTML。浏览器用本地 CSS、字体及少量 JavaScript 实现交互。分片演示只模拟取片和缓存，网页不会访问本地节点。

## 构建与预览

从仓库根目录执行以下命令。

```sh
cargo run --locked --manifest-path rvod/Cargo.toml
python3 -m http.server 18291 --bind 127.0.0.1 --directory rvod/dist
```

打开 [本地预览](http://127.0.0.1:18291/)。修改源码后重新运行第一条命令并刷新页面。

- `src/page.rs` 定义首页组件、HTTP 示例和常见问题。
- `src/network.rs` 定义网络图和传输路径，`static/site.js` 控制网络动画、搜索、配色和命令示例。
- `static/demo.js` 与 `static/demo.css` 提供分片点播模拟。
- `src/main.rs` 列出构建所需的静态文件并按内容生成版本目录。发布时先上传本次构建打印的 `assets/rvod-…` 目录，再更新 `robots.txt`、`sitemap.xml` 和 `index.html`。首页应重新验证缓存，版本目录可长期缓存。

## 浏览器测试

保持预览服务运行，在另一个终端执行以下命令。测试使用根目录的 Playwright 依赖。

```sh
npm ci
npx playwright install chromium
node rvod/tests/browser.cjs
```

已安装 Google Chrome 时，也可用 `PW_CHANNEL=chrome node rvod/tests/browser.cjs`。传入第一个参数可以测试指定的部署地址。

## 来源

页面布局、配色和网络图改编自 n0, Inc. 的 [iroh.computer](https://github.com/n0-computer/iroh.computer/tree/ff918804a42a21ee5b3571422ed9d9262ee5468b)，遵循 [CC BY 4.0](../LICENSE)。改编版使用任播的中文内容、拓扑说明和交互演示，并改用静态渲染。

[Rvod 标志](https://github.com/qiuliw/rvod-icon)由项目提供。上游附带的 Space Grotesk 和 IBM Plex Mono 使用 SIL Open Font License，授权文本随字体发布。
