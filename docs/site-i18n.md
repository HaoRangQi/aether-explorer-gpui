# 网站语言切换与文案维护

网站右上角的 **中文 / EN** 会立即切换语言，不刷新页面，也不改变当前轮播位置或暂停状态。手动选择会保存在本机浏览器中。

在仓库根目录启动本地预览：

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory site
```

- 中文：<http://localhost:8765/?lang=zh-CN>
- 英文：<http://localhost:8765/?lang=en>

URL 中的 `lang` 优先于已保存选择；没有指定时，依次使用已保存选择、支持的浏览器语言、中文回退。支持 `en-US` 等英文变体和 `zh-TW` 等中文变体，分别显示英文与简体中文。切换保留其他查询参数和页面锚点。

## 改文案：两份字典，同一个 key

中文在 `site/i18n/zh-CN.js`，英文在 `site/i18n/en.js`。改已有文案直接找到相同 key，同时更新两份字典。例如：

```js
// zh-CN.js
"hero.look": "看看也行",

// en.js
"hero.look": "Take a look",
```

`site/index.html` 保留中文静态内容，新增文案时也应同步写入中文，保证禁用 JavaScript 时仍能阅读。字典漏 key 时运行时回退中文，测试会报告两份字典或页面引用不完整。

页面上的绑定方式：

```html
<span data-i18n="hero.look">看看也行</span>
<p data-i18n-html="hero.1.title">访达不顺手？<br />用腻了访达？<br /><em>试试这个管理器，<strong>也行。</strong></em></p>
<img data-i18n-alt="alt.hero1.white" alt="白色主题" src="assets/screens/hero-01-white.webp" />
```

- `data-i18n`：纯文本。
- `data-i18n-html`：只保留 `br`、`em`、`strong`、`code`，不保留属性。
- `data-i18n-alt`：图片说明。
- `data-i18n-aria-label`、`data-i18n-aria-roledescription`：无障碍标签与角色说明。
- `data-i18n-content`：description、Open Graph 等 meta 内容。
- `data-i18n-title`：轮播场景的 `data-title`，不是 HTML tooltip。

动态文案使用 `window.AetherI18n.t(key, variables)`。`site/app.js` 监听 `aether:localechange`，更新当前场景名、屏幕阅读器播报和暂停按钮。语言状态由 `site/i18n.js` 管理，轮播状态仍由 `site/app.js` 管理。

## 更新下载区

以[发行说明](releases/1.0.1-beta.md)和[清单](evidence/manifest.json)中的公开版本为准，不用开发分支上的新功能替换已发布说明。

1. 在 [index.html](../site/index.html) 核对版本、发行说明链接和下载区。默认只显示 macOS DMG、Windows x64 便携 ZIP 两个下载按钮。Mac 备用 ZIP 与三份 `.sha256` 放在可展开的详情中，所有文件链接固定到同一标签。
2. 同步静态中文和[中文](../site/i18n/zh-CN.js)、[英文](../site/i18n/en.js)字典的 `install.body`、`install.note` 与 `install.windowsNote`。保留 Windows 按钮的 `aria-describedby="windows-note"`，让读屏软件能读到兼容性提示。
3. 运行文末测试，检查两种语言下的下载、校验和平台提示。推送到 `develop` 的 `site/**` 或工作流自身变更会触发 [Pages 部署](../.github/workflows/pages.yml)；仅改说明文档不需要手动部署。

## 替换图片不需要改语言文件

官网使用 [14 个固定截图槽位](site-images.md)，双语 README 复用其中的双栏、网格和玻璃截图。当前画面来自 1.0.1-beta 的中文界面。切换语言只替换图注和替代文字；插件效果在单独配置中主动开启。

页面 HTML 的静态内容为中文；英文正文与 meta 在浏览器载入后应用。分享平台若不执行 JavaScript，会读取中文默认信息。

## 验证文案与布局

```bash
node --test scripts/test_site.mjs scripts/test_site_i18n.mjs
node scripts/site_images.mjs check
```

国际化测试使用 Node.js 22+ 内置 WebSocket 与已安装的 Chrome，自动启动临时 HTTP server 和独立 headless profile，结束后清理，不连接个人浏览器。macOS 默认使用 `/Applications/Google Chrome.app`；其他路径可指定：

```bash
CHROME_BIN=/path/to/chrome node --test scripts/test_site_i18n.mjs
```

需要保存中英、1440／390／320 px、浅深色的渲染截图及布局记录时：

```bash
SITE_I18N_EVIDENCE_DIR=/tmp/aether-i18n-check node --test scripts/test_site_i18n.mjs
```

上述操作只做本地测试，不提交、推送或部署站点。
