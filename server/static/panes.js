"use strict";

// A pane owns the connection, frame queue and temporary mouse overrides.
// The sidebar supplies the common state on every (re)connection.
class Pane {
  constructor(id) {
    this.id = id;
    this.ready = false;
    this.view = { ...view };
    this.tile = $("tileTemplate").content.firstElementChild.cloneNode(true);
    this.select = this.tile.querySelector(".tileName");
    this.remove = this.tile.querySelector(".removeTile");
    this.player = createPlayer(this.tile);
    this.tile.onpointerdown = e => {
      if (e.target !== this.remove) activate(this);
    };
    this.select.onchange = () => {
      activate(this);
      this.choose(this.select.value);
      $("transferStatus").hidden = true;
    };
    this.remove.onclick = () => removePane(this);
    this.bindMouse(this.tile.querySelector(".viewport"));
  }

  connect() {
    const url = new URL("/ws", location.href);
    url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
    const socket = this.ws = new WebSocket(url);
    socket.binaryType = "arraybuffer";
    socket.onmessage = e => {
      if (typeof e.data !== "string") {
        if (this.ready) this.player.enqueue(e.data);
        return;
      }
      const m = JSON.parse(e.data);
      if (m.type === "hello") this.hello(m);
      else if (this.ready && m.type === "stats") {
        this.player.stats(m);
        if (this === active) showMetrics();
      } else if (this.ready && m.type === "walk" && m.character === this.id) {
        // A character switch also emits an initial stop. Only end a
        // shared forward walk once the participating sessions finish.
        if (m.action === "forward") this.forward = true;
        if (m.action === "stop" && this.forward) {
          this.forward = false;
          if (gait === "forward" && !panes.some(p => p.forward)) showGait("stop");
        }
      }
    };
    socket.onclose = () => {
      this.ready = false;
      this.forward = false;
      this.cancelReaction();
      this.player.flushFrames();
      this.player.stream.textContent = t("reconnecting");
      updateStatus();
      this.retry = setTimeout(() => this.connect(), 1000);
    };
  }

  close() {
    clearTimeout(this.retry);
    this.cancelReaction();
    this.ws.onclose = this.ws.onmessage = null;
    this.ws.close();
    this.player.dispose();
    this.tile.remove();
  }

  choose(id) {
    if (id === this.id) return;
    this.id = id;
    this.cancelReaction();
    this.forward = false;
    if (panes.length === 1) {
      for (const key of Object.keys(earNames)) delete manual[key];
      resetLegs();
      clear(visibility);
      view = { preset: "portrait" };
    }
    this.view = { ...view };
    this.player.reset();
    this.ready = false;
    this.info = null;
    if (this === active) paintedViews();
    this.select.value = id;
    $("character").value = id;
    showMetrics();
    updateStatus();
    if (this.ws.readyState === WebSocket.OPEN)
      this.ws.send(JSON.stringify({ type: "character", id }));
  }

  hello(m) {
    $("version").textContent = m.version ? "v" + m.version : "";
    if (!m.characters.some(c => c.id === this.id)) this.id = m.character;
    updateCharacters(m.characters);
    if (this.id !== m.character) {
      this.ws.send(JSON.stringify({ type: "character", id: this.id }));
      return;
    }
    // Initialise the shared control once. Reconnects and added tiles must
    // preserve the user's thread count.
    if (!threadsInitialized) {
      threadsInitialized = true;
      if (m.hasPaintedViews) $("threads").value = Math.min(4, m.cores);
    }
    this.info = m;
    if (!this.ready) {
      this.player.reset();
      this.ready = true;
      configure([this]);
      this.send("motion", motion);
      this.send("mode", { value: mode });
      this.send("pointer", point);
      this.restoreFace();
      for (const [id, value] of Object.entries(manual))
        if (!isFacial(id)) this.send("param", { id, value });
      for (const [id, visible] of Object.entries(visibility))
        this.send("part", { id, visible });
      this.send("view", this.view);
      this.send("walk", { action: gait, ...walkOptions() });
    }
    updateStatus();
    showMetrics();
    controls();
  }

  send(type, fields = {}) {
    if (!this.ready || this.ws.readyState !== WebSocket.OPEN) return;
    if (type === "view" && !this.info.hasPaintedViews)
      fields = { ...fields, painted: false };
    if (type === "walk") {
      if (!this.info.canWalk && (!this.info.canWalkInPlace || fields.action === "forward")) return;
      if (fields.action) this.forward = false;
    }
    if (type === "param" && !this.info.params.some(p => p.id === fields.id)) return;
    if (type === "part" && !this.info.parts.some(p => p.id === fields.id)) return;
    this.ws.send(JSON.stringify({ type, ...fields }));
  }

  cancelReaction() {
    clearTimeout(this.reactionTimer);
    this.reaction = null;
  }

  restoreFace() {
    this.cancelReaction();
    this.send("expression", { id: expression });
    if (mouth) this.send("mouthShape", { id: mouth });
    for (const [id, value] of Object.entries(manual))
      if (isFacial(id)) this.send("param", { id, value });
  }

  react() {
    if (!this.ready) return;
    const choices = this.info.expressions.filter(id =>
      id !== "neutral" && id !== expression && id !== this.reaction);
    if (!choices.length) return;
    this.cancelReaction();
    this.reaction = choices[Math.floor(Math.random() * choices.length)];
    this.send("expression", { id: this.reaction });
    this.reactionTimer = setTimeout(() => this.restoreFace(), 3000);
  }

  bindMouse(area) {
    const clamp = (n, lo, hi) => Math.min(hi, Math.max(lo, n));
    // The server measures pan in half-frame units, with positive Y up.
    // Account for the canvas's object-fit: contain letterboxing.
    function position(e) {
      const r = area.getBoundingClientRect();
      const h = Math.min(r.height, r.width * 4 / 3);
      return {
        x: (2 * (e.clientX - r.left) - r.width) / (h * .75),
        y: (r.height - 2 * (e.clientY - r.top)) / h,
      };
    }
    const adjust = (x, y, zoom) => {
      this.view = { ...this.view, zoom,
        panX: clamp(x, -2, 2), panY: clamp(y, -2, 2) };
      this.send("view", this.view);
      if (active === this) syncViewInputs();
    };
    area.addEventListener("wheel", e => {
      if (e.ctrlKey || !this.ready) return;
      e.preventDefault();
      activate(this);
      const p = position(e);
      const { panX = 0, panY = 0, zoom = 1 } = this.view;
      const delta = e.deltaY * (e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? area.clientHeight : 1);
      const next = clamp(zoom * Math.exp(-delta * .0015), .2, 4);
      const ratio = next / zoom;
      const x = clamp(p.x, -1, 1), y = clamp(p.y, -1, 1);
      adjust(x + (panX - x) * ratio, y + (panY - y) * ratio, next);
    }, { passive: false });
    let drag;
    area.oncontextmenu = e => e.preventDefault();
    area.onpointerdown = e => {
      if (e.button !== 2 || !this.ready) return;
      e.preventDefault();
      area.setPointerCapture(e.pointerId);
      drag = { start: position(e), view: this.view, pointer: e.pointerId };
      area.classList.add("dragging");
    };
    area.onpointermove = e => {
      if (drag?.pointer !== e.pointerId) return;
      const { panX = 0, panY = 0, zoom = 1 } = drag.view;
      const p = position(e);
      adjust(panX + p.x - drag.start.x, panY + p.y - drag.start.y, zoom);
    };
    area.onlostpointercapture = () => {
      drag = null;
      area.classList.remove("dragging");
    };
    area.onclick = e => {
      if (e.button === 0) this.react();
    };
  }
}

function isFacial(id) {
  return /^(eye|brow|mouth|ear)/.test(id);
}
