# Aether 网站草稿：按「也行」方向重做

> 以下是各轮原型及当时的验收数据。后续第 08 组“多窗口”与第 05 组“玻璃”已独立，见[实际复验](../../../evidence/2026-12-25-community-and-draft.md)。维护时使用[截图槽位表](../../../site-images.md)和[双语下载区规则](../../../site-i18n.md)。

## 本轮反馈与结果

用户对首版草稿提出六点：没有展示自定义配色；没有展示玻璃材质（侧栏透明、文件区透明也算）；目录要系统级、别人在自己 Mac 上也能看到；设置页要单独给一个版面；尽量不展示非黑白主题；大屏要有轻松文字，「也行」作为中文名和关键字。

本轮按这六点重做，预览仍在 <http://localhost:8765/>，源码位于 `site/`，回归测试位于 `scripts/test_site.mjs`。

1. 首屏改为「用腻了访达？也行。」，正文用「黑白看腻了，自定义配色，也行；喜欢垂直标签、双栏、分栏视图，也行；想要玻璃质感，也行」贯穿。`Aether Explorer GPUI · 也行` 同时出现在标题、页头和页脚。
2. 首屏走马灯最终为七组：白／黑、自定义配色、三种视图、垂直标签、玻璃材质、设置页、壁纸。每张图片对应独立标题与说明。
3. 所有 App 截图改用 `/Library`（资源库，每台 Mac 都有），不再出现 `/tmp`、测试夹具、自定义目录或应用程序列表。
4. 新增独立「配色」版面：二维色盘、色相、透明度、保存配色；配图来自真实外观设置页，并附「配色配置」截图。
5. 新增独立「设置」版面：设置页大图加分类卡片（外观、文件行为、功能与快捷键、扩展动作、插件、AI 提供商、权限与诊断、访达服务、关于与更新、操作指南）。
6. 新增「大屏」版面：双栏截图配「桌子多大，工作台就多大」。
7. 移除雅色主题与全部非黑白主题截图；App 画面只保留白色／黑色，配色色样只作为可选项出现。
8. 材质版面写明「侧栏透明、文件区透明、同帧折射、实体回退」，配图是深色模式（白字）下侧栏、工具栏与文件区直接透到真实桌面的截图，没有叠加壁纸。

## 截图来源与边界

全部截图使用隔离 profile（`AETHER_GPUI_DATA_DIR` 指向 `/tmp`）和无交互 `--capture` / `--ui-smoke` 路径生成，没有修改真实用户配置，也没有读取真实用户壁纸。

- `system-white-list`、`system-black-list`、`system-columns`、`system-grid`、`settings-light`、`settings-dark`、`dual-light`：`target/debug/aether-gpui`（`visual-test` 功能）在 `/Library` 上以 `--capture` 生成。
- `glass-desktop`、`glass-toolbar`：真实窗口截屏。隔离 profile 启用 `official.native-glass` 材质插件、原生玻璃、深色模式、透明度 30%，文件区背景 `colorPanelBg` 设为 `#0000002E`（同时写入深色主题绑定）；用 `screencapture -R` 截取窗口区域，背后就是真实桌面。
- `wallpaper-clear`、`wallpaper-blur`：同一构建在灰度系统壁纸上以 `--capture` 生成，分别为 0% 与 50% 模糊。
- `color-editor-light`、`color-editor-dark`、`saved-palettes`：`AETHER_UI_SCENARIO=appearance-color-editor` 的隔离场景截图，只显示外观设置页。
- `og-image.png`：浅色列表截图裁成 1200×630，用作分享卡片。

截图只展示资源库里的系统文件夹（Apple、Application Support、Audio 等），不含私人文件名、私人目录、用户壁纸或账号信息。

## 六组版本的历史验收

- `node --test scripts/test_site.mjs`：11 项通过。覆盖六组场景、循环、暂停／继续、手动切换、键盘、焦点／悬停／后台、动态效果、用户暂停保留、水平触摸和静态资源引用；新增断言要求页面包含「也行」，且不包含「雅色」或 `theme-elegance`。
- `node --check site/app.js`、`git diff --check`：通过。
- 无头 Chrome（CDP）在 1440、390、320 px，浅色与深色共 6 种组合：横向溢出均为 0，六组幻灯片与六个按钮均存在。强制解码全部图片后无加载失败（懒加载检查在 320 px 偶发报告未解码，属检查时机，非资源问题）。
- 无头 Chrome 控制台：无 JavaScript 异常，无 error 级日志。
- 实际渲染检查：首屏、六个走马灯场景、配色版面、材质版面、设置版面、大屏版面、窄窗 390／320 px 均已目视检查。
- 设置页与外观页截图来自真实 App；界面为白色／黑色主题。配色选项本身有颜色，这是「可调色」的证据，不是彩色主题截图。

## 视觉精修（2026-12-22）

用户要求整体做一轮审美优化，并放大首屏右侧展示区。

- 配色改为中性黑白：纸色 `#f5f5f3`／墨色 `#141413`，深色为 `#0d0d0d`／`#f2f2ef`；去掉原来的绿色调，强调字改用中灰，与「只展示黑白」一致。
- 首屏栅格由 0.9fr／1.1fr 改为 0.7fr／1.3fr，页面最大宽度 1440 → 1520 px；展示区改为 10:7 比例、圆角舞台，1440 宽下由约 720×540 放大到约 860×600。
- 截图舞台统一：去掉旋转、假窗口标题栏、角标、印章和说明条，只保留圆角窗口与柔和阴影；玻璃场景用深灰舞台承托白字截图，工具栏玻璃改为胶囊形裁切。
- 中文标题字距由 -0.07～-0.085em 放宽到 -0.035em，行高放到 1.06～1.14；按钮、标签、卡片统一圆角。
- 插件版面去掉交叉的装饰线，改为整齐网格，主程序格用墨色实底；下载卡片去掉虚线和色条。
- 清理：删除未使用的 `glass-light.webp`、`glass-sidebar.webp`、旧 `system-white-list.png`（移到 `/tmp/aether-site-shots/removed-assets`），以及对应的失效 CSS 约 60 条规则。

## 图文同步与品牌图标（2026-12-22）

首屏拆成七张独立 caption，分别对应白／黑、配色、三种视图、垂直标签、玻璃、设置和壁纸。一次只显示当前图片的标题和简短说明，自动播放、按钮、键盘、触摸都使用同一个 goTo 状态更新；真实垂直标签图片为 site/assets/scenes/vertical-tabs.webp。

应用图标从薄荷绿底、紫色折纸 A 重做为「石墨圆角底板＋银白文件夹＋勾形」。文件夹说明用途，勾形呼应「也行」。中间尝试的白字母 A 草案已退役，最终资源没有保留该方案。

`packaging/macos/generate-icon.swift` 生成 16、32、128、256、512 及 @2x 共十个 PNG。运行 `bash scripts/build-app-icon.sh` 即可统一重建 App ICNS、1024 px master 和网站 PNG。App 共享 `brand_mark()` 直接缓存并显示同一 master，已移除旧七瓣轨道标识，不再单独绘制另一个品牌图形。构建脚本仍沿用原有 `CFBundleIconFile=icon.icns` 入口；已有 DMG／ZIP 和正在使用的旧发行包未改写。

验证：

- node --test scripts/test_site.mjs：12 项全部通过，包含七组图文同步、垂直标签和 master PNG 尺寸。
- `python3 -m unittest scripts/test_app_icon.py`：6 项通过，覆盖所有标准／Retina 尺寸、ICNS 条目、App 与网站 master 一致、生成器缺参数和输出路径失败。
- `cargo test -p aether-gpui --lib brand_icon_ --locked`：1 项通过，直接解码 App 嵌入的资源，检查 1024 方形、透明安全区、中性像素和前景／背景明度。
- `cargo build -p aether-gpui --locked --features visual-test`：最终文件夹图标版本构建通过；普通 feature 路径由定向 Rust 测试编译。
- Swift 生成与 iconutil ICNS 往返：通过，十种尺寸齐全；16／32／64／1024 px 已目视检查。
- `node --check site/app.js`、`git diff --check`、`rustfmt --check --edition 2024 crates/aether-gpui/src/views/expressive.rs`：通过。
- 隔离 profile 使用 `--open /Library --capture` 生成 [真实 App 窗口](captures/icon-refresh/app-library.png)，已目视核实标题栏使用最终文件夹图标。此路径渲染 GPUI scene；网站里原有的功能图保留此前真实拍摄版本，没有覆盖或合成新图标。
- [图标与首访评审页](icon-review.html) 包含大小尺寸预览和实际 App 截图；桌面渲染已目视检查。新图标 PNG、ICNS 与评审页随工作状态交付。
- 通用 `--ui-smoke` 场景在 `runner.rs:619` 出现数组为空时取第 0 项的越界，原因未定位，不能算通过。该 runner 不在本轮图标修改范围；图标实际渲染使用独立的既有 `--capture` 入口验证。本轮验收截图均使用隔离 profile，未通过 UI 或数据库编辑真实用户设置。
- 七组版本的上一会话浏览器检查保存在 [seven-scene-browser-baseline.json](captures/icon-refresh/seven-scene-browser-baseline.json)：1440／390／320 px × 浅／深，均为七组图与七个按钮、零横向溢出、零坏图。本轮未改布局或轮播逻辑，复用了这份同候选基线；另检查了新网站图标的 [实际桌面渲染](captures/icon-refresh/site-desktop.png)。
- [图标与首访评审](http://127.0.0.1:3425/a/uhwqrtjewwbay43uklldjhdy3m/) 已作为本机私有 artifact 交付；它不启用 Pages、不分享公开链接，也不改变 Release 状态。

架构对齐：沿用现有 Swift 生成源、ICNS 打包入口、GPUI Image 缓存模式和静态网站资源；无数据契约或文件操作路径变更。新增一条重建命令，退役重复品牌绘制，未引入依赖。维护文件均低于 800 行，无新增兼容分支。无需新增 ADR。

## 陌生人首访判断

**吸引点**：真实文件工作台截图、垂直标签与双栏、侧栏和文件区透到桌面、自定义颜色可保存。「也行」有记忆点，也能自然承载“按自己习惯用”的定位。

**劝退点**：目前没有可直接安装的公开入口；首屏白／黑漂亮，但单凭它还不能解释为什么值得换掉访达。软件工具栏的无文字图标较密，垂直标签和导航同时展开时左侧占用较宽。玻璃更适合展示个性化，不宜压过文件可读性。新 profile 的文件访问权限提醒出现在右下角且文字截断，需要用户主动寻找下一步。

**建议顺序**：图标与图文同步先完成；下一轮优先讲清双栏／标签带来的具体收益，并精简默认工具栏和首次权限提示，再补更多外观花样。暂不改动软件的布局、权限流程和文件操作逻辑。

## 截图槽位整理（2026-12-23）

原图片集中在 `site/assets/scenes/`，命名在 `system-white-list`、`color-editor-light`、`settings-dark` 之间混用，15 个文件对应页面 17 处引用，替换时无法从文件名判断位置。本轮改为固定槽位：

- 新目录 `site/assets/screens/`，15 个唯一 WebP；命名规则为 `hero-<两位场景号>-<内容>-<状态>.webp` 或 `feature-<内容>.webp`。
- `manifest.json` 记录每个 slot 的文件、目标尺寸、出现位置和中文说明；`index.html` 的每个截图 `<img>` 增加 `data-slot`，`src` 与清单一致。
- `docs/site-images.md` 提供带缩略图的槽位表、直接覆盖和脚本替换两种流程；同一文件被多处引用时已明确标出（`hero-01-white`、`hero-05-glass-desktop`）。
- `scripts/site_images.mjs` 提供 `check`、`list`、`replace`。`replace` 用 ffmpeg 按槽位尺寸居中裁切、cwebp 转 WebP（质量 88、去元数据），旧图备份到 `/tmp`；`--contain` 改为 `#f2f2f1` 补边。`check` 校验 WebP 头、尺寸、`data-slot`、遗漏引用和未登记文件。

上文中 `site/assets/scenes/vertical-tabs.webp` 等旧路径是当时记录；当前路径已迁移为 `site/assets/screens/` 下的槽位文件。

验证：

- `node --test scripts/test_site.mjs`：13 项通过（新增 manifest／命名规则 1 项），旧的 `assets/scenes/` 引用检查通过。
- `node scripts/site_images.mjs check`：15 个文件、17 处引用全部通过；15 个资源在 `127.0.0.1:8765` 均返回 HTTP 200。
- `replace` 用 600×600 纯色图分别测试 cover 与 `--contain`：输出均为 1800×1201，contain 的补边为 `#f2f2f1`；随后恢复原图并核对回原字节。
- Chrome 1440 px 截图与 CDP 390 px 设备模拟实看通过；390 px 下 4 列导航、7 个场景按钮齐全，`scrollWidth=390`，无横向溢出。旧 `scenes/` 目录移入 `/tmp/aether-site-scenes-backup-1223/scenes`，未删除。

已知边界：现有 15 张截图仍拍摄于旧图标时期，标题栏左上角大多还是旧标识；README 已标注，换图时优先重拍。`og-image.png` 也仍是旧版构图。未提交、推送、发布或部署。

## 网站中英双语（2026-12-23）

用户追加「网页增加国际化功能」，随后要求继续。接续原会话时，字典、DOM 绑定及样式初稿已经存在，尚无测试或浏览器验收。原先不做多语言的范围约束由本次中英双语需求替代；禁止提交、推送和发布的边界继续有效。

本轮完成：

- 顶栏中文／EN 即时切换，选择写入 `aether-site-locale`，显式链接支持 `?lang=zh-CN` 与 `?lang=en`，其他参数和 hash 保留。启动优先级为 URL → 本机已保存选择 → 支持的浏览器语言 → 简体中文。
- 正文、七组标题与说明、场景按钮、图片 alt、aria label／角色说明、title／description／Open Graph 同步翻译。切换不重建轮播，不改变当前场景、用户暂停或减少动态效果状态。
- 原生静态脚本和两份字典，无网络翻译服务或前端依赖。纯文本使用 `textContent`；富文本只保留 `br/em/strong/code`，丢弃属性。禁用 JavaScript 后完整中文页仍可阅读，语言控制隐藏。
- 英文标题按实际版面精简，避免最长 caption 为其他场景制造大块空白；320 px 场景按钮用 B&W，完整名称仍在当前场景标题和无障碍标签中。语言按钮最小尺寸增至 32×32 px。

### 先复现，再修正

新增真实 Chrome DOM 回归后，初稿出现四个确定失败：未知语言回退英文；`[data-locale]` 误选 HTML 根节点，让每次普通点击也触发语言更新；中文选择从 URL 消失；英文 OG 当前语言与备用语言重复。修复均留在 `site/i18n.js`。随后补齐中文轮播角色说明。视觉回归另复现英文玻璃标题达 5 行、320 px 标签截断，已通过缩短英文文案修复。

### 验收证据

- `node --test scripts/test_site.mjs scripts/test_site_i18n.mjs`：**34 项通过、0 失败**，含原 13 项轮播／图片槽位测试和 21 项国际化测试。测试覆盖语言优先级、变体、未知语言、持久化与无存储、无效设置、字典缺失与变量、富文本、首次英文标题、meta／alt／aria、七场景同步、暂停／减少动态效果及禁用 JavaScript。
- [布局记录](captures/i18n/layout.json)：中英 × 1440／390／320 px × 浅深色共 **12 组**；全部无横向滚动、无顶栏重叠、无场景按钮截断、无坏图。每组额外遍历 7 个场景，宽度均未溢出。
- 已目视检查本轮真实 Chrome 渲染：[英文桌面](captures/i18n/en-1440-light.png)、[英文 320 px 深色](captures/i18n/en-320-dark.png)、[中文 390 px](captures/i18n/zh-CN-390-light.png)，以及英文工作台、配色、材质、插件和下载版面。截图目录中保留全部 12 组首屏与 7 个英文版面。
- 集成测试使用临时 HTTP server 与独立 headless Chrome profile，未接入个人浏览器或软件 profile；结束后仅关闭自建浏览器。浏览器运行无 JavaScript 异常。
- `node --check`（i18n 运行时、两份字典、app 与浏览器测试）、图片槽位校验、`git diff --check` 通过；中英文预览 URL 均返回 HTTP 200。测试完整输出见 [tests.log](captures/i18n/tests.log)。
- `python3 scripts/check-docs.py` 未通过：索引指向尚未跟踪的 `docs/site-i18n.md`、本轮计划，以及预存的 `docs/site-images.md`、社区版验收记录，共 4 处。相关文件均存在，本轮文档的本地链接另行校验通过；不为使检查转绿而修改 Git index。之后若用户授权整理提交，由提交者将相应新文档纳入 Git 后重跑总检查。
- 使用与维护入口：[网站国际化说明](../../../site-i18n.md)。图片仍为原有 App 截图，网页切换语言不翻译图片内的中文；分享抓取器不执行 JavaScript 时仍读到静态中文 meta。

架构对齐：语言状态由 i18n owner 唯一管理，轮播仍由 app owner 管理，通过单一 localechange 事件连接；退役根节点误监听、错误默认值和重复 OG 备用语言，未增加路由器或第二套轮播。复杂度增量为两份字典、189 行运行时与独立浏览器测试；HTML 为 804 行声明式内容，本轮新增角色属性后略过 800 行，无内联控制器，保留既有静态结构；CSS 原有约 2600 行，仅追加语言控件／英文排版，不在本轮重构整站。ADR Backfill：skip，方案与维护契约已由计划及使用说明记录。

## 后续边界

本地草稿任务已完成。Git 提交、推送、Release 发布与 Pages 部署仍禁止执行；PAGES-4／PAGES-5 保留待授权状态。预览服务器继续保留，等待用户查看与反馈。
