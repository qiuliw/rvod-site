"use strict";

function setupNetwork() {
  const figure = document.querySelector(".peer-explorer");
  const relay = figure.querySelector(".peer-route-relay");
  const button = figure.querySelector("button");
  const motion = matchMedia("(prefers-reduced-motion: reduce)");
  const states = [
    ["wifi", "direct", "手机直连 · 接收分片", 4500],
    ["cellular", "relay", "手机经中继 · 接收分片", 4500],
    ["wifi", "relay", "正在恢复直连", 500],
  ];
  let playing = !motion.matches;
  let step = 0;
  let timer;

  function update() {
    clearTimeout(timer);
    const [network, route, text, delay] = states[step];
    const path = relay.dataset[network];
    relay.setAttribute("d", path);
    for (const packet of figure.querySelectorAll(".peer-packet-relay")) {
      packet.style.offsetPath = "path('" + path + "')";
    }
    const active = playing && !document.hidden;
    Object.assign(figure.dataset, {network, path: route, playing: active});
    figure.querySelector(".peer-path-label").textContent = text;
    const action = playing ? "暂停" : "播放";
    button.querySelector("span").textContent = action;
    button.setAttribute("aria-label", action + "网络动画");
    button.querySelector("path").setAttribute("d", playing ? "M2 1h3v10H2zM7 1h3v10H7z" : "M3 1l8 5-8 5z");
    if (active) timer = setTimeout(() => {
      step = (step + 1) % states.length;
      update();
    }, delay);
  }

  button.addEventListener("click", () => { playing = !playing; update(); });
  motion.addEventListener("change", () => { playing = !motion.matches; update(); });
  document.addEventListener("visibilitychange", update);
  update();
}

function setupNavigation() {
  const root = document.documentElement;
  const theme = document.getElementById("theme");
  const menu = document.getElementById("menu");
  const nav = document.getElementById("nav");
  theme.setAttribute("aria-pressed", root.dataset.theme === "dark");
  theme.addEventListener("click", () => {
    const dark = root.dataset.theme !== "dark";
    root.dataset.theme = dark ? "dark" : "light";
    theme.setAttribute("aria-pressed", dark);
    try { localStorage.setItem("rvod-theme", root.dataset.theme); } catch {}
  });

  function setMenu(open) {
    menu.setAttribute("aria-expanded", open);
    nav.classList.toggle("open", open);
  }
  document.addEventListener("click", event => {
    setMenu(menu.contains(event.target) && !nav.classList.contains("open"));
  });
  document.addEventListener("keydown", event => {
    if (event.key === "Escape" && nav.classList.contains("open")) {
      setMenu(false);
      menu.focus();
    }
  });
  matchMedia("(max-width: 900px)").addEventListener("change", () => setMenu(false));
}

function setupSearch() {
  const dialog = document.querySelector("dialog");
  const input = dialog.querySelector("input");
  const results = document.getElementById("results");
  const items = [...document.querySelectorAll("main section[id]")].map(section => ({
    title: section.querySelector(".eyebrow").textContent + " · " + section.querySelector("h2").textContent,
    link: "#" + section.id,
    text: section.textContent.toLowerCase(),
  }));
  for (const details of document.querySelectorAll("#faq details")) {
    items.push({title: details.querySelector("summary").textContent,
      text: details.textContent.toLowerCase(), link: "#faq", details});
  }

  function render() {
    const query = input.value.trim().toLowerCase();
    results.replaceChildren();
    for (const item of items) {
      if (!item.text.includes(query)) continue;
      const link = document.createElement("a");
      link.href = item.link;
      link.textContent = item.title;
      link.addEventListener("click", () => {
        dialog.close();
        if (item.details) {
          item.details.open = true;
          requestAnimationFrame(() => item.details.scrollIntoView({block: "center"}));
        }
      });
      results.append(link);
    }
    if (!results.childElementCount) {
      const empty = document.createElement("p");
      empty.textContent = "没有找到匹配内容，试试「点播」或「直播」。";
      results.append(empty);
    }
  }

  function open() {
    input.value = "";
    render();
    dialog.showModal();
    input.focus();
  }
  input.addEventListener("input", render);
  input.addEventListener("keydown", event => {
    if (event.key === "Enter" && !event.isComposing) {
      event.preventDefault();
      results.querySelector("a")?.click();
    }
  });
  document.getElementById("search").addEventListener("click", open);
  dialog.addEventListener("click", event => { if (event.target === dialog) dialog.close(); });
  document.addEventListener("keydown", event => {
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      open();
    }
  });
}

function setupExamples() {
  const buttons = document.querySelectorAll("[data-example]");
  const copy = document.getElementById("copy");
  let reset;
  for (const button of buttons) {
    button.addEventListener("click", () => {
      for (const tab of buttons) {
        tab.setAttribute("aria-pressed", button === tab);
        document.getElementById(tab.dataset.example).parentElement.hidden = tab !== button;
      }
      copy.textContent = "复制命令";
    });
  }
  copy.addEventListener("click", async () => {
    const code = document.querySelector(".sample:not([hidden]) code");
    try {
      await navigator.clipboard.writeText(code.textContent);
      copy.textContent = "已复制";
    } catch {
      window.getSelection().selectAllChildren(code);
      copy.textContent = "请手动复制";
    }
    clearTimeout(reset);
    reset = setTimeout(() => { copy.textContent = "复制命令"; }, 2000);
  });
}

setupNetwork();
setupNavigation();
setupSearch();
setupExamples();
