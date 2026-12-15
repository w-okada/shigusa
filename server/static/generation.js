"use strict";
(() => {
  const api = "/api/generation";
  const storageKey = "shigusa.lastGeneration";
  const dialog = $("creator");
  const trigger = $("createCharacter");
  const start = $("startGeneration");
  const consent = $("paidConsent");
  const code = $("accessCode");
  let stages, partNames;
  function translateLabels() {
    stages = {
      starting: t("preparing"),
      design: t("designStage"),
      master: t("masterStage"),
      parts: t("partsStage"),
      variants: t("variantsStage"),
      turns: t("turnsStage"),
      calibrate: t("calibrateStage"),
      check: t("checkStage"),
      convert: t("convertStage"),
      inspect: t("inspectStage"),
    };
    partNames = {
      turn_head:t("turnHead"),
      turn_torso_left:t("turnTorsoLeft"), turn_torso_right:t("turnTorsoRight"),
      design:t("design"), master:t("master"), hair_back:t("hairBack"), hair_side:t("hairSide"), hair_front:t("hairFront"),
      neck:t("neck"), arms:t("arms"), torso:t("torso"), body:t("body"), ears:t("ears"), face:t("face"), head:t("head"),
      nose:t("nose"), eye_white:t("eyeWhite"), eye_line:t("eyeLine"), iris:t("iris"), brows:t("brows"),
      mouth_closed:t("mouthClosed"), mouth_open:t("mouthOpen"), eye_closed:t("eyesClosed"),
      variant_eyes_closed:t("blinkReference"), variant_mouth_open:t("mouthReference"),
    };
  }
  translateLabels();
  window.addEventListener("shigusa:language", translateLabels);
  function attemptText(status) {
    return Object.entries(status.active || {}).map(([key, attempt]) => {
      const name = partNames[key] || key;
      if (!attempt) return t("recheck", name);
      return t(attempt > 1 ? "repeat" : "attempt", name, attempt, status.max_attempts);
    }).join(t("separator"));
  }
  function showPreviews(keys = []) {
    const list = $("previewList");
    function count() {
      $("partPreviews").hidden = !list.childElementCount;
      $("previewCount").textContent = t("previewCount", list.childElementCount);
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
        error(t("fileFormat"));
      else if (!selected.size || selected.size > 10 * 1024 * 1024)
        error(t("fileSize"));
      else {
        file = selected;
        preview = URL.createObjectURL(file);
        $("sourcePreview").src = preview;
      }
    }
    $("sourcePreview").hidden = !file;
    $("uploadIcon").style.display = file ? "none" : "";
    $("fileLabel").textContent = file ? t("changeFile", file.name) : t("chooseImage");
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

  let currentState = "edit";
  function display(state) {
    currentState = state;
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
    start.textContent = retry ? t("resume") : t("start");
    trigger.textContent = { edit:t("create"), failed:t("checkJob"), invalid:t("checkJob"),
      running:t("generating"), ready:t("complete") }[state];
    consent.checked = false;
    update();
  }

  async function configureGeneration() {
    try {
      const config = await (await fetch(api, {cache:"no-store"})).json();
      enabled = config.enabled;
      $("accessField").hidden = !config.needCode;
      code.required = config.needCode;
      if (!enabled) error(t("disabled"));
      else if (config.busy && !job) error(t("busy"));
    } catch {
      enabled = false;
      error(t("connection"));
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
        error(t("previousMissing"));
        return;
      }
      if (!res.ok) throw Error();
      const status = await res.json();
      showPreviews(status.previews);
      $("turnFee").hidden = !status.painted;
      const title = $("jobTitle"), detail = $("jobDetail"), bar = $("jobProgress");
      if (status.state === "ready") {
        display("ready");
        title.textContent = t("readyName", status.name);
        detail.textContent = t("partCount", status.parts) + " " + (status.painted ? t("canTurn") : t("canSelect"));
        if (status.inspection) {
          const count = status.inspection.issues.length;
          detail.textContent += " " + (count ? t("issueCount", count) : t("inspected"));
          qualityReview.preview(job, status.inspection);
        }
        return;
      }
      if (status.state === "failed") {
        const invalid = status.stage === "invalid";
        display(invalid ? "invalid" : "failed");
        title.textContent = invalid ? t("imageFailed") : t("failed");
        detail.textContent = ({
          invalid:t("invalid"),
          invalid_front:t("invalidFront"),
          no_key:t("noKey"),
          incomplete:status.missing?.includes("turn_head")
            ? t("invalidTurn")
            : t("missing", (status.missing || []).map(k => partNames[k] || k).join(t("separator"))),
          starting:t("checkPython"),
        })[status.stage] || t("stopped", stages[status.stage] || t("processing"));
        return;
      }
      title.textContent = stages[status.stage] || t("processing");
      if (status.total) {
        bar.max = status.total;
        bar.value = status.completed;
      } else bar.removeAttribute("value");
      const attempts = attemptText(status);
      detail.textContent = (status.total ? t("steps", status.completed, status.total) + " " : "") +
        (attempts ? attempts + " · " : "") +
        t("background");
    } catch {
      $("jobDetail").textContent = t("polling");
    }
    setTimeout(poll, 1800);
  }

  function tracking() {
    display("running");
    $("jobTitle").textContent = t("preparingJob");
    $("jobProgress").removeAttribute("value");
    $("jobDetail").textContent = t("background");
    poll();
  }
  $("createForm").onsubmit = async (event) => {
    event.preventDefault();
    if (pending || start.disabled || start.hidden) return;
    pending = true;
    error();
    update();
    start.textContent = t("sending");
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
        error(response.status === 413 ? t("maxSize") : apiMessage(await response.text()));
        return;
      }
      code.value = "";
      remember((await response.json()).id);
      tracking();
    } catch {
      error(t("sendFailed"));
    } finally {
      pending = false;
      start.textContent = retry ? t("resume") : t("start");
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
      error(t("waitingList"));
      return;
    }
    selection.value = job;
    selection.dispatchEvent(new Event("change"));
    dialog.close();
    resetCreation();
  };
  window.addEventListener("shigusa:language", () => {
    if (file) $("fileLabel").textContent = t("changeFile", file.name);
    for (const item of $("previewList").children)
      item.lastChild.textContent = partNames[item.dataset.key] || item.dataset.key;
    if (job) {
      display(currentState);
      if (currentState !== "running") poll();
    }
  });
  if (job) tracking();
})();
