(() => {
  const demo = document.getElementById("piece-demo");
  if (!demo) return;

  const count = 48;
  const secondsPerPiece = 2;
  const duration = count * secondsPerPiece;
  const sources = [
    ["本机缓存", "M4 6c0-4 16-4 16 0s-16 4-16 0Zm0 0v12c0 4 16 4 16 0V6M4 12c0 4 16 4 16 0"],
    ["对等节点", "M9 6a3 3 0 1 0 6 0 3 3 0 1 0-6 0M2 18a3 3 0 1 0 6 0 3 3 0 1 0-6 0M16 18a3 3 0 1 0 6 0 3 3 0 1 0-6 0M10 9l-4 6m8-6 4 6M8 18h8"],
    ["HTTP 源站", "M3 4h18v7H3zM3 14h18v7H3zM6 7.5h2M6 17.5h2"],
  ];
  const paths = [
    "M50 0 C50 48 128 18 150 66",
    "M150 0 V66",
    "M250 0 C250 48 172 18 150 66",
  ];
  const icon = d => `<svg aria-hidden="true" viewBox="0 0 24 24"><path d="${d}"/></svg>`;

  demo.innerHTML = `
    <div class="piece-heading">
      <span>分片点播模拟</span>
      <span class="piece-total"></span>
    </div>
    <div class="piece-scene" aria-hidden="true">
      <div class="piece-sources">
        ${sources.map(([title, d]) => `<span>${icon(d)}${title}</span>`).join("")}
      </div>
      <svg class="piece-routes" viewBox="0 0 300 66" preserveAspectRatio="none">
        ${paths.map(d => `<g><path d="${d}"/><path d="${d}" pathLength="100"/></g>`).join("")}
      </svg>
      <div class="piece-receiver">${icon("M3 4h18v13H3zM8 21h8m-4-4v4M10 8l4 2.5-4 2.5z")}</div>
    </div>
    <p class="piece-status"></p>
    <div class="piece-seek">
      <div class="piece-blocks" aria-hidden="true">${"<i></i>".repeat(count)}</div>
      <input type="range" min="0" max="${duration}" step="0.1" aria-label="拖动调整模拟播放位置">
    </div>
    <div class="piece-controls">
      <button type="button" class="piece-play">
        ${icon("M6 3l14 9-14 9z")}${icon("M5 4h5v16H5zM14 4h5v16h-5z")}
        <span>播放</span>
      </button>
      <span class="piece-time"></span>
      <button type="button" class="piece-reset">
        ${icon("M3 4v6h6M4 10a8.5 8.5 0 1 1 1.4 7")}重置
      </button>
    </div>`;

  const seek = demo.querySelector("input");
  const play = demo.querySelector(".piece-play");
  const clock = demo.querySelector(".piece-time");
  const status = demo.querySelector(".piece-status");
  const total = demo.querySelector(".piece-total");
  const blocks = demo.querySelectorAll(".piece-blocks i");
  const labels = demo.querySelectorAll(".piece-sources span");
  const routes = demo.querySelectorAll(".piece-routes g");
  const cache = new Set();
  let playing = false;
  let position = 0;
  let request;
  let playback;

  const current = () => Math.min(count - 1, Math.floor(position / secondsPerPiece));
  const format = seconds => [Math.floor(seconds / 60), Math.floor(seconds % 60)]
    .map(n => String(n).padStart(2, "0")).join(":");

  function showPosition() {
    seek.value = position;
    seek.setAttribute("aria-valuetext", format(position));
    clock.textContent = `${format(position)} / ${format(duration)}`;
  }

  function render(piece, source) {
    const action = source === 0 ? "读取" : piece === current() ? "优先获取" : "预取";
    status.textContent = position === duration
      ? "播放结束"
      : `${sources[source][0]} · ${action}第 ${piece + 1} 片`;
    total.textContent = `已缓存 ${cache.size} / ${count} 片`;
    labels.forEach((label, i) => {
      label.classList.toggle("active", source === i);
      routes[i].classList.toggle("active", source === i);
    });
    blocks.forEach((block, i) => {
      block.classList.toggle("cached", cache.has(i));
      block.classList.toggle("fetching", source > 0 && i === piece);
    });
  }

  // A seek replaces the outstanding request. Completed pieces stay available.
  function schedule() {
    clearTimeout(request);
    const start = current();
    const end = Math.min(count, start + (playing ? 6 : 1));
    for (let piece = start; piece < end; piece++) {
      if (cache.has(piece)) continue;
      const source = piece % 4 === 3 ? 2 : 1;
      render(piece, source);
      request = setTimeout(() => {
        cache.add(piece);
        schedule();
      }, source === 1 ? 530 : 840);
      return;
    }
    render(start, 0);
  }

  function setPlaying(value) {
    clearInterval(playback);
    playing = value;
    play.classList.toggle("playing", playing);
    play.querySelector("span").textContent = playing ? "暂停" : "播放";
    if (playing && position === duration) position = 0;
    showPosition();
    schedule();
    if (!playing) return;
    playback = setInterval(() => {
      if (document.hidden || !cache.has(current())) return;
      const before = current();
      position = Math.round(position * 10 + 1) / 10;
      showPosition();
      if (position === duration) setPlaying(false);
      else if (before !== current()) schedule();
    }, 100);
  }

  function reset() {
    cache.clear();
    for (let i = 0; i < 6; i++) cache.add(i);
    position = 0;
    setPlaying(false);
  }

  play.addEventListener("click", () => setPlaying(!playing));
  demo.querySelector(".piece-reset").addEventListener("click", reset);
  for (const jump of document.querySelectorAll("[data-seek]")) {
    jump.addEventListener("click", () => {
      position = Number(jump.dataset.seek);
      setPlaying(false);
      demo.scrollIntoView({block: "nearest"});
      seek.focus({preventScroll: true});
    });
  }
  seek.addEventListener("input", () => {
    position = seek.valueAsNumber;
    if (position === duration) setPlaying(false);
    else {
      showPosition();
      schedule();
    }
  });
  reset();
})();
