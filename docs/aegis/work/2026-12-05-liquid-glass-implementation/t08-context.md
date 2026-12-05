<spec-entry category="coding" keywords="liquid-glass,settings,broadcast,numeric" date="2026-12-05" source="docs/aegis/plans/2026-12-05-liquid-glass.md:T08;crates/aether-gpui/src/app.rs:707;crates/aether-gpui/src/views/ai_settings.rs:222">

# T08 执行交接

前置：T07 通过规格与独立质量审查并提交。本文件仅记录后续输入，不表示 T08 已执行。主方案 T08 和 4.1、4.2、5.3 是完整合同，默认关闭和原值语义必须保留。

## 完整任务

Files：`settings/appearance.rs`、`settings/numeric.rs`、`app.rs`、`i18n/en.tsv`、必要的原设置广播 owner 与 core/import/store 测试。不增加数据库 schema、第二 settings owner 或广播服务。

1. 保留总开关，新增“系统原生”“应用壁纸”来源选择。先在 `NumericSetting::for_key` 注册 `liquidGlassRange`（0–100、步长 1、默认 60、百分比），补 lookup/limits/交互测试，再使用 slider。native 下范围 slider 和 reset 均禁用，提示由系统控制；旧 slider 入口仍默认启用。
2. 不透明度继续沿用 `transparency`。值为 100 时提示降低后才可见折射，不自动改用户值。缺壁纸复用 choose-wallpaper 入口，不触发网络或权限请求。
3. UI 展示统一 decision 的有效来源和唯一原因，覆盖关闭、系统实色、不支持、准备中、图片不可用、预算回退与壁纸折射。错误沿 UiError 本地化，不泄露原始路径、凭据或调试堆栈。
4. 新字段接 set_setting、成功保存广播与 import reload，所有窗口独立失效；后台成像完成不写 revision。保存失败保持原机制。
5. 验证旧导出导入、新导出重载、坏枚举、缺字段、两个窗口修改、仅壁纸变更、AI 撤回未触及新增字段时保留手工玻璃设置。执行 core 与 GPUI glass 测试，并用真实控件场景确认来源、slider、reset、状态与持久化。

## 已读生产合同和必须守住的边界

- `app.rs::flush_settings` 捕获保存快照，保存期间允许本窗继续编辑并置 dirty。成功回调只更新当前 revision、应用 shortcuts、继续 flush。不能调用当前 `broadcast_ai_settings` 来传播手动保存，因为它会先 `accept_ai_settings(saved)` 整体替换本窗，丢掉保存期间的新值或 slider 草稿。
- 复用 `views/ai_settings.rs` 已有按 profile、entity、revision 遍历窗口的广播循环；必要时提取其中的传播部分。AI 的确认/撤回仍先接受已提交快照，手动保存只传播该次 saved，不回写已被本窗编辑的 values。
- `settings_edit_in_progress` 已覆盖 dirty、saving、数值/颜色等 drafts 和 Preference dialog。对外窗正在编辑时只保留最高 revision 的 pending；当前代码仅比较 other.settings.revision，必须用乱序通知测试区分 pending=较新后又收到较旧的情况。不可使 pending 倒退。
- `reconcile_settings_draft` 沿原冲突提示恢复最新已提交设置，不能绕过 Store CAS 或另造自动合并服务。真实两个窗口要验证 pending 与独立 assets/generation。
- numeric state/订阅跨重绘保留。新增 enabled 变体时，disabled 控件和 reset 都应真实拒绝交互，已有 callers 不增加前置条件；导入/重置继续同步唯一 Settings，拖动中不覆盖草稿。
- T07 的 `resolve_glass` 是有效状态唯一来源；来源控件只修改 requested intent，不能把类存在或请求值写成 applied。仅 WallpaperLens Visible 可显示壁纸折射已生效。

## 执行与交接

工作区 `/Users/macos/orca/workspaces/aether-explorer-gpui/lgp`、分支 `HaoRangQi/lgp`；唯一 `target/`。新 owner 接手前读取最新检查点、T07 最终交接、相关完整 owner 和原测试。先列最小原子顺序和 strict RED，再执行。三种相似模式可复用来源按钮、numeric 控件和已提交 AI 广播。

实现 owner 独占源码、Cargo 与隔离 GUI，主代理维护整合 docs。你不是唯一协作者，保留其他改动。仅使用 `/tmp/aether-liquid-glass-profile` 与 `/tmp/aether-liquid-glass-proof`，不操作日常 PID 15525、真实 profile、vendor/registry；不 fork、不 push/发布。构建中禁止清理，后续删除过期产物前必须重新核对并列精确清单。

停写交接时提供实际命令/退出码/关键输出、定向 RED/GREEN、原生 JSON/截图、变更文件与未决项。主代理规格审查、独立质量审查闭环后才提交并进入 T09。

</spec-entry>
