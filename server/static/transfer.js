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
    if (!config.ok) throw Error(t("configFailed"));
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
    if (!active.ready || !option) return notify(t("waitConnection"), true);
    if (file && file.size > 64 * 1024 * 1024)
      return notify(t("zipSize"), true);
    download.disabled = upload.disabled = true;
    notify("");
    try {
      const headers = await headersForTransfer();
      if (!headers) return;
      const api = "/api/characters";
      notify(file ? t("registering") : t("preparingZip"));
      const response = file
        ? await fetch(api, { method: "POST", headers: { ...headers, "Content-Type": "application/zip" }, body: file })
        : await fetch(api + "/" + encodeURIComponent(option.value), { headers, cache: "no-store" });
      if (!response.ok) {
        notify(apiMessage(await response.text()), true);
        return;
      }
      if (file) {
        const { id, name } = await response.json();
        // The WebSocket list update may arrive before or after the HTTP reply.
        if (!Array.from(select.options).some(o => o.value === id))
          select.add(new Option(name, id));
        select.value = id;
        select.dispatchEvent(new Event("change"));
        notify(t("added", name));
      } else {
        const a = document.createElement("a");
        a.href = URL.createObjectURL(await response.blob());
        a.download = option.text.replace(/[\\/:*?"<>|]/g, "_") + ".zip";
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 30000);
        notify(t("downloading", a.download));
      }
    } catch {
      notify(t("transferFailed"), true);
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
