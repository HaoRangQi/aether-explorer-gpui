import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import vm from "node:vm";
import { validateSiteImages } from "./site_images.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = readFileSync(resolve(root, "site/app.js"), "utf8");
const titles = ["白 / 黑", "自定义配色", "三种视图", "垂直标签", "玻璃材质", "设置页", "壁纸", "多窗口"];

class Element {
  dataset = {};
  style = {};
  textContent = "";
  disabled = false;
  attributes = new Map();
  listeners = new Map();
  classes = new Set();
  classList = {
    add: (name) => this.classes.add(name),
    toggle: (name, on) => on ? this.classes.add(name) : this.classes.delete(name),
  };

  setAttribute(name, value) { this.attributes.set(name, value); }
  getAttribute(name) { return this.attributes.get(name) ?? null; }
  removeAttribute(name) { this.attributes.delete(name); }
  toggleAttribute(name, on) { on ? this.setAttribute(name, "") : this.removeAttribute(name); }
  addEventListener(name, callback) {
    this.listeners.set(name, [...(this.listeners.get(name) || []), callback]);
  }
  emit(name, event = {}) {
    for (const callback of this.listeners.get(name) || []) callback(event);
  }
}

function setup({ reduced = false, present = true } = {}) {
  let now = 0;
  let frame;
  const document = new Element();
  document.hidden = false;
  document.documentElement = new Element();
  const showcase = new Element();
  showcase.dataset.autoplay = "6200";
  const slides = titles.map((title) => {
    const slide = new Element();
    slide.dataset.title = title;
    return slide;
  });
  const tabs = titles.map((_, index) => {
    const tab = new Element();
    tab.dataset.showcaseTo = String(index);
    return tab;
  });
  const nodes = Object.fromEntries([
    "track", "viewport", "progress", "current", "title", "status", "pause", "prev", "next",
  ].map((key) => [key, new Element()]));
  showcase.querySelectorAll = (selector) =>
    selector === "[data-showcase-slide]" ? slides : tabs;
  showcase.querySelector = (selector) => nodes[selector.slice(15, -1)];
  showcase.contains = (target) => target === showcase || Object.values(nodes).includes(target) || tabs.includes(target);
  const captions = titles.map(() => new Element());
  document.querySelectorAll = (selector) => selector === "[data-showcase-caption]" ? captions : [];
  document.querySelector = (selector) => selector === "[data-showcase]" && present ? showcase : null;
  const preference = new Element();
  preference.matches = reduced;
  const window = {
    matchMedia: () => preference,
    requestAnimationFrame: (callback) => { frame = callback; },
  };
  vm.runInNewContext(source, { document, window, performance: { now: () => now } });
  return {
    document, showcase, slides, tabs, captions, nodes, preference,
    advance(milliseconds) {
      const end = now + milliseconds;
      while (now < end) {
        now = Math.min(now + 100, end);
        const callback = frame;
        frame = null;
        callback?.(now);
      }
    },
    current: () => Number(nodes.current.textContent),
  };
}

test("default shows the white/black pair and exposes one slide", () => {
  const app = setup();
  assert.equal(app.current(), 1);
  assert.equal(app.nodes.title.textContent, titles[0]);
  assert.equal(app.tabs[0].getAttribute("aria-current"), "true");
  assert.equal(app.slides[0].getAttribute("aria-hidden"), null);
  assert.equal(app.slides[1].getAttribute("aria-hidden"), "true");
  assert.equal(app.slides[1].getAttribute("inert"), "");
});

test("hero copy follows the active slide and hides the others", () => {
  const app = setup();
  const visible = () => app.captions.filter((caption) => caption.getAttribute("aria-hidden") === null);
  assert.equal(visible().length, 1);
  assert.equal(app.captions[0].classes.has("is-active"), true);
  app.advance(6200);
  assert.equal(visible().length, 1);
  assert.equal(app.captions[1].classes.has("is-active"), true);
  assert.equal(app.captions[0].getAttribute("aria-hidden"), "true");
  app.tabs[3].emit("click");
  assert.deepEqual(visible(), [app.captions[3]]);
  app.nodes.prev.emit("click");
  assert.deepEqual(visible(), [app.captions[2]]);
});

test("autoplay advances after 6.2 seconds and wraps at the end", () => {
  const app = setup();
  app.advance(6199);
  assert.equal(app.current(), 1);
  app.advance(1);
  assert.equal(app.current(), 2);
  app.advance(6200 * (titles.length - 1));
  assert.equal(app.current(), 1);
});

test("pause freezes rotation; resume starts it again", () => {
  const app = setup();
  app.nodes.pause.emit("click");
  app.advance(7000);
  assert.equal(app.current(), 1);
  assert.equal(app.nodes.pause.getAttribute("aria-pressed"), "true");
  app.nodes.pause.emit("click");
  app.advance(6200);
  assert.equal(app.current(), 2);
});

test("manual controls update the title, hidden slides and announcement", () => {
  const app = setup();
  app.nodes.prev.emit("click");
  assert.equal(app.current(), titles.length);
  app.nodes.next.emit("click");
  assert.equal(app.current(), 1);
  app.tabs[3].emit("click");
  assert.equal(app.nodes.title.textContent, titles[3]);
  assert.match(app.nodes.status.textContent, /第 4 组/);
  assert.equal(app.slides[3].getAttribute("inert"), null);
  assert.equal(app.tabs[0].getAttribute("aria-current"), null);
});

test("arrow, Home and End keyboard shortcuts select scenes", () => {
  const app = setup();
  let prevented = 0;
  const key = (value) => app.showcase.emit("keydown", { key: value, preventDefault() { prevented++; } });
  key("End");
  assert.equal(app.current(), titles.length);
  key("ArrowRight");
  assert.equal(app.current(), 1);
  key("ArrowLeft");
  assert.equal(app.current(), titles.length);
  key("Home");
  assert.equal(app.current(), 1);
  assert.equal(prevented, 4);
});

test("keyboard focus, hover and background tabs suspend autoplay", () => {
  const app = setup();
  app.showcase.emit("focusin");
  app.advance(7000);
  assert.equal(app.current(), 1);
  app.showcase.emit("focusout", { relatedTarget: null });
  app.showcase.emit("pointerenter", { pointerType: "mouse" });
  app.advance(7000);
  assert.equal(app.current(), 1);
  app.showcase.emit("pointerleave");
  app.document.hidden = true;
  app.document.emit("visibilitychange");
  app.advance(7000);
  assert.equal(app.current(), 1);
  app.document.hidden = false;
  app.document.emit("visibilitychange");
  app.advance(6200);
  assert.equal(app.current(), 2);
});

test("reduced motion disables rotation but keeps manual navigation", () => {
  const app = setup({ reduced: true });
  app.advance(7000);
  assert.equal(app.current(), 1);
  assert.equal(app.nodes.pause.disabled, true);
  app.nodes.next.emit("click");
  assert.equal(app.current(), 2);
  app.preference.emit("change", { matches: false });
  assert.equal(app.nodes.pause.disabled, false);
  app.advance(6200);
  assert.equal(app.current(), 3);
});

test("motion preference changes preserve an explicit user pause", () => {
  const app = setup();
  app.nodes.pause.emit("click");
  app.preference.emit("change", { matches: true });
  app.preference.emit("change", { matches: false });
  app.advance(7000);
  assert.equal(app.current(), 1);
  assert.equal(app.nodes.pause.getAttribute("aria-pressed"), "true");
});

test("horizontal touch swipes select scenes; vertical scroll and cancellation do not", () => {
  const app = setup();
  const touch = (name, x, y) => app.nodes.viewport.emit(name, { changedTouches: [{ clientX: x, clientY: y }] });
  touch("touchstart", 200, 100);
  touch("touchend", 120, 105);
  assert.equal(app.current(), 2);
  touch("touchstart", 120, 100);
  touch("touchend", 200, 105);
  assert.equal(app.current(), 1);
  touch("touchstart", 200, 100);
  touch("touchend", 140, 250);
  assert.equal(app.current(), 1);
  touch("touchstart", 200, 100);
  app.nodes.viewport.emit("touchcancel");
  touch("touchend", 120, 105);
  assert.equal(app.current(), 1);
});

test("pages without a showcase still load", () => {
  assert.doesNotThrow(() => setup({ present: false }));
});

test("the static page includes eight scenes, captions and all local assets", () => {
  const html = readFileSync(resolve(root, "site/index.html"), "utf8");
  assert.equal((html.match(/data-showcase-slide/g) || []).length, titles.length);
  assert.equal((html.match(/data-showcase-to="/g) || []).length, titles.length);
  assert.equal((html.match(/data-showcase-caption/g) || []).length, titles.length);
  assert.match(html, /hero-04-vertical-tabs\.webp/);
  assert.doesNotMatch(html, /assets\/scenes\//);
  assert.match(html, /也行/);
  assert.doesNotMatch(html, /雅色/);
  assert.doesNotMatch(html, /theme-elegance/);
  const icon = readFileSync(resolve(root, "site/assets/icon.png"));
  assert.equal(icon.readUInt32BE(0), 0x89504e47, "favicon must be a PNG");
  assert.equal(icon.readUInt32BE(16), 1024, "favicon should keep the master width");
  assert.equal(icon.readUInt32BE(20), 1024, "favicon should keep the master height");
  for (const [, asset] of html.matchAll(/(?:src|href)="([^"]+)"/g)) {
    if (["https:", "http:", "#", "./"].some((prefix) => asset.startsWith(prefix))) continue;
    assert.equal(existsSync(resolve(root, "site", asset)), true, `Missing asset: ${asset}`);
  }
});

test("the release section links to the published community downloads", () => {
  const html = readFileSync(resolve(root, "site/index.html"), "utf8");
  const release = "https://github.com/HaoRangQi/aether-explorer-gpui/releases";
  for (const suffix of ["dmg", "zip", "dmg.sha256", "zip.sha256"]) {
    assert.ok(html.includes(`href="${release}/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-build5.${suffix}"`));
  }
  for (const suffix of ["zip", "zip.sha256"]) {
    assert.ok(html.includes(`href="${release}/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-windows-x64.${suffix}"`));
  }
  assert.ok(html.includes(`href="${release}/tag/v1.0.1-beta"`));
  assert.match(html, /data-i18n="install.body">1\.0\.1-beta/);
  assert.doesNotMatch(html, /BUILD 5/);
  assert.doesNotMatch(html, /LOCAL DRAFT|本地草稿|尚未开放/);
});

function readMessages() {
  const window = {};
  for (const locale of ["zh-CN", "en"]) {
    vm.runInNewContext(readFileSync(resolve(root, `site/i18n/${locale}.js`), "utf8"), { window });
  }
  return window.AetherI18nMessages;
}

test("the download card explains preview limitations in both languages and without JavaScript", () => {
  const html = readFileSync(resolve(root, "site/index.html"), "utf8");
  const messages = readMessages();
  const zh = messages["zh-CN"]["install.windowsNote"];
  const en = messages.en["install.windowsNote"];
  assert.match(zh, /Windows.*兼容性.*尚未完善/);
  assert.match(en, /Windows.*compatibility issues.*incomplete/);
  assert.ok(html.includes(`id="windows-note" data-i18n="install.windowsNote">${zh}</p>`));
  assert.match(html, /<a[^>]*aria-describedby="windows-note"[^>]*>\s*<span[^>]*data-i18n="install.windows"/);
});

test("the opening pitch stays consistent across Chinese fallback and both dictionaries", () => {
  const html = readFileSync(resolve(root, "site/index.html"), "utf8");
  const messages = readMessages();
  const chinese = "访达不顺手？<br />用腻了访达？<br /><em>试试这个管理器，<strong>也行。</strong></em>";
  assert.equal(messages["zh-CN"]["hero.1.title"], chinese);
  assert.ok(html.includes(`data-i18n-html="hero.1.title">${chinese}</p>`));
  assert.match(messages["zh-CN"]["meta.ogDescription"], /^访达不顺手？用腻了访达？试试这个管理器，也行。/);
  assert.match(html, /content="访达不顺手？用腻了访达？试试这个管理器，也行。/);
  assert.equal(messages.en["hero.1.title"], "Finder feels off?<br />Tired of it?<br /><em>Try this file manager.</em>");
});

test("screenshot slots match the manifest and naming rule", () => {
  const report = validateSiteImages();
  assert.deepEqual(report.errors, []);
  assert.equal(report.slots, 14);
  assert.equal(report.references, 19);
  for (const slot of report.manifest.slots) {
    assert.match(
      slot.file,
      /^(hero-\d{2}-[a-z0-9]+(?:-[a-z0-9]+)*|feature-[a-z0-9]+(?:-[a-z0-9]+)*)\.webp$/,
    );
    assert.equal(slot.id, slot.file.replace(/\.webp$/, ""));
  }
});
