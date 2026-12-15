"use strict";
// The contact sheet is rendered in a separate session. Scrubbing is local
// and never changes the live stream, including in multi-character mode.
const qualityReview = (() => {
  const dialog = $("quality"), action = $("qAction"), angle = $("qAngle");
  let names, methods, adjustments, stages, failures;
  function translateLabels() {
    names = [t("neutral"), t("blink"), t("openMouth"), t("smile"), t("full"), t("walking")];
    methods = {
      adjust: [t("adjust"), t("adjustHint")],
      align: [t("align"), t("alignHint")],
      garment: [t("garment"), t("garmentHint")],
      refit: [t("refit"), t("refitHint")],
      regenerate: [t("regenerate"), t("regenerateHint")],
    };
    adjustments = [
      ["neck","neck",t("neck")], ["eye_closed","blink",t("eyesClosed")],
      ["mouth_open","mouth",t("mouthOpen")], ["brow","brows",t("eyebrows")],
    ];
    stages = {
      starting:t("preparingAssets"), garment:t("fixingClothes"), regenerate:t("generatingPart"),
      calibrate:t("rebuilding"), inspect:t("checkingMotion"),
    };
    failures = {
      no_key:t("repairNoKey"),
      rejected:t("rejected"),
      invalid_head:t("invalidHead"),
    };
  }
  translateLabels();
  window.addEventListener("shigusa:language", translateLabels);
  let source, draft, before, after, row, timer, pollTimer, direction, epoch = 0;
  let labels, auth = {}, pending = false;
  const storage = id => "shigusa.trial." + id;
  const api = id => "/api/quality/" + encodeURIComponent(id);
  const message = (text = "", error = false) => {
    $("qMessage").textContent = text;
    $("qMessage").hidden = !text;
    $("qMessage").classList.toggle("error", error);
  };
  async function request(path, method = "GET", data, paid = false) {
    const headers = { ...auth };
    if (data) headers["Content-Type"] = "application/json";
    if (paid) headers["X-Avatar-Generation"] = "confirm";
    const response = await fetch(path, {method, headers, cache:"no-store", body:JSON.stringify(data)});
    if (!response.ok) {
      const error = Error(apiMessage(await response.text()));
      error.status = response.status;
      throw error;
    }
    return response.status === 204 ? null : response.json();
  }
  async function decode(data) {
    const img = new Image();
    img.src = "data:image/jpeg;base64," + data.image;
    await img.decode();
    return {...data, img};
  }
  function paint(canvas, sheet, mode, col) {
    const w = sheet.img.naturalWidth / sheet.columns, h = sheet.img.naturalHeight / sheet.rows;
    if (mode >= sheet.rows) {
      const ctx = canvas.getContext("2d");
      ctx.clearRect(0,0,canvas.width,canvas.height);
      ctx.fillStyle = "#abb4c3";
      ctx.font = "16px system-ui";
      ctx.textAlign = "center";
      ctx.fillText(t("noWalk"),160,200,300);
      return;
    }
    canvas.getContext("2d").drawImage(sheet.img, col*w, mode*h, w, h, 0, 0, canvas.width, canvas.height);
  }
  function button(parent, title, handler) {
    const b = document.createElement("button");
    b.textContent = title;
    b.onclick = handler;
    $(parent).append(b);
    return b;
  }
  function degrees(col) {
    const d = Math.round((col * 2 / (before.columns - 1) - 1) * before.limit * 10) / 10;
    return d === 0 ? t("front") : t(d < 0 ? "degreesLeft" : "degreesRight", Math.abs(d));
  }
  function draw() {
    const col = +angle.value;
    paint($("qBefore"), before, row, col);
    if (after) paint($("qAfter"), after, row, col);
    $("qDegrees").textContent = degrees(col);
    angle.setAttribute("aria-valuetext", degrees(col));
    [...$("qModes").children].forEach((b,i) => b.setAttribute("aria-pressed", i === row));
    for (const b of $("qStops").children) b.setAttribute("aria-pressed", +b.dataset.col === col);
  }
  function stop() {
    clearInterval(timer);
    timer = null;
    $("qPlay").textContent = t("play");
  }
  function select(mode, col) {
    stop();
    row = mode;
    angle.value = col;
    draw();
  }
  function play() {
    if (timer) return stop();
    $("qPlay").textContent = t("pause");
    timer = setInterval(() => {
      if (+angle.value >= +angle.max) direction = -1;
      if (+angle.value <= 0) direction = 1;
      angle.value = +angle.value + direction;
      draw();
    }, row === 5 ? 95 : 155);
  }
  $("qPlay").onclick = play;
  angle.oninput = () => select(row, +angle.value);
  function report() {
    const current = after || before, findings = $("qFindings");
    $("qCount").textContent = (after ? t("draft") + " · " : "") + t("shots", current.columns * current.rows);
    findings.replaceChildren();
    if (!current.issues.length) findings.textContent = t("noIssues");
    for (const item of current.issues) {
      button("qFindings", apiMessage(item.message) + " ›", () => {
        select(item.row, item.col);
        if (draft || item.fix === "regenerate") return;
        if (["adjust","garment","refit"].includes(item.fix) && [...action.options].some(o => o.value === item.fix)) {
          action.value = item.fix;
          changeAction();
        }
      });
    }
  }
  function controls() {
    const options = before.options, rows = Math.max(before.rows, after?.rows ?? before.rows);
    $("qModes").replaceChildren();
    names.slice(0, rows).forEach((name,i) => button("qModes",name,() => select(i,+angle.value)));
    angle.max = before.columns-1;
    $("qStops").replaceChildren();
    for (let i=0; i<before.columns; i+=2) {
      button("qStops",degrees(i),() => select(row,i)).dataset.col = i;
    }
    if (row >= rows) row = 4;
    $("qAfterBox").hidden = !after;
    $("qEdit").hidden = !!draft;
    $("qTrial").hidden = !draft;
    if (!draft && action.dataset.source !== source) {
      action.dataset.source = source;
      action.replaceChildren();
      if (options.adjust.length) action.add(new Option(methods.adjust[0],"adjust"));
      for (const op of ["align","garment","refit","regenerate"]) {
        if (op === "regenerate" ? options.targets.length : options[op])
          action.add(new Option(methods[op][0],op));
      }
      if (options.garment && before.issues.some(i => i.fix === "garment")) action.value = "garment";
      $("qPart").replaceChildren();
      for (const key of options.targets) $("qPart").add(new Option(labels[key] || key,key));
      $("qAdjust").replaceChildren();
      if (options.align) {
        for (const [key,title] of [["left",t("leftOffset")],["right",t("rightOffset")],["height",t("height")]]) {
          addSlider(key,title,30,"px");
        }
      }
      for (const [role,key,title] of adjustments) {
        if (!options.adjust.includes(role)) continue;
        addSlider(key,title,12,"%");
      }
      $("qAvailability").textContent = options.targets.length
        ? t("compare")
        : t("noHistory");
      changeAction();
    }
    report();
    draw();
  }
  function addSlider(key,title,max,unit) {
    const label = document.createElement("label"), input = document.createElement("input");
    const out = document.createElement("output");
    input.type = "range"; input.min = -max; input.max = max; input.value = 0;
    input.name = key; input.id = "qShift-" + key;
    input.setAttribute("aria-label", t("offset", title));
    out.value = "0" + unit;
    label.dataset.method = unit === "px" ? "align" : "adjust";
    input.oninput = () => { out.value = input.value + unit; update(); };
    label.append(title, input, out);
    $("qAdjust").append(label);
  }
  function sliders() {
    return [...$("qAdjust").querySelectorAll("label:not([hidden]) input")];
  }
  function update() {
    $("qTry").disabled = pending || !action.value ||
      (action.value === "regenerate" && !$("qConsent").checked) ||
      (!$("qAdjust").hidden && !sliders().some(i => +i.value));
    for (const id of ["qSave","qDiscard","qRefresh"]) $(id).disabled = pending;
  }
  function changeAction() {
    const op = action.value;
    $("qAdjust").hidden = !["adjust","align"].includes(op);
    for (const label of $("qAdjust").children) label.hidden = label.dataset.method !== op;
    $("qPaid").hidden = op !== "regenerate";
    $("qConsent").checked = false;
    $("qDescription").textContent = methods[op]?.[1] || t("inspectOnly");
    $("qTry").textContent = op === "regenerate" ? t("tryOnce") : t("freeRepair");
    update();
  }
  action.onchange = changeAction;
  $("qPart").onchange = () => { $("qConsent").checked = false; update(); };
  $("qConsent").onchange = update;
  function remember(id, value) {
    try {
      if (value) localStorage.setItem(storage(id), value);
      else localStorage.removeItem(storage(id));
    } catch {}
  }
  function trialState(title, text, discard=false, save=false, refresh=false) {
    $("qTrialState").textContent = title;
    $("qTrialText").textContent = text;
    $("qDiscard").hidden = !discard;
    $("qSave").hidden = !save;
    $("qRefresh").hidden = !refresh;
    update();
  }
  function resetTrial() {
    remember(source, null);
    draft = after = null;
    controls();
  }
  async function poll() {
    const token = epoch;
    clearTimeout(pollTimer);
    try {
      const data = await request(api(draft));
      if (token !== epoch) return;
      if (data.source !== source) return resetTrial();
      if (data.state === "running") {
        trialState(stages[data.stage] || t("repairing"), t("backgroundRepair"));
        pollTimer = setTimeout(poll, 1200);
      } else if (data.state === "failed") {
        trialState(t("repairFailed"), failures[data.stage] || t("unchanged"), true);
      } else {
        const result = await decode(data);
        if (token !== epoch) return;
        after = result;
        controls();
        trialState(t("repairReady"), t("compareHint"),true,true);
      }
    } catch (err) {
      if (token !== epoch) return;
      if (err.status === 404) return resetTrial();
      trialState(t("statusFailed"),err.message,false,false,true);
    }
  }
  $("qRefresh").onclick = poll;
  async function mutate(kind) {
    if (pending) return;
    const token = epoch, id = source;
    pending = true;
    update();
    message();
    try {
      if (kind === "try") {
        const data = {operation:action.value};
        const paid = action.value === "regenerate";
        if (paid) data.part = $("qPart").value;
        if (!$("qAdjust").hidden) {
          for (const input of sliders()) data[input.name] = +input.value;
          if (data.left || data.right || data.height) select(0, data.left ? 0 : +angle.max);
          else if (data.blink) select(1, +angle.value);
          else if (data.mouth) select(2, +angle.value);
        }
        $("qConsent").checked = false;
        const result = await request(api(id),"POST",data,paid);
        remember(id,result.id);
        if (token !== epoch) return;
        draft = result.id;
        controls();
        trialState(t("preparingRepair"),t("keepOriginal"));
        poll();
      } else if (kind === "save") {
        const result = await request(api(draft)+"/save","POST");
        remember(id,null);
        if (token !== epoch) return;
        dialog.close();
        if ($("creator").open) $("creator").close();
        const list = $("character");
        if (![...list.options].some(o=>o.value===result.id)) list.add(new Option(result.name,result.id));
        list.value = result.id;
        list.dispatchEvent(new Event("change"));
      } else {
        await request(api(draft),"DELETE");
        remember(id,null);
        if (token === epoch) resetTrial();
      }
    } catch (err) {
      if (token === epoch) message(err.message,true);
    } finally {
      if (token === epoch) { pending = false; update(); }
    }
  }
  $("qTry").onclick = () => mutate("try");
  $("qSave").onclick = () => mutate("save");
  $("qDiscard").onclick = () => mutate("discard");
  async function inspect(token) {
    message(t("rendering"));
    try {
      const result = await decode(await request(api(source)));
      if (token !== epoch) return;
      before = result;
      $("qName").textContent = result.name;
      $("qAuth").hidden = true;
      $("qBody").hidden = false;
      message();
      angle.value = (before.columns-1)/2;
      direction = 1;
      row = 0;
      controls();
      if (draft) { trialState(t("checkingRepair"),""); poll(); }
      if (!matchMedia("(prefers-reduced-motion: reduce)").matches) play();
    } catch (err) {
      if (token !== epoch) return;
      if (err.status === 403) { $("qAuth").hidden = false; $("qCode").focus(); }
      message(err.message,true);
    }
  }
  $("qAuth").onsubmit = e => {
    e.preventDefault();
    auth = {"X-Avatar-Code":$("qCode").value.trim()};
    $("qCode").value = "";
    inspect(++epoch);
  };
  function open(id, partNames) {
    if (!id || dialog.open) return;
    const token = ++epoch;
    source = id; labels = partNames;
    pending = false;
    before = after = draft = null;
    delete action.dataset.source;
    try {
      const stored = localStorage.getItem(storage(id));
      if (/^generated-[0-9a-f]{32}$/.test(stored)) draft = stored;
    } catch {}
    $("qName").textContent = "";
    $("qBody").hidden = $("qAuth").hidden = true;
    dialog.showModal();
    dialog.scrollTop = 0;
    inspect(token);
  }
  $("qClose").onclick = () => dialog.close();
  dialog.onclose = () => {
    ++epoch;
    stop();
    clearTimeout(pollTimer);
    before = after = null;
    auth = {};
    $("qCode").value = "";
  };
  let thumbnail;
  const mini = $("qGenerated");
  // Play the newly generated character only while its completion card is visible.
  new IntersectionObserver(([entry]) => {
    clearInterval(mini.tick);
    if (!entry.isIntersecting || !thumbnail || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let i = 0;
    mini.tick = setInterval(() => {
      const n = thumbnail.columns-1;
      paint(mini,thumbnail,0,Math.round((1+Math.sin(++i/7))*n/2));
    },150);
  }).observe(mini);
  function preview(id, report) {
    mini.hidden = true;
    clearInterval(mini.tick);
    thumbnail = null;
    if (!id) return;
    const img = new Image();
    const sheet = thumbnail = {...report,img};
    img.onload = () => {
      if (thumbnail !== sheet) return;
      paint(mini,sheet,0,(report.columns-1)/2);
      mini.hidden = false;
    };
    img.src = "/api/generation/" + id + "/inspection";
  }
  return {open, preview};
})();
