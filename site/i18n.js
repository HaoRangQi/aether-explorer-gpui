(function () {
  "use strict";

  const supported = ["zh-CN", "en"];
  const fallback = "zh-CN";
  const storageKey = "aether-site-locale";
  const messages = window.AetherI18nMessages || {};
  const richTags = new Set(["BR", "EM", "STRONG", "CODE"]);

  const normalize = (value) => {
    if (!value) return null;
    const tag = String(value).trim().toLowerCase().replace("_", "-");
    if (tag === "zh" || tag.startsWith("zh-")) return "zh-CN";
    if (tag === "en" || tag.startsWith("en-")) return "en";
    return null;
  };

  const storedLocale = () => {
    try {
      return normalize(localStorage.getItem(storageKey));
    } catch {
      return null;
    }
  };

  const saveLocale = (value) => {
    try {
      localStorage.setItem(storageKey, value);
    } catch {
      // 私密窗口或禁用存储时仍然允许本次切换。
    }
  };

  const queryLocale = () => {
    try {
      return normalize(new URLSearchParams(window.location.search).get("lang"));
    } catch {
      return null;
    }
  };

  const browserLocale = () => {
    const tags = Array.isArray(navigator.languages) && navigator.languages.length
      ? navigator.languages
      : [navigator.language];
    for (const tag of tags) {
      const locale = normalize(tag);
      if (locale) return locale;
    }
    return fallback;
  };

  let locale = queryLocale() || storedLocale() || browserLocale();
  if (!supported.includes(locale)) locale = fallback;

  function t(key, variables) {
    const table = messages[locale] || messages[fallback] || {};
    let value = table[key];
    if (value === undefined) value = (messages[fallback] || {})[key];
    if (value === undefined) return key;
    if (!variables) return value;
    return value.replace(/\{(\w+)\}/g, (_, name) =>
      variables[name] === undefined ? `{${name}}` : String(variables[name]),
    );
  }

  // 只保留文案需要的行内标签，丢弃属性和其他元素，避免把字典当成任意 HTML 入口。
  function richText(value) {
    const template = document.createElement("template");
    template.innerHTML = value;
    const fragment = document.createDocumentFragment();
    const copy = (node, target) => {
      if (node.nodeType === Node.TEXT_NODE) {
        target.appendChild(document.createTextNode(node.nodeValue || ""));
        return;
      }
      if (node.nodeType !== Node.ELEMENT_NODE) return;
      if (!richTags.has(node.tagName)) {
        for (const child of node.childNodes) copy(child, target);
        return;
      }
      const element = document.createElement(node.tagName.toLowerCase());
      for (const child of node.childNodes) copy(child, element);
      target.appendChild(element);
    };
    for (const child of template.content.childNodes) copy(child, fragment);
    return fragment;
  }

  function apply() {
    const root = document.documentElement;
    root.lang = locale;
    root.dataset.locale = locale;

    for (const node of document.querySelectorAll("[data-i18n]")) {
      node.textContent = t(node.dataset.i18n);
    }
    for (const node of document.querySelectorAll("[data-i18n-html]")) {
      node.replaceChildren(richText(t(node.dataset.i18nHtml)));
    }
    for (const node of document.querySelectorAll("[data-i18n-aria-label]")) {
      node.setAttribute("aria-label", t(node.dataset.i18nAriaLabel));
    }
    for (const node of document.querySelectorAll("[data-i18n-aria-roledescription]")) {
      node.setAttribute("aria-roledescription", t(node.dataset.i18nAriaRoledescription));
    }
    for (const node of document.querySelectorAll("[data-i18n-alt]")) {
      node.setAttribute("alt", t(node.dataset.i18nAlt));
    }
    for (const node of document.querySelectorAll("[data-i18n-content]")) {
      node.setAttribute("content", t(node.dataset.i18nContent));
    }
    for (const node of document.querySelectorAll("[data-i18n-title]")) {
      node.dataset.title = t(node.dataset.i18nTitle);
    }

    document.title = t("meta.title");

    const canonical = document.querySelector('link[rel="canonical"]');
    const base = canonical?.dataset.baseHref || canonical?.getAttribute("href")?.split("?")[0];
    if (canonical && base) {
      canonical.setAttribute("href", locale === "en" ? `${base}?lang=en` : base);
    }
    const ogUrl = document.querySelector('meta[property="og:url"]');
    if (ogUrl && base) {
      ogUrl.setAttribute("content", locale === "en" ? `${base}?lang=en` : base);
    }
    const ogLocale = document.querySelector('meta[property="og:locale"]');
    if (ogLocale) {
      ogLocale.setAttribute("content", locale === "en" ? "en_US" : "zh_CN");
    }
    const ogAlternate = document.querySelector('meta[property="og:locale:alternate"]');
    if (ogAlternate) {
      ogAlternate.setAttribute("content", locale === "en" ? "zh_CN" : "en_US");
    }

    for (const button of document.querySelectorAll("button[data-locale]")) {
      const active = button.dataset.locale === locale;
      button.setAttribute("aria-pressed", String(active));
      button.classList.toggle("is-active", active);
    }
    root.classList.add("i18n-ready");
  }

  function setLocale(next, { persist = true, updateUrl = true, announce = true } = {}) {
    const normalized = normalize(next);
    if (!normalized || !supported.includes(normalized)) return locale;
    locale = normalized;
    if (persist) saveLocale(locale);
    if (updateUrl) {
      try {
        const url = new URL(window.location.href);
        url.searchParams.set("lang", locale);
        window.history.replaceState(window.history.state, "", url);
      } catch {
        // file:// 等环境可能禁止 replaceState；不影响页面内切换。
      }
    }
    apply();
    if (announce) {
      document.dispatchEvent(new CustomEvent("aether:localechange", { detail: { locale } }));
    }
    return locale;
  }

  function init() {
    apply();
    for (const button of document.querySelectorAll("button[data-locale]")) {
      button.addEventListener("click", () => setLocale(button.dataset.locale));
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init, { once: true });
  } else {
    init();
  }

  window.AetherI18n = {
    t,
    apply,
    setLocale,
    supported,
    messages,
    get locale() {
      return locale;
    },
  };
})();
