"use strict";
(() => {
  const select = $("character");
  const download = $("downloadCharacter"), upload = $("uploadCharacter");
  const picker = $("characterZip"), status = $("transferStatus");
  const auth = $("transferAuth"), code = $("transferCode");

  function notify(message, error = false) {
    status.hidden = !message;
    status.classList.toggle("error", error);
    status.textContent = message;
  }

  async function headersForTransfer() {
    const config = await fetch("/api/generation", { cache: "no-store" });
    if (!config.ok) throw Error("サーバーの設定を確認できません。");
    if (!(await config.json()).needCode) return {};
    code.value = "";
    auth.returnValue = "";
    auth.showModal();
    code.focus();
    await new Promise(resolve => auth.addEventListener("close", resolve, { once: true }));
    const value = code.value.trim();
    code.value = "";
    return auth.returnValue === "ok" ? { "X-Avatar-Code": value } : null;
  }

  async function transfer(file) {
    const option = select.selectedOptions[0];
    if (!active.ready || !option) return notify("サーバーへの接続を待ってください。", true);
    if (file && file.size > 64 * 1024 * 1024)
      return notify("ZIPは64 MB以内にしてください。", true);
    download.disabled = upload.disabled = true;
    notify("");
    try {
      const headers = await headersForTransfer();
      if (!headers) return;
      const api = "/api/characters";
      notify(file ? "キャラクターを登録中…" : "ZIPを準備中…");
      const response = file
        ? await fetch(api, { method: "POST", headers: { ...headers, "Content-Type": "application/zip" }, body: file })
        : await fetch(api + "/" + encodeURIComponent(option.value), { headers, cache: "no-store" });
      if (!response.ok) {
        notify(await response.text(), true);
        return;
      }
      if (file) {
        const { id, name } = await response.json();
        // The WebSocket list update may arrive before or after the HTTP reply.
        if (!Array.from(select.options).some(o => o.value === id))
          select.add(new Option(name, id));
        select.value = id;
        select.dispatchEvent(new Event("change"));
        notify(name + " を追加しました。");
      } else {
        const a = document.createElement("a");
        a.href = URL.createObjectURL(await response.blob());
        a.download = option.text.replace(/[\\/:*?"<>|]/g, "_") + ".zip";
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 30000);
        notify(a.download + " のダウンロードを開始しました。");
      }
    } catch {
      notify("転送を完了できませんでした。サーバーとの接続を確認してください。", true);
    } finally {
      download.disabled = upload.disabled = false;
    }
  }

  $("transferCancel").onclick = () => auth.close();
  select.addEventListener("change", () => notify(""));
  download.onclick = () => transfer(null);
  upload.onclick = () => picker.click();
  picker.onchange = () => {
    const file = picker.files[0];
    picker.value = "";
    if (file) transfer(file);
  };
})();
