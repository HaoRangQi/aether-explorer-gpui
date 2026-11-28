# 00 · 可行性、首选方案和决策依据

## 1. 判断

**技术上可行，工作量属于独立桌面客户端重建。** 采用 GPUI Kit + `gpui-kit-material` 能省去大量基础控件工作，原项目 Rust 文件服务也有复用价值。关键投入在文件工作台特有交互、数据层、系统行为和验证，而不是从零画按钮。

本手册的取舍是新项目的实施建议，用户已授权编写完整方案。它没有把尚未实现的架构写成老项目已经生效的事实。

## 2. 固定的技术方向

| 决策 | 采用方案 | 理由与代价 |
|---|---|---|
| 产品形态 | 独立 Rust 桌面项目，老项目保留 | 满足用户最新要求，不需双壳兼容或旧更新迁移 |
| UI | GPUI Kit 0.11.0 + Material 0.3.0 | 有实际控件、输入、焦点和主题桥；接受早期生态的验证成本 |
| GPUI来源 | Material默认的 GPUI Fast 0.1.19 | 与作者发布路径一致；平台已按该发布包核对，不混用pre/zed main |
| 视觉 | 桌面密度的 Material 3 / Material You | 复用组件与语义色；文件工作区避免手机式过大留白 |
| 业务代码 | 复制可复用Rust逻辑后按领域整理；TS逻辑移植到core | 保留正确语义，去掉Tauri绑定，不整份复制巨型owner |
| 存储 | 一个SQLite Store；Keychain独立存secret | 历史分页、索引和导入可以事务化；增加SQL schema维护责任 |
| 并发 | GPUI UI线程 + 一个应用Tokio runtime + 有界后台任务 | 保留阻塞协议栈，避免I/O阻塞绘制或无限spawn |
| macOS预览 | 图片纹理/缩略图 + PDFKit/AVKit/Quick Look | 替代HTML img/video/iframe；平台view生命周期需要单独管理 |
| 文件监听 | 事件驱动、合并失效、按需重扫 | 避免活动目录每2.5秒枚举所有文件；网络/事件溢出仍需完整重同步 |
| 自动更新 | 新项目独立发行与Sparkle集成路线 | 使用成熟的macOS更新实现；不搬旧Tauri updater协议与公钥 |

## 3. Material组件库为何适合本项目

用户指定的[gpui-kit-material](https://github.com/mizorewww/gpui-kit-material)提供 Material 3/M3 Expressive 的 tokens、motion、components，而非只有一套配色。0.3.0发布包包含按钮、输入、搜索、选择控件、菜单、导航、tabs、dialogs、sheets、progress、snackbar、icons，以及HCT种子色方案。Kit/Base负责基础行为，Material负责视觉和动效。

按上游发布包清单，最低Rust为1.98；本方案以其平台快照工具链1.98.1作为首个构建候选。主许可证为 `MIT AND Apache-2.0`；Material Symbols资产有Apache-2.0来源，发行包保留相应notice。Kit、Fast和所选native依赖也分别核对许可，不能因为Zed应用本身的许可而直接推断某个crate的许可。

有四项需要明确落实：

- `FeedLayout`不是虚拟化的文件网格。新项目要自己建立按可见行取数据的网格，分组列表也必须虚拟化。
- Material→Kit主题桥只映射部分通用角色，文件表格的hover、active、stripe等需应用明确映射。
- 0.3.0字体投射存在固定字体路径，自定义字体必须验证所有真实Material输入控件；若缺公开hook，维护一个范围明确的字体覆盖补丁，并固定来源与diff。
- 库的COVERAGE自述尚无组件达到其完整production标准，AT真机验收、视觉对照和性能预算未齐。这说明新应用必须自己提供这些证据，并不等于组件没有实现或不能采用。

同一份COVERAGE仍写“不能发布crates.io”，而0.3.0已经有实际发布记录；README也留有旧pre-release版本文字。**版本与依赖以发布包manifest和registry为准，成熟度说明按具体内容判断，不能整份文档照抄。**

动态色首版明确支持“用户选择seed→HCT方案→light/dark/contrast”；壁纸提取seed不是0.3.0已完成能力。可在后续增强里加入量化取色，首版不能把它显示为已启用。

## 4. 性能能改善什么

当前Tauri在macOS使用系统WKWebView，并非随包内置Chromium的Electron。因此不能用“去掉整套Chromium”估算内存或体积收益。GPUI可以减少React/DOM布局、JS到Rust交互及WebView相关成本，但浏览器本来就会GPU合成，使用GPU本身不是性能证明。

| 链路 | 迁移带来的机会 | 仍须完成的工作 |
|---|---|---|
| 列表/网格绘制 | 可见元素渲染、Rust模型直连UI | 三视图都虚拟化，避免每帧全量sort/map |
| 输入/选择/多窗口 | 状态变更范围更可控 | 焦点路由、批量通知、共享业务服务 |
| 内存 | 减少WebView相关对象和跨语言复制 | 缩略图GPU纹理预算、后台tab缓存上限 |
| 目录进入 | 分批扫描与显示 | 文件metadata仍要I/O，慢磁盘仍慢 |
| SFTP/FTP/WebDAV | UI不被阻塞 | 握手、网络、会话复用、超时不因UI框架改变 |
| 图片/PDF/视频 | 使用按尺寸生成的缩略图 | 解码/生成并发、缓存淘汰、旧任务取消 |
| 空闲耗电 | 无任务时不持续重绘 | 不能让波纹/进度动画/监听轮询一直运行 |

收益取决于瓶颈比例。例如总等待中只有20%属于UI，即使该部分快5倍，总体也只有 `1/(0.8+0.2/5)≈1.19` 倍；这是说明性的计算，不是本项目测量结果。

旧 `docs/PERF_PLAN.md` 的“虚拟化关闭、目录同步、N+1”已经部分失效。当前普通列表80项起虚拟化；`list_directory`已spawn_blocking、取消旧扫描且去掉child_count N+1。仍可从源码确认网格/分组全量渲染、原文件媒体URL、active目录signature轮询。验证标准见[07](07-verification.md)。

## 5. 底层能力与实际缺口

按Fast0.1.19发布源码：有窗口/菜单/文本/输入法/AccessKit/图片和native view通路；macOS可以发起Files拖出。外部应用拖出操作mask为Copy，完整跨窗copy/move协商需要应用处理。文件剪贴板的ExternalPaths写入分支为空，必须补NSPasteboard文件URL写入；它不是一项可直接宣称“已支持”的完整Finder工作流。

PDFView/AVPlayerView可通过macOS NSView承载路线接入，原生view是unsafe和主线程/lifetime边界，不是通用跨平台HTML容器。原项目iframe预览也受实际WebView和CSP条件影响，源码有入口不能当已验收能力。

新项目拟以macOS12为最低产品基线，但Fast tag的deployment配置与pre快照不同；库配置不证明整包最低系统。必须检查所有Mach-O依赖并在目标系统启动，Intel与ARM分别验收。

## 6. 排除的方案

| 方案 | 不采用的原因 |
|---|---|
| 只给现有Tauri换Material主题 | 不满足用户独立GPUI项目的方向 |
| 把整套React放进GPUI内嵌WebView | 仍保留主要渲染/状态成本，增加两个UI系统的生命周期 |
| 从零手绘所有Material控件 | 放弃指定组件库，输入/焦点/无障碍工作量更大 |
| 新旧项目共享运行时业务crate | 会迫使老项目参与改造，违背保留旧项目的边界 |
| 先实现所有原计划的增强功能 | 远程写、云同步、双窗格等会掩盖迁移验收与扩大工作量 |
| 直接复制旧代码并保留其缺陷 | 旧路径字符串、错误undo对象、ZIP提交等问题应在新owner内修正 |

## 7. 预期工作量与验证顺序

按一名熟悉Rust桌面开发的全职工程师估计：关键原型约1–2人周；可日用的本地浏览与基础操作约4–6人周累计；覆盖现有核心功能、系统集成和发行约12–20人周累计。复杂输入/原生view/依赖补丁可能延长。这里只给预算量级，不把人数相乘当成日历承诺；较弱模型需要任务级人工或强模型验收，不能保证凭文档无人监督处理所有原生问题。

最先验证大目录、中文IME、Finder互操作和真实预览。若这些不满足门槛，先修该具体能力或记录阻断，继续无依赖的core工作；不要在漂亮的设置页上投入数周后才发现主工作流不通。
