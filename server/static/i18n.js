"use strict";

// The server embeds the dictionaries and this script in the same response.
const { t, apiMessage } = (() => {
  const selector = document.getElementById("language");
  const storage = "shigusa.language";
  const languages = Object.keys(translations);
  function match(tag) {
    const [base, ...parts] = tag.toLowerCase().split("-");
    if (base === "zh") {
      if (parts.includes("hans")) return "zh-Hans";
      return parts.some(p => ["hant", "tw", "hk", "mo"].includes(p)) ? "zh-Hant" : "zh-Hans";
    }
    return base === "pt" ? "pt-BR" : languages.find(l => l === base);
  }
  let saved;
  try { saved = localStorage.getItem(storage); } catch {}
  let language = languages.includes(saved) ? saved :
    navigator.languages.map(match).find(Boolean) || "en";

  function t(key, ...values) {
    const message = translations[language][key] ?? translations.en[key] ?? key;
    return message.replace(/\{(\d+)\}/g, (_, i) => values[i]);
  }

  // Preserve the existing API response format. Only translate known server
  // messages, never arbitrary character names, filenames or user input.
  const messages = new Map(Object.entries(translations.ja).map(([k, v]) => [v, k]));
  function apiMessage(text) {
    const key = messages.get(text.trim());
    return key ? t(key) : text;
  }

  function render(root) {
    for (const node of root.querySelectorAll("[data-i18n]"))
      node.textContent = t(node.dataset.i18n);
    for (const attr of ["aria-label", "title", "alt", "placeholder"]) {
      const field = "data-i18n-" + attr;
      for (const node of root.querySelectorAll("[" + field + "]"))
        node.setAttribute(attr, t(node.getAttribute(field)));
    }
  }
  function apply() {
    document.documentElement.lang = language;
    document.documentElement.dir = language === "ar" ? "rtl" : "ltr";
    render(document);
    render(document.getElementById("tileTemplate").content);
  }
  for (const tag of languages) {
    const option = new Option(translations[tag].nativeName, tag, false, tag === language);
    option.lang = tag;
    selector.add(option);
  }
  selector.onchange = () => {
    language = selector.value;
    try { localStorage.setItem(storage, language); } catch {}
    apply();
    window.dispatchEvent(new Event("shigusa:language"));
  };
  apply();
  return { t, apiMessage };
})();
