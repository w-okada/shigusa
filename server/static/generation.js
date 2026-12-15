"use strict";
(() => {
  const api = "/api/generation";
  const storageKey = "shigusa.lastGeneration";
  const dialog = $("creator");
  const trigger = $("createCharacter");
  const start = $("startGeneration");
  const consent = $("paidConsent");
  const code = $("accessCode");
  const stages = {
    starting: "準備中",
    design: "原画を生成中",
    master: "正面の母版を生成中",
    parts: "髪や顔、体のパーツを抽出中",
    variants: "まばたきと口の素材を生成中",
    turns: "左右45°の顔と体を生成中",
    calibrate: "顔の対応点を計算して変形を検査中",
    check: "パーツの位置と不足を検査中",
    convert: "アバターに変換中",
    inspect: "顔と体を動かして品質を確認中",
  };
  const partNames = {
    turn_head:"左右45°の顔",
    turn_torso_left:"左45°の体", turn_torso_right:"右45°の体",
    design:"原画", master:"母版", hair_back:"後ろ髪", hair_side:"横髪", hair_front:"前髪",
    neck:"首", arms:"腕", torso:"胴体", body:"体", ears:"耳", face:"顔", head:"頭",
    nose:"鼻", eye_white:"白目", eye_line:"目の輪郭", iris:"虹彩", brows:"眉",
    mouth_closed:"閉じた口", mouth_open:"開いた口", eye_closed:"閉じた目",
    variant_eyes_closed:"閉じ目の母版", variant_mouth_open:"開いた口の母版",
  };
  function attemptText(status) {
    return Object.entries(status.active || {}).map(([key, attempt]) => {
      const name = partNames[key] || key;
      if (!attempt) return name + "の保存済み候補を再検査中";
      return name + " " + attempt + "/" + status.max_attempts + " 回目" +
        (attempt > 1 ? "（再試行）" : "");
    }).join("、");
  }
  function showPreviews(keys = []) {
    const list = $("previewList");
    function count() {
      $("partPreviews").hidden = !list.childElementCount;
      $("previewCount").textContent = list.childElementCount + " 点";
    }
    // Keep loaded images and the scroll position across progress polls.
    const tiles = new Map(Array.from(list.children, item => [item.dataset.key, item]));
    for (const [key, item] of tiles) {
      if (!keys.includes(key)) item.remove();
    }
    keys.forEach((key, index) => {
      let item = tiles.get(key);
      if (!item) {
        item = document.createElement("li");
        item.dataset.key = key;
        const img = new Image();
        img.alt = "";
        img.onerror = () => { item.remove(); count(); };
        img.src = api + "/" + job + "/parts/" + encodeURIComponent(key);
        item.append(img, partNames[key] || key);
      }
      if (list.children[index] !== item)
        list.insertBefore(item, list.children[index] || null);
    });
    count();
  }
  let mode = "upload", file = null, preview = null, job = null;
  let enabled = false, retry = false, pending = false;
  try {
    // Preserve the last job when an existing viewer reconnects after the rename.
    const previousKey = "avatar.lastGeneration";
    job = localStorage.getItem(storageKey) ?? localStorage.getItem(previousKey);
    if (job && localStorage.getItem(previousKey)) {
      localStorage.setItem(storageKey, job);
      localStorage.removeItem(previousKey);
    }
  } catch {}
  if (!/^generated-[0-9a-f]{32}$/.test(job)) job = null;

  function remember(id) {
    job = id;
    try {
      if (id) localStorage.setItem(storageKey, id);
      else localStorage.removeItem(storageKey);
    } catch {}
  }
  function error(message = "") {
    $("createError").textContent = message;
    $("createError").hidden = !message;
  }
  function update() {
    const validInput = $("newName").value.trim() &&
      (mode === "upload" ? file : $("newPrompt").value.trim());
    start.disabled = pending || !enabled || !consent.checked ||
      (!retry && !validInput) || (code.required && !code.value.trim());
  }
  function choose(next) {
    mode = next;
    const upload = mode === "upload";
    $("imagePanel").hidden = !upload;
    $("promptPanel").hidden = upload;
    $("fromImage").setAttribute("aria-pressed", upload);
    $("fromText").setAttribute("aria-pressed", !upload);
    consent.checked = false;
    error();
    update();
  }
  $("fromImage").onclick = () => choose("upload");
  $("fromText").onclick = () => choose("prompt");
  $("createForm").oninput = update;
  function selectTurns() {
    const turns = $("newPainted");
    turns.disabled = $("newPreset").value !== "human";
    if (turns.disabled) turns.checked = false;
    $("turnFee").hidden = !turns.checked;
    consent.checked = false;
    update();
  }
  $("newPreset").onchange = $("newPainted").onchange = selectTurns;

  function selectFile(selected) {
    if (preview) URL.revokeObjectURL(preview);
    preview = null;
    file = null;
    consent.checked = false;
    error();
    if (selected) {
      if (!["image/png","image/jpeg","image/webp"].includes(selected.type))
        error("PNG、JPEG、WebP の一枚絵を選択してください。");
      else if (!selected.size || selected.size > 10 * 1024 * 1024)
        error("空のファイルや10 MBを超える画像は使用できません。");
      else {
        file = selected;
        preview = URL.createObjectURL(file);
        $("sourcePreview").src = preview;
      }
    }
    $("sourcePreview").hidden = !file;
    $("uploadIcon").style.display = file ? "none" : "";
    $("fileLabel").textContent = file ? file.name + "（変更）" : "画像を選択、またはここにドロップ";
    update();
  }
  $("sourceFile").onchange = (e) => selectFile(e.target.files[0]);
  const drop = $("dropZone");
  drop.ondragover = (e) => { e.preventDefault(); drop.classList.add("drag"); };
  drop.ondragleave = () => drop.classList.remove("drag");
  drop.ondrop = (e) => {
    e.preventDefault();
    drop.classList.remove("drag");
    selectFile(e.dataTransfer.files[0]);
  };

  function display(state) {
    retry = state === "failed";
    const edit = state === "edit";
    if (edit) showPreviews();
    const paid = retry || edit;
    const running = state === "running";
    $("createFields").hidden = !edit;
    $("newName").disabled = !edit;
    $("jobPanel").hidden = edit;
    $("jobProgress").hidden = !running;
    if (dialog.open) dialog.scrollTop = 0;
    $("paidFields").hidden = start.hidden = !paid;
    $("createAnother").hidden = running || edit;
    $("viewGenerated").hidden = $("reviewGenerated").hidden = state !== "ready";
    if (state !== "ready") qualityReview.preview(null);
    $("createButtons").hidden = running;
    start.textContent = retry ? "続きから再開" : "生成を開始";
    trigger.textContent = { edit:"＋ 作成", failed:"生成を確認", invalid:"生成を確認",
      running:"生成中…", ready:"生成完了" }[state];
    consent.checked = false;
    update();
  }

  async function configureGeneration() {
    try {
      const config = await (await fetch(api, {cache:"no-store"})).json();
      enabled = config.enabled;
      $("accessField").hidden = !config.needCode;
      code.required = config.needCode;
      if (!enabled) error("生成ツールが無効です。サーバーの設定を確認してください。");
      else if (config.busy && !job) error("別の生成が進行中です。完了後に開始できます。");
    } catch {
      enabled = false;
      error("サーバーとの接続を確認してください。");
    }
    update();
  }
  trigger.onclick = () => {
    error();
    dialog.showModal();
    dialog.scrollTop = 0;
    configureGeneration();
  };
  $("creatorClose").onclick = () => dialog.close();

  async function poll() {
    const id = job;
    if (!id) return;
    try {
      const res = await fetch(api + "/" + id, {cache:"no-store"});
      if (id !== job) return;
      if (res.status === 404) {
        remember(null);
        display("edit");
        error("前回の生成履歴が見つかりません。");
        return;
      }
      if (!res.ok) throw Error();
      const status = await res.json();
      showPreviews(status.previews);
      $("turnFee").hidden = !status.painted;
      const title = $("jobTitle"), detail = $("jobDetail"), bar = $("jobProgress");
      if (status.state === "ready") {
        display("ready");
        title.textContent = status.name + " が完成しました";
        detail.textContent = "描画用に " + status.parts + " パーツを登録しました。" + (status.painted ? "左右45°の描画に対応しています。" : "キャラクター一覧からも選択できます。");
        if (status.inspection) {
          const count = status.inspection.issues.length;
          detail.textContent += count ? " 要確認 " + count + " 件" : " 自動検査完了";
          qualityReview.preview(job, status.inspection);
        }
        return;
      }
      if (status.state === "failed") {
        const invalid = status.stage === "invalid";
        display(invalid ? "invalid" : "failed");
        title.textContent = invalid ? "画像を読み込めませんでした" : "生成を完了できませんでした";
        detail.textContent = ({
          invalid:"PNG・JPEG・WebP の静止画を選択してください。長辺8192px、2400万画素まで対応しています。",
          invalid_front:"正面の目・口・顎の位置を特定できませんでした。両目と口が見える正面の絵で作成してください。",
          no_key:"サーバーの .env に GEMINI_API_KEY を設定してから再開してください。",
          incomplete:status.missing?.includes("turn_head")
            ? "左右45°の顔の検査に合格した画像がありません。再開時に保存済みの候補を再検査し、必要な画像だけ生成します。"
            : "必須素材が不足しています（" + (status.missing || []).map(k => partNames[k] || k).join("、") +
            "）。再開時に保存済みの候補を再検査し、不足分だけ生成します。",
          starting:"サーバーの uv と Python の設定を確認してください。",
        })[status.stage] || (stages[status.stage] || "処理中") +
          "に停止しました。保存済みの素材を使って再開できます。";
        return;
      }
      title.textContent = stages[status.stage] || "処理中";
      if (status.total) {
        bar.max = status.total;
        bar.value = status.completed;
      } else bar.removeAttribute("value");
      const attempts = attemptText(status);
      detail.textContent = (status.total ? status.completed + " / " + status.total + " 工程。 " : "") +
        (attempts ? attempts + "。 " : "") +
        "この画面を閉じても生成は続きます。";
    } catch {
      $("jobDetail").textContent = "進捗を再取得しています。";
    }
    setTimeout(poll, 1800);
  }

  function tracking() {
    display("running");
    $("jobTitle").textContent = "生成を準備しています";
    $("jobProgress").removeAttribute("value");
    $("jobDetail").textContent = "この画面を閉じても生成は続きます。";
    poll();
  }
  $("createForm").onsubmit = async (event) => {
    event.preventDefault();
    if (pending || start.disabled || start.hidden) return;
    pending = true;
    error();
    update();
    start.textContent = "送信中…";
    const options = new URLSearchParams({
      name: $("newName").value.trim(), mode, preset: $("newPreset").value, painted: $("newPainted").checked,
    });
    const headers = {"X-Avatar-Generation":"confirm"};
    if (code.required) headers["X-Avatar-Code"] = code.value.trim();
    try {
      const response = await fetch(retry ? api + "/" + job : api + "?" + options, {
        method:"POST", headers,
        body: retry ? null : mode === "upload" ? file : $("newPrompt").value.trim(),
      });
      if (!response.ok) {
        error(response.status === 413 ? "画像は10 MB以内にしてください。" : await response.text());
        return;
      }
      code.value = "";
      remember((await response.json()).id);
      tracking();
    } catch {
      error("送信結果を確認できませんでした。接続と生成状況を確認してください。");
    } finally {
      pending = false;
      start.textContent = retry ? "続きから再開" : "生成を開始";
      update();
    }
  };
  function resetCreation() {
    remember(null);
    $("createForm").reset();
    selectTurns();
    selectFile(null);
    choose("upload");
    display("edit");
  }
  $("createAnother").onclick = resetCreation;
  $("reviewGenerated").onclick = () => qualityReview.open(job, partNames);
  $("reviewCharacter").onclick = () => qualityReview.open($("character").value, partNames);
  $("viewGenerated").onclick = () => {
    const selection = $("character");
    if (!active.ready || !Array.from(selection.options).some((o) => o.value === job)) {
      error("一覧の更新を待っています。少し待ってからもう一度お試しください。");
      return;
    }
    selection.value = job;
    selection.dispatchEvent(new Event("change"));
    dialog.close();
    resetCreation();
  };
  if (job) tracking();
})();
