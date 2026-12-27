# 网站截图：命名与替换

图片目录：`site/assets/screens/`；清单：`site/assets/screens/manifest.json`。

当前图片来自 `1.0.1-beta` 的 macOS 中文界面，使用隔离配置与“山海画册”示例目录。配色和玻璃示例在拍摄前手动启用相应插件，不是首次启动的默认效果。分享预览图 `site/assets/og-image.png` 从双栏原图顶部裁出，尺寸为 1200×630。

8 组首屏轮播共用下表中的 15 个截图槽位。**按文件名替换，不能按轮播编号推断文件名。** 首屏 05 是玻璃材质；首屏 08 是多窗口，复用网格和双栏图。下方功能版面 “05 / MULTI-WINDOW” 的编号独立。图注和替代文字见[双语维护说明](site-i18n.md)。

- `hero-NN-...`：首屏轮播第 NN 组，编号与页面上的 01–08 一致。
- `feature-...`：首屏下方的功能版面，也可在首屏复用。
- 文件名只用小写英文、数字和连字符；不要放中文、空格、日期或版本号。
- 同一文件被多处引用时只替换一次，所有出现位置会一起更新。下表列出官网内的位置。

[中文 README](../README.md) 和 [英文 README](../README.en.md) 共用官网的中文截图：双栏主图（`feature-bigscreen-dual`）、网格（`hero-03-views-grid`）和玻璃（`hero-05-glass-desktop`）。只翻译图注和替代文字，不另存其他语言的图片。替换这三个槽位时也检查两份 README 的描述是否仍与画面一致。

## 槽位清单

| 预览 | 文件（slot） | 出现位置 | 目标尺寸 | 说明 |
| --- | --- | --- | --- | --- |
| <img src="../site/assets/screens/hero-01-white.webp" width="150" alt=""> | `hero-01-white.webp` | 首屏 01 白色；首屏 03 列表小图 | 1800×1201 | 白色主题，山海画册列表，展开“印刷交付” |
| <img src="../site/assets/screens/hero-01-black.webp" width="150" alt=""> | `hero-01-black.webp` | 首屏 01 黑色；05 / MULTI-WINDOW 深色窗口 | 1800×1201 | 黑色主题，山海画册列表，展开“印刷交付” |
| <img src="../site/assets/screens/hero-02-colors-light.webp" width="150" alt=""> | `hero-02-colors-light.webp` | 首屏 02 主图 | 1800×1134 | 浅绿色主题下的文件列表 |
| <img src="../site/assets/screens/hero-02-colors-dark.webp" width="150" alt=""> | `hero-02-colors-dark.webp` | 首屏 02 小图 | 1800×1134 | 深绿色主题下的文件列表 |
| <img src="../site/assets/screens/hero-03-views-columns.webp" width="150" alt=""> | `hero-03-views-columns.webp` | 首屏 03 分栏主图 | 1800×1201 | Miller 分栏视图 |
| <img src="../site/assets/screens/hero-03-views-grid.webp" width="150" alt=""> | `hero-03-views-grid.webp` | 首屏 03 网格小图；首屏 08 深色窗口 | 1800×1201 | 网格视图（深色） |
| <img src="../site/assets/screens/hero-04-vertical-tabs.webp" width="150" alt=""> | `hero-04-vertical-tabs.webp` | 首屏 04 | 1800×1200 | 垂直标签 |
| <img src="../site/assets/screens/hero-05-glass-desktop.webp" width="150" alt=""> | `hero-05-glass-desktop.webp` | 首屏 05 主图；03 / MATERIAL | 1800×1200 | 壁纸折射，侧栏和文件列表后透出山景 |
| <img src="../site/assets/screens/hero-05-glass-toolbar.webp" width="150" alt=""> | `hero-05-glass-toolbar.webp` | 首屏 05 工具栏小图 | 1324×128 | 玻璃工具栏与视图按钮局部 |
| <img src="../site/assets/screens/hero-06-settings-dark.webp" width="150" alt=""> | `hero-06-settings-dark.webp` | 首屏 06 | 1800×1201 | 设置页：外观与主题配色 |
| <img src="../site/assets/screens/hero-07-wallpaper-clear.webp" width="150" alt=""> | `hero-07-wallpaper-clear.webp` | 首屏 07 主图 | 1800×1201 | 山景壁纸，界面半透明 |
| <img src="../site/assets/screens/hero-07-wallpaper-blur.webp" width="150" alt=""> | `hero-07-wallpaper-blur.webp` | 首屏 07 模糊小图 | 1800×1201 | 同一壁纸 46% 模糊 |
| <img src="../site/assets/screens/feature-color-palettes.webp" width="150" alt=""> | `feature-color-palettes.webp` | 02 / COLOR | 1800×954 | 主题配色与色板库 |
| <img src="../site/assets/screens/feature-settings-light.webp" width="150" alt=""> | `feature-settings-light.webp` | 04 / SETTINGS | 1800×1201 | 设置页：外观（浅色） |
| <img src="../site/assets/screens/feature-bigscreen-dual.webp" width="150" alt=""> | `feature-bigscreen-dual.webp` | 首屏 08 浅色窗口；05 / MULTI-WINDOW 浅色窗口 | 1800×1201 | 双栏：左侧画册列表、右侧风景网格 |

## 替换一张图

### 最省事：直接覆盖

保持文件名不变，把新图导出成 WebP 后覆盖即可，不需要改 HTML。

- 首屏截图建议宽 1800 px、3:2；CSS 会居中偏上裁切，重要内容放上半部。
- `hero-05-glass-toolbar.webp` 固定为 1324×128。
- 其他版面按上表的尺寸导出，比例不同会让版面高度发生变化。

覆盖后刷新 <http://localhost:8765/>。如果浏览器缓存了旧图，按 `⌘⇧R`。

### 手里是 PNG/JPG：用脚本

```bash
node scripts/site_images.mjs replace hero-05-glass-desktop ~/Desktop/新截图.png
```

脚本会按槽位尺寸居中裁切、转成 WebP（质量 88、去掉元数据），把旧图备份到 `/tmp/aether-site-image-backup-*`，然后自动校验。想完整保留画面、不裁切，加 `--contain`，脚本会用 `#f2f2f1` 补边。

### 校验

```bash
node scripts/site_images.mjs check
node scripts/site_images.mjs list
node --test scripts/test_site.mjs
```

`check` 会核对：文件存在、确实是 WebP、尺寸与清单一致、页面每个 `data-slot` 都指向正确文件、没有漏登记或多出来的图。

## 新增或调整槽位

1. 在 `site/assets/screens/manifest.json` 增加一条 slot（id、文件、尺寸、出现位置、说明）。
2. 在 `site/index.html` 对应 `<img>` 上写 `data-slot="..."`，`src`、`width`、`height` 与清单一致。
3. 运行 `node scripts/site_images.mjs check`。

只换图、不换位置时，不需要动 HTML。

## 品牌图

- `../site/assets/icon.png`：1024×1024 主图，页头、页脚和 favicon 共用；由 `bash scripts/build-app-icon.sh` 从矢量源生成，不建议手改。
- `../site/assets/og-image.png`：1200×630 分享卡；目前仍是旧版构图，替换时用同名 PNG 覆盖。

## 当前截图状态

现有截图拍摄于新文件夹图标之前，大多数画面左上角仍是旧标识。替换截图时优先重拍包含标题栏的画面；`hero-05-glass-toolbar.webp` 只有工具栏，不受影响。
