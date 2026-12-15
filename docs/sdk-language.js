"use strict";

const sdkText = (() => {
  const selector = document.getElementById("language");
  const url = new URL(location.href);
  const supported = Object.keys(sdkLocales);
  const requested = url.searchParams.get("lang");
  let saved;
  try { saved = localStorage.getItem("shigusa.language"); } catch {}
  function match(tag) {
    const [base, ...parts] = tag.toLowerCase().split("-");
    if (base === "zh") {
      if (parts.includes("hans")) return "zh-Hans";
      return parts.some(p => ["hant", "tw", "hk", "mo"].includes(p)) ? "zh-Hant" : "zh-Hans";
    }
    return base === "pt" ? "pt-BR" : supported.find(l => l === base);
  }
  const language = [requested, saved, ...navigator.languages.map(match)]
    .find(l => supported.includes(l)) || "en";
  const text = sdkLocales[language];
  document.documentElement.lang = language;
  document.documentElement.dir = language === "ar" ? "rtl" : "ltr";
  for (const tag of supported) {
    const option = new Option(sdkLocales[tag].nativeName, tag, false, tag === language);
    option.lang = tag;
    selector.add(option);
  }
  selector.onchange = () => {
    try { localStorage.setItem("shigusa.language", selector.value); } catch {}
    url.searchParams.set("lang", selector.value);
    location.assign(url);
  };

  // Place the original links, code and other inline elements where each
  // translation needs them. Translated strings never become HTML.
  for (const el of document.querySelectorAll("[data-msg]")) {
    const children = Array.from(el.children);
    const parts = text[el.dataset.msg].split(/\{(\d+)\}/);
    el.replaceChildren(...parts.map((part, i) => i % 2 ? children[part] : part));
  }
  for (const attr of ["aria-label", "placeholder", "content", "data-label", "data-field"]) {
    const key = "data-msg-" + attr;
    for (const el of document.querySelectorAll("[" + key + "]"))
      el.setAttribute(attr, text[el.getAttribute(key)]);
  }
  if (language !== "en") {
    const paths = { "../README.md": "README.md", "../sdk/typescript/README.md": "sdk.md",
                    "development.md": "development.md" };
    for (const link of document.querySelectorAll("a[href]")) {
      const page = paths[link.getAttribute("href").split("#")[0]];
      if (page) link.href = "i18n/" + language + "/" + page + link.hash;
    }
  }
  return text;
})();
