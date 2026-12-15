"use strict";
// The contact sheet is rendered in a separate session. Scrubbing is local
// and never changes the live stream, including in multi-character mode.
const qualityReview = (() => {
  const dialog = $("quality"), action = $("qAction"), angle = $("qAngle");
  const names = ["通常", "まばたき", "開口", "笑顔", "全身", "歩行"];
  const methods = {
    adjust: ["位置を微調整", "顔幅に対する移動量です。マイナスで上に、プラスで下に移動します。"],
    align: ["斜め顔の位置を調整", "左右の横位置と共通の高さを調整します。基準画像上のピクセル単位で、プラスは右または下に移動します。"],
    garment: ["衣服の二重描画を補正", "襟やボタンの線を正面に合わせ、斜めの絵から陰影を取り込みます。"],
    refit: ["保存済み素材から再構築", "生成時の素材から組み直します。左右45°の顔は対応点も再計算します。手動の位置調整はリセットされます。"],
    regenerate: ["素材を1点だけ再生成（有料）", "ほかの保存済み素材は再利用します。再構築により手動の位置調整はリセットされます。"],
  };
  const adjustments = [
    ["neck","neck","首"], ["eye_closed","blink","閉じた目"],
    ["mouth_open","mouth","開いた口"], ["brow","brows","眉毛"],
  ];
  const stages = {
    starting:"素材を準備中", garment:"衣服を補正中", regenerate:"選択した素材を生成中",
    calibrate:"素材を組み直しています", inspect:"動作を検査中",
  };
  const failures = {
    no_key:"サーバーに Gemini API キーが設定されていません。外部送信は行っていません。",
    rejected:"素材を取得できなかったか、検査に合格しませんでした。自動再試行は行いません。",
    invalid_head:"斜め顔と正面の位置が合いません。顔の素材を確認してください。",
  };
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
      const error = Error(await response.text());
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
      ctx.fillText("歩行用の素材がありません",60,200);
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
    return d === 0 ? "正面" : (d < 0 ? "左 " : "右 ") + Math.abs(d) + "°";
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
    $("qPlay").textContent = "▶ 再生";
  }
  function select(mode, col) {
    stop();
    row = mode;
    angle.value = col;
    draw();
  }
  function play() {
    if (timer) return stop();
    $("qPlay").textContent = "Ⅱ 停止";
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
    $("qCount").textContent = (after ? "修復案 · " : "") + current.columns*current.rows + " カット";
    findings.replaceChildren();
    if (!current.issues.length) findings.textContent = "検査した項目に警告はありません。";
    for (const item of current.issues) {
      button("qFindings", item.message + " ›", () => {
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
        for (const [key,title] of [["left","左向きの横"],["right","右向きの横"],["height","高さ"]]) {
          addSlider(key,title,30,"px");
        }
      }
      for (const [role,key,title] of adjustments) {
        if (!options.adjust.includes(role)) continue;
        addSlider(key,title,12,"%");
      }
      $("qAvailability").textContent = options.targets.length
        ? "元のキャラクターを残して比較できます。"
        : "対応する生成履歴または生成ツールがないため、素材の再生成はできません。";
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
    input.setAttribute("aria-label", title + "の移動量");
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
    $("qDescription").textContent = methods[op]?.[1] || "このキャラクターは確認のみご利用いただけます。";
    $("qTry").textContent = op === "regenerate" ? "1回生成して比較" : "無料で修復案を作成";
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
        trialState(stages[data.stage] || "修復案を作成中", "この画面を閉じても処理は続きます。");
        pollTimer = setTimeout(poll, 1200);
      } else if (data.state === "failed") {
        trialState("修復案を作成できませんでした", failures[data.stage] || "登録済みのキャラクターは変更されていません。素材やサーバーの設定を確認してください。", true);
      } else {
        const result = await decode(data);
        if (token !== epoch) return;
        after = result;
        controls();
        trialState("修復案ができました", "同じ角度で比較できます。保存すると一覧に追加され、元のキャラクターも残ります。",true,true);
      }
    } catch (err) {
      if (token !== epoch) return;
      if (err.status === 404) return resetTrial();
      trialState("状態を確認できません",err.message,false,false,true);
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
        trialState("修復案を準備中","元のキャラクターは変更しません。");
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
    message("確認用の画像を描画しています…");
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
      if (draft) { trialState("修復案を確認中",""); poll(); }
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
