import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, extname, join, resolve, sep } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";

// 使用独立临时 profile 验证真实 DOM，不连接用户正在使用的浏览器。
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../site");
const chrome = process.env.CHROME_BIN || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
let server, browser, profile, origin, socket, initialization;
let sequence = 0;
const pending = new Map();
const pageErrors = [];

function send(method, params = {}) {
  return new Promise((resolveCall, reject) => {
    const id = ++sequence;
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error(`CDP timeout: ${method}`));
    }, 10000);
    pending.set(id, { resolve: resolveCall, reject, timer });
    socket.send(JSON.stringify({ id, method, params }));
  });
}

async function evaluate(expression) {
  const result = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  assert.equal(result.exceptionDetails, undefined, JSON.stringify(result.exceptionDetails));
  return result.result.value;
}

async function waitFor(condition) {
  for (let attempt = 0; attempt < 200; attempt++) {
    if (await condition()) return;
    await delay(50);
  }
  throw new Error("Timed out waiting for the isolated site browser");
}

async function navigate({ query = "", languages = ["zh-CN"], stored = null, blocked = false, reduced = false } = {}) {
  if (initialization) await send("Page.removeScriptToEvaluateOnNewDocument", { identifier: initialization });
  const script = `
    Object.defineProperty(navigator, 'languages', { get: () => ${JSON.stringify(languages)} });
    Object.defineProperty(navigator, 'language', { get: () => ${JSON.stringify(languages[0] || "")} });
    localStorage.clear();
    ${stored === null ? "" : `localStorage.setItem('aether-site-locale', ${JSON.stringify(stored)});`}
    ${blocked ? "Object.defineProperty(window, 'localStorage', {get() {throw new Error('Storage disabled');}});" : ""}
  `;
  initialization = (await send("Page.addScriptToEvaluateOnNewDocument", { source: script })).identifier;
  await send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-reduced-motion", value: reduced ? "reduce" : "no-preference" }],
  });
  await send("Page.navigate", { url: `${origin}/${query}` });
  await waitFor(() => evaluate("document.readyState === 'complete' && !!window.AetherI18n && !!document.querySelector('[data-showcase-current]')?.textContent"));
}

async function click(selector) {
  const point = await evaluate(`(() => {
    const element = document.querySelector(${JSON.stringify(selector)});
    // 不继承页面的平滑滚动，否则取到的坐标可能仍在视口外。
    element.scrollIntoView({block: 'center', behavior: 'instant'});
    const r = element.getBoundingClientRect();
    return {x: r.x + r.width / 2, y: r.y + r.height / 2};
  })()`);
  await send("Input.dispatchMouseEvent", { type: "mousePressed", button: "left", clickCount: 1, ...point });
  await send("Input.dispatchMouseEvent", { type: "mouseReleased", button: "left", clickCount: 1, ...point });
}

before(async () => {
  assert.ok(existsSync(chrome), "Set CHROME_BIN to an installed Chrome/Chromium binary");
  server = createServer((request, response) => {
    const path = resolve(root, `.${new URL(request.url, "http://localhost").pathname}`);
    if (path !== root && !path.startsWith(root + sep)) { response.writeHead(403).end(); return; }
    const file = path === root ? join(root, "index.html") : path;
    try {
      const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".png": "image/png", ".webp": "image/webp" };
      response.writeHead(200, { "Content-Type": `${types[extname(file)] || "application/octet-stream"}; charset=utf-8` });
      response.end(readFileSync(file));
    } catch { response.writeHead(404).end(); }
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  origin = `http://127.0.0.1:${server.address().port}`;
  profile = mkdtempSync(join(tmpdir(), "aether-i18n-test-"));
  browser = spawn(chrome, [
    "--headless=new", "--no-first-run", "--no-default-browser-check",
    "--disable-background-networking", "--remote-debugging-port=0",
    `--user-data-dir=${profile}`, "about:blank",
  ], { stdio: "ignore" });
  await waitFor(() => {
    assert.equal(browser.exitCode, null, "Isolated Chrome exited before startup");
    return existsSync(join(profile, "DevToolsActivePort"));
  });
  const port = readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n")[0];
  const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  socket = new WebSocket(targets.find((target) => target.type === "page").webSocketDebuggerUrl);
  await new Promise((ready, reject) => { socket.addEventListener("open", ready, { once: true }); socket.addEventListener("error", reject, { once: true }); });
  socket.addEventListener("message", (event) => {
    const message = JSON.parse(event.data);
    if (message.method === "Runtime.exceptionThrown") pageErrors.push(message.params.exceptionDetails.text);
    const call = pending.get(message.id);
    if (!call) return;
    pending.delete(message.id);
    clearTimeout(call.timer);
    message.error ? call.reject(new Error(JSON.stringify(message.error))) : call.resolve(message.result);
  });
  await send("Page.enable");
  await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false });
});

after(async () => {
  socket?.close();
  if (browser && browser.exitCode === null) {
    const exited = new Promise((ready) => browser.once("exit", ready));
    browser.kill();
    await exited;
  }
  if (server) await new Promise((ready) => server.close(ready));
  if (profile) rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
});

test("URL locale overrides storage and browser preference", async () => {
  await navigate({ query: "?lang=en-GB", stored: "zh-CN", languages: ["zh-CN"] });
  assert.equal(await evaluate("AetherI18n.locale"), "en");
  assert.equal(await evaluate("document.querySelector('[data-showcase-title]').textContent"), "Light / Dark");
  assert.match(await evaluate("document.title"), /workbench/i);
});

test("saved choice overrides browser language", async () => {
  await navigate({ stored: "zh-CN", languages: ["en-US"] });
  assert.equal(await evaluate("AetherI18n.locale"), "zh-CN");
});

test("browser matching supports language variants and ordered preferences", async () => {
  for (const [languages, expected] of [[["en-AU"], "en"], [["zh-TW"], "zh-CN"], [["fr-FR", "en-US"], "en"]]) {
    await navigate({ languages });
    assert.equal(await evaluate("AetherI18n.locale"), expected);
  }
});

test("unsupported browser languages and empty preferences fall back to Chinese", async () => {
  for (const languages of [["fr-FR"], []]) {
    await navigate({ languages, stored: "invalid", query: "?lang=de" });
    assert.equal(await evaluate("AetherI18n.locale"), "zh-CN");
  }
});

test("only language buttons receive language control state", async () => {
  await navigate();
  assert.equal(await evaluate("document.documentElement.getAttribute('aria-pressed')"), null);
  await evaluate("window.localeEvents = 0; document.addEventListener('aether:localechange', () => window.localeEvents++)");
  await click("[data-showcase-next]");
  assert.equal(await evaluate("window.localeEvents"), 0);
  assert.equal(await evaluate("localStorage.getItem('aether-site-locale')"), null);
});

test("language button updates URL, storage and accessible control states", async () => {
  await navigate({ query: "?from=preview#workbench" });
  await click("button[data-locale='en']");
  assert.equal(await evaluate("document.documentElement.lang"), "en");
  assert.equal(await evaluate("localStorage.getItem('aether-site-locale')"), "en");
  assert.equal(await evaluate("location.search"), "?from=preview&lang=en");
  assert.equal(await evaluate("location.hash"), "#workbench");
  assert.equal(await evaluate("document.querySelector('button[data-locale=en]').getAttribute('aria-pressed')"), "true");
  await click("button[data-locale='zh-CN']");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('lang')"), "zh-CN");
  assert.equal(await evaluate("document.querySelector('button[data-locale=en]').getAttribute('aria-pressed')"), "false");
});

test("selection survives reload without relying on URL", async () => {
  await navigate();
  await click("button[data-locale='en']");
  await send("Page.removeScriptToEvaluateOnNewDocument", { identifier: initialization });
  initialization = null;
  await send("Page.navigate", { url: `${origin}/` });
  await waitFor(() => evaluate("document.readyState === 'complete' && !!window.AetherI18n"));
  assert.equal(await evaluate("AetherI18n.locale"), "en");
});

test("unavailable storage does not block switching or URL sync", async () => {
  await navigate({ blocked: true });
  await click("button[data-locale='en']");
  assert.equal(await evaluate("AetherI18n.locale"), "en");
  assert.equal(await evaluate("new URL(location.href).searchParams.get('lang')"), "en");
});

test("invalid setLocale calls leave state unchanged", async () => {
  await navigate();
  assert.equal(await evaluate("AetherI18n.setLocale('de-DE')"), "zh-CN");
  assert.equal(await evaluate("localStorage.getItem('aether-site-locale')"), null);
});

test("English metadata, alternate locale and image descriptions follow selection", async () => {
  await navigate({ query: "?lang=en" });
  const state = await evaluate(`({
    canonical: document.querySelector('[rel=canonical]').href,
    ogUrl: document.querySelector('[property=\"og:url\"]').content,
    locale: document.querySelector('[property=\"og:locale\"]').content,
    alternate: document.querySelector('[property=\"og:locale:alternate\"]').content,
    alt: document.querySelector('[data-slot=hero-01-white]').alt,
    description: document.querySelector('[name=description]').content
  })`);
  assert.match(state.canonical, /\?lang=en$/);
  assert.equal(state.ogUrl, state.canonical);
  assert.equal(state.locale, "en_US");
  assert.equal(state.alternate, "zh_CN");
  assert.match(state.alt, /light theme/);
  assert.doesNotMatch(state.description, /[\u3400-\u9fff]/u);
});

test("dictionaries have matching keys and every static key resolves", async () => {
  await navigate();
  const result = await evaluate(`(() => {
    const messages = AetherI18n.messages;
    const keys = Object.keys(messages['zh-CN']).sort();
    const referenced = [...document.querySelectorAll('*')].flatMap(node => [...node.attributes]
      .filter(a => /^data-i18n(?:-|$)/.test(a.name)).map(a => a.value));
    return { keys, english: Object.keys(messages.en).sort(), missing: referenced.filter(k => !messages.en[k] || !messages['zh-CN'][k]) };
  })()`);
  assert.deepEqual(result.keys, result.english);
  assert.deepEqual(result.missing, []);
});

test("missing translations fall back to Chinese and variables are interpolated", async () => {
  await navigate({ query: "?lang=en" });
  assert.equal(await evaluate("delete AetherI18n.messages.en['hero.look']; AetherI18n.t('hero.look')"), "看看也行");
  assert.equal(await evaluate("AetherI18n.t('missing.key')"), "missing.key");
  assert.equal(await evaluate("AetherI18n.t('showcase.status', {current:4,total:8,title:'Vertical tabs'})"), "Slide 4 of 8, Vertical tabs");
  assert.match(await evaluate("AetherI18n.t('showcase.status', {})"), /\{current\}/);
});

test("rich copy keeps inline formatting but strips elements and attributes", async () => {
  await navigate({ query: "?lang=en" });
  const result = await evaluate(`(() => {
    AetherI18n.messages.en['hero.1.title'] = '<em onclick=alert(1)>Safe</em><br><img src=x onerror=alert(1)><strong>Bold</strong><code>Code</code>';
    AetherI18n.apply();
    const title = document.querySelector('[data-i18n-html=\"hero.1.title\"]');
    return { text: title.textContent, tags: [...title.querySelectorAll('*')].map(n => n.tagName), attributes: [...title.querySelectorAll('*')].flatMap(n => [...n.attributes]) };
  })()`);
  assert.equal(result.text, "SafeBoldCode");
  assert.deepEqual(result.tags, ["EM", "BR", "STRONG", "CODE"]);
  assert.deepEqual(result.attributes, []);
});

test("glass scene shows one centered desktop without a toolbar callout", async () => {
  await navigate({ reduced: true });
  await click("[data-showcase-to='4']");
  const scene = await evaluate(`(() => {
    const panel = document.querySelector('.showcase-slide:not([aria-hidden]) .scene-material');
    const frame = panel.getBoundingClientRect();
    const shot = panel.querySelector('.shot').getBoundingClientRect();
    return {
      slots: [...panel.querySelectorAll('img')].map(img => img.dataset.slot),
      offset: Math.abs((frame.bottom - shot.bottom) - (shot.top - frame.top))
    };
  })()`);
  assert.deepEqual(scene.slots, ["hero-05-glass-desktop"]);
  assert.ok(scene.offset < 1);
});

test("downloads show one package per platform until details are opened", async () => {
  await navigate({ reduced: true });
  const visibleFiles = () => evaluate(`[...document.querySelectorAll('#install a[href*="/download/"]')]
    .filter(link => link.checkVisibility()).map(link => link.pathname.split('/').at(-1))`);
  const mac = "Aether-Explorer-GPUI-1.0.1-beta-build5";
  const win = "Aether-Explorer-GPUI-1.0.1-beta-windows-x64.zip";
  assert.deepEqual(await visibleFiles(), [mac + ".dmg", win]);
  await click("#install summary");
  const packages = [mac + ".dmg", mac + ".zip", win];
  assert.deepEqual((await visibleFiles()).sort(), packages.flatMap(name => [name, name + ".sha256"]).sort());
  await click("button[data-locale='en']");
  assert.equal(await evaluate("document.querySelector('#install details').open"), true);
  await click("#install summary");
  assert.deepEqual(await visibleFiles(), [mac + ".dmg", win]);
});

test("switching language preserves active scene and paused state", async () => {
  await navigate();
  await click("[data-showcase-to='3']");
  await click("[data-showcase-pause]");
  // 从轮播导航返回页首切换语言，覆盖语言按钮最初不在视口内的情形。
  await evaluate("document.querySelector('[data-showcase-to][aria-current]').scrollIntoView({block: 'center', behavior: 'instant'})");
  await click("button[data-locale='en']");
  assert.equal(await evaluate("document.querySelector('[data-showcase-current]').textContent"), "04");
  assert.equal(await evaluate("document.querySelector('[data-showcase-title]').textContent"), "Vertical tabs");
  assert.equal(await evaluate("document.querySelector('[data-showcase-status]').textContent"), "Slide 4 of 8, Vertical tabs");
  assert.equal(await evaluate("document.querySelector('[data-showcase-pause]').getAttribute('aria-label')"), "Resume slideshow");
  await click("button[data-locale='zh-CN']");
  assert.equal(await evaluate("document.querySelector('[data-showcase-title]').textContent"), "垂直标签");
  assert.equal(await evaluate("document.querySelector('[data-showcase-pause]').getAttribute('aria-pressed')"), "true");
});

test("reduced-motion control stays disabled and translated", async () => {
  await navigate({ query: "?lang=en", reduced: true });
  assert.equal(await evaluate("document.querySelector('[data-showcase-pause]').disabled"), true);
  assert.match(await evaluate("document.querySelector('[data-showcase-pause]').getAttribute('aria-label')"), /reduced motion/);
  await click("button[data-locale='zh-CN']");
  assert.match(await evaluate("document.querySelector('[data-showcase-pause]').getAttribute('aria-label')"), /减少动态效果/);
});

test("English page has no leftover Chinese copy outside its language button", async () => {
  await navigate({ query: "?lang=en" });
  const leftovers = await evaluate(`(() => {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const found = [];
    while (walker.nextNode()) {
      const node = walker.currentNode;
      if (node.parentElement.closest('script, style, button[data-locale]')) continue;
      if (/[\u3400-\u9fff]/u.test(node.textContent)) found.push(node.textContent.trim());
    }
    return found;
  })()`);
  assert.deepEqual(leftovers, []);
});

test("Chinese carousel role descriptions are localized", async () => {
  await navigate();
  assert.equal(await evaluate("document.querySelector('[data-showcase-viewport]').getAttribute('aria-roledescription')"), "轮播");
  assert.equal(await evaluate("document.querySelector('[data-showcase-slide]').getAttribute('aria-roledescription')"), "幻灯片");
  await click("button[data-locale='en']");
  assert.equal(await evaluate("document.querySelector('[data-showcase-slide]').getAttribute('aria-roledescription')"), "slide");
});

test("English headlines stay compact across all eight captions", async () => {
  await send("Emulation.setDeviceMetricsOverride", { width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false });
  await navigate({ query: "?lang=en", reduced: true });
  const lines = await evaluate("[...document.querySelectorAll('.hero-title')].map(n => Math.round(n.getBoundingClientRect().height / parseFloat(getComputedStyle(n).lineHeight)))");
  assert.ok(lines.every((count) => count <= 4), `Headline line counts: ${lines.join(', ')}`);
});

test("the workbench describes opening and merging windows in both languages", async () => {
  await navigate({ query: "?lang=en" });
  const windowTitle = "document.querySelector('[data-i18n=\"workbench.row5.title\"]').textContent";
  const windowBody = "document.querySelector('[data-i18n=\"workbench.row5.body\"]').textContent";
  assert.match(await evaluate(windowTitle), /Merge them back/);
  assert.match(await evaluate(windowBody), /Double-click.*title bar.*tab bar.*in order/);
  await click("button[data-locale='zh-CN']");
  assert.match(await evaluate(windowTitle), /多窗口.*合并/);
  assert.match(await evaluate(windowBody), /双击.*标题栏.*标签栏.*按顺序/);
});

test("the static Chinese page remains usable without JavaScript", async () => {
  await send("Emulation.setScriptExecutionDisabled", { value: true });
  try {
    await send("Page.navigate", { url: `${origin}/?lang=en` });
    await waitFor(() => evaluate("document.readyState === 'complete' && !window.AetherI18n"));
    assert.equal(await evaluate("document.documentElement.lang"), "zh-CN");
    assert.match(await evaluate("document.querySelector('.hero-title').textContent"), /用腻了访达/);
    assert.match(await evaluate("document.querySelector('#workbench .ledger-row:last-child h3').textContent"), /多窗口.*合并/);
    assert.equal(await evaluate("getComputedStyle(document.querySelector('.lang-switch')).visibility"), "hidden");
    assert.equal(await evaluate("document.querySelectorAll('.hero-caption.is-active').length"), 1);
  } finally {
    await send("Emulation.setScriptExecutionDisabled", { value: false });
  }
});

test("both languages fit desktop and narrow layouts in both color schemes", async () => {
  const evidenceDirectory = process.env.SITE_I18N_EVIDENCE_DIR;
  if (evidenceDirectory) mkdirSync(evidenceDirectory, { recursive: true });
  const reports = [];
  for (const width of [1440, 390, 320]) {
    await send("Emulation.setDeviceMetricsOverride", { width, height: 1000, deviceScaleFactor: 1, mobile: width < 680 });
    for (const locale of ["zh-CN", "en"]) {
      for (const scheme of ["light", "dark"]) {
        await navigate({ query: `?lang=${locale}`, reduced: true });
        await send("Emulation.setEmulatedMedia", { features: [
          { name: "prefers-color-scheme", value: scheme },
          { name: "prefers-reduced-motion", value: "reduce" },
        ] });
        await evaluate("Promise.all([...document.images].map(img => { img.loading = 'eager'; return img.decode(); }))");
        await evaluate("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))");
        const layout = await evaluate(`(() => {
          const brand = document.querySelector('.brand').getBoundingClientRect();
          const actions = document.querySelector('.top-actions').getBoundingClientRect();
          const downloadCard = document.querySelector('.release-envelope');
          return {
            width: innerWidth, clientWidth: document.documentElement.clientWidth, scrollWidth: document.documentElement.scrollWidth,
            headerOverlap: brand.right > actions.left,
            downloadOverflow: downloadCard.scrollWidth > downloadCard.clientWidth,
            brokenImages: [...document.images].filter(img => !img.naturalWidth).length,
            truncatedTabs: [...document.querySelectorAll('.showcase-nav b')].filter(n => n.scrollWidth > n.clientWidth).length,
            scenes: document.querySelectorAll('[data-showcase-slide]').length,
            language: document.documentElement.lang
          };
        })()`);
        const label = `${locale}-${width}-${scheme}`;
        reports.push({ label, ...layout });
        assert.equal(layout.scrollWidth, layout.clientWidth, `${label}: horizontal overflow`);
        assert.equal(layout.headerOverlap, false, `${label}: header overlap`);
        assert.equal(layout.brokenImages, 0, `${label}: image loading`);
        assert.equal(layout.downloadOverflow, false, `${label}: download card overflow`);
        assert.equal(layout.truncatedTabs, 0, `${label}: truncated scene labels`);
        assert.equal(layout.scenes, 8);
        assert.equal(layout.language, locale);
        if (evidenceDirectory) {
          const shot = await send("Page.captureScreenshot", { format: "png", captureBeyondViewport: false });
          writeFileSync(join(evidenceDirectory, `${label}.png`), Buffer.from(shot.data, "base64"));
          if (width === 1440 && locale === "en" && scheme === "light") {
            for (const selector of ["#workbench", "#look", "#material", "#settings", ".bigscreen", "#plugins", "#install"]) {
              const clip = await evaluate(`(() => {
                const node = document.querySelector(${JSON.stringify(selector)});
                if (!node) return null;
                const r = node.getBoundingClientRect();
                return {x: r.x + scrollX, y: r.y + scrollY, width: r.width, height: r.height, scale: 1};
              })()`);
              if (!clip) continue;
              const section = await send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip });
              writeFileSync(join(evidenceDirectory, `en-section-${selector.slice(1)}.png`), Buffer.from(section.data, "base64"));
            }
          }
        }
        for (let scene = 0; scene < 8; scene++) {
          await evaluate(`document.querySelector('[data-showcase-to="${scene}"]').click()`);
          assert.equal(await evaluate("document.documentElement.scrollWidth - document.documentElement.clientWidth"), 0, `${label}: scene ${scene + 1} overflow`);
        }
      }
    }
  }
  if (evidenceDirectory) writeFileSync(join(evidenceDirectory, "layout.json"), JSON.stringify(reports, null, 2) + "\n");
});

test("site runtime raises no browser exceptions", () => {
  assert.deepEqual(pageErrors, []);
});
