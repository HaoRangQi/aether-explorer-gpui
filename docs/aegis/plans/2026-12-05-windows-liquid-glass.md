# Windows 分支液态玻璃移植

Goal：在 `HaoRangQi/Windows` 实现 `lgp` 的应用壁纸液态玻璃，补齐设置入口，并完整保全源分支的研究、实验和原始实现。
Architecture：共享 UI 持有每窗 GlassState，平台服务仍经 `aether-platform`；CPU 光学计算在后台，纹理上传和释放留在 UI 线程。
Tech Stack：Rust、GPUI Kit 0.11、image PNG、现有 Settings/Store。
Baseline/Authority Refs：用户本轮授权先梳理、再搬运改造、禁止直接合并；目标 `69390c7`；源 `28126b5`；Windows 平台隔离 ADR；源液态玻璃 T00–T11 方案。
Compatibility Boundary：保留 Windows 平台门面、审查修复、feature cfg、路径与文件操作；不修改 lgp 工作区，不移植 AppKit 原生 owner，不改关闭状态的布局和颜色。
Verification：Settings 兼容与持久化、光学/缓存/调度/资源生命周期单测、宿主 workspace test/Clippy/fmt、Windows all-targets feature check/Clippy；运行实际渲染探针。Windows 桌面、混合 DPI 和 GPU 实测单独记录。

<spec-entry category="arch" keywords="windows,liquid-glass,port,wallpaper,platform" date="2026-12-05" source="用户本轮移植要求；HaoRangQi/lgp@28126b5；docs/aegis/adr/implemented/architecture/2026-12-05-windows-platform-isolation.md">

## 梳理结果与选择

- 源分支相对共同基线包含 108 个文件、17,539 行新增；不仅是可移植代码，还包括 macOS 原生 owner、专用验收程序和历史证据。不得整体合并或整文件覆盖现有共享代码。
- 选择复用纯光学、PNG 背景、latest-only 调度、128 MiB 每窗 CPU 账本、成组纹理生命周期及三个导航表面的生产接线。平台缩略图引用改由现有门面提供。
- macOS NSGlassEffectView 的恢复/通知/故障注入原始实现完整保存在本分支的 Git bundle；生产继续使用已有 WindowEffects，仅增加高对比度策略读取。Windows 原生来源保持明确 unsupported，不用 Acrylic 冒充液态玻璃。
- Windows 的缺省来源为 wallpaper，macOS 保持 native；功能缺省关闭。已有 JSON 缺字段采用对应平台缺省值，非法显式字段仍拒绝。来源可选、范围 0–100、状态可解释。
- 保留已有 transparency 方向：数值越大遮盖越强。默认 100% 不自动更改用户颜色；通过范围和不透明度控件调整实际效果。

## 文件与所有权

- 新增 `views/glass/{optics,backdrop,pipeline,scheduler,memory,surface,integration,mod}.rs` 及 integration 的 foreground/topology tests；新增 `theme/glass.rs`。源单测随模块保留。
- Settings 仅追加来源、范围及校验/兼容访问器；测试独立放入 `aether-core/tests/liquid_glass_settings.rs`。
- 共享 `app.rs`、`views/mod.rs`、sidebar、toolbar、tabs 仅移植已核对的接线 hunk，不覆盖 Windows 改动。
- `views/appearance/native.rs` 在现有平台门面上适配 glass decision；高对比度和减少透明度必须使壁纸玻璃退回不透明材质。
- 设置控件复用现有 setting_switch/setting_choice/setting_slider 和 Settings 广播，不创建第二份偏好状态。

## 执行顺序与通过条件

1. 先加入 Settings 回归，运行 `cargo test -p aether-core --test liquid_glass_settings --locked` 确认缺失 API 的 RED；再接入设置及校验，取得 GREEN。
2. 通过 Git 对象读取冻结源，选择性新增 portable 模块、主题和现有 UI 的精确 patch；所有命名空间转向平台门面，保留 target cfg。
3. 适配 native decision、Windows 无障碍策略、来源/范围/状态 UI 和窗口生命周期；读取最终 diff 检查共享文件行为。
4. 运行新模块及 workspace 回归、Clippy/fmt 和 Windows xwin 全 target/feature 检查；原先暂停的 AI fixture CI 失败若仍存在，保留为既知外部验证阻塞，不混入本次修复。
5. 运行壁纸玻璃实际渲染探针，查看最终图像；记录可见性、裁剪、文字、关闭/失败回退。没有 Windows 桌面证据时如实保留该验收门槛。
6. 更新移植与验证记录，仅提交本任务文件；清理本轮临时构建缓存并只保留最新产物。
7. 原路径迁入 63 个研究、参考实现、计划、过程与证据文件；合并索引和证据 manifest。全部 108 个源变更文件逐项登记集成或归档去向，7 个源提交保存在增量 bundle 中。以只含共同基线的临时仓库验证恢复，再逐字节核对迁入的原始附件。

研究保全入口见 [lgp 完整归档](../../research/liquid-glass/archive/README.md)。本轮不删除源分支，不更改源会话；保留原始失败和未完成门槛，历史证据不升级为当前 Windows 实测。

## 复杂度、风险与回退

源 optics/pipeline/state 含大量单测，已超过 800 行；本轮保持原责任边界和测试，不把新责任挤入通用 manager。接线继续由 GlassUi、计算由 Work、纹理由 TextureGroup 唯一持有。

停用、窗口隐藏/释放、过期 generation、解码失败、超预算和可读性不足必须取消或退回既有不透明材质。只使用应用自身壁纸，不捕获桌面，不 fork GPUI。旧壁纸叠加仅在 wallpaper glass 关闭时运行，不能与新流水线同时绘制。

源分支 T07–T11 未全验收，源截图不能当作本分支证据。Windows 原生 CI 既知失败点为 AI HTTP fixture 的 WouldBlock；Windows GUI、多屏及 GPU 矩阵仍需目标桌面执行。

</spec-entry>
