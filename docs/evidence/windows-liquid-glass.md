# Windows 分支液态玻璃移植与研究保全验收

<spec-entry category="quality" keywords="windows,liquid-glass,archive,verification" date="2026-12-05" source="HaoRangQi/Windows@69390c7；HaoRangQi/lgp@28126b5；本轮命令与真实窗口探针">

本记录属于当前 Windows 分支。源 [历史实施证据](liquid-glass.md)保留其当时结论，不作为 Windows 原生桌面通过依据。移植方案见[计划](../aegis/plans/2026-12-05-windows-liquid-glass.md)，原始成果入口见[归档说明](../research/liquid-glass/archive/README.md)。

## 已实现的效果与设置

应用壁纸折射已接入侧边栏、工具栏和活动标签，正文保持实体材质。根背景与 lens 共用同一受限 PNG 和底布，折射范围、色散、圆角及最终前景对比度沿用源算法；所有文件操作与平台调用保持现有 owner。Windows 默认选择 wallpaper 来源；native 显示不支持，不以 Acrylic 代替。功能默认关闭。

“设置 → 外观 → 表面材质”提供开关、来源、折射范围和表面不透明度。范围 0–100，默认 60；不透明度 100% 最不透明，与既有配置语义一致。减少透明度或高对比度优先触发实体回退；无壁纸、读取失败、超预算与可读性不足均有说明。

## 研究与原始实现保全

源 `f3848ef..28126b5` 的全部 108 个变更文件已登记：25 个按当前架构适配，63 个研究/参考/实验/过程附件逐字节按原路径保留，2 个共享索引合并，18 个未直接接入的原始实现文件完整存入 bundle。所有 7 个源提交及每个文件的原版也在 bundle 中。

[独立恢复报告](windows-liquid-glass/archive-check.json)由 `python3 -B scripts/check_liquid_glass_archive.py` 产生：临时 bare 仓库只获取共同基线，再从 bundle 恢复源版本；7 个提交、108 项差异和 63 个原始附件均核对通过。不需要访问原会话、源工作区或源分支。源分支本轮未删除。

## 本轮验证

| 检查 | 结果与范围 |
| --- | --- |
| Settings integration | 7 项通过；缺 API 的 RED 后实现 GREEN，覆盖缺字段、默认值、整数边界、非法值和持久化 |
| `cargo test --workspace --features ui-profiler --locked --quiet` | exit 0；59 个 test suites，505 passed，0 failed，4 ignored；宿主 macOS |
| `cargo clippy --workspace --all-targets --features ui-profiler --locked --quiet -- -D warnings` | exit 0 |
| 可视验收 feature Clippy | `cargo clippy -p aether-gpui --all-targets --features visual-test,ui-profiler --locked --quiet -- -D warnings`，exit 0 |
| Windows 全目标 Clippy | `cargo xwin clippy --workspace --exclude aether-platform-macos --all-targets --features ui-profiler --target x86_64-pc-windows-msvc --locked --quiet -- -D warnings`，exit 0 |
| Windows 交叉构建 | `cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked --quiet`，exit 0；生成 PE32+ x86-64 debug exe |
| 独立参考算法 | `rustc --edition 2024 --test docs/research/liquid-glass/optics_reference.rs` 后执行，23 passed，0 failed |
| 研究归档恢复 | exit 0；见上方恢复报告 |
| Python 脚本回归 | 27 项中 21 passed、6 个 Windows PowerShell 行为用例因宿主条件 skipped |
| 真实宿主窗口 | [最新场景报告](windows-liquid-glass/report.json)：exit 0，passed=true，12,578 ms，7 个专属完成 marker；包含标签分离与真实关闭资源归零 |

真实窗口使用隔离的 `AETHER_GPUI_DATA_DIR` 与 `AETHER_UI_SCENARIO=liquid-glass-port`。通过平台 `on_next_frame` 等待，不模拟纹理退休帧。输入由生产事件与快捷键派发，截图由 `Window::render_to_image()` 读取实际 GPUI scene，不能证明 Windows DirectX 或 AppKit 原生合成。

验收检查三表面真实纹理与 34 px 活动标签、每个前景区域最低对比度 4.5、来源互斥、部分上传失败的整组回收、range 0/100、浅深主题、窗口 resize、静止不重算、侧栏切换、路径输入、来源控件、关闭及图像失败回退。

主代理实际查看了浅色、深色、设置和分离窗口的 scene。最新设置图状态为“壁纸折射已启用”，无错误条；正文保持不透明，网格只在背景和导航材质中可见，工具栏圆角和活动标签前景清楚。代表图片：[浅色](windows-liquid-glass/glass-light.png)、[深色](windows-liquid-glass/glass-dark.png)、[范围 0](windows-liquid-glass/glass-range-0.png)、[范围 100](windows-liquid-glass/glass-range-100.png)、[设置](windows-liquid-glass/glass-settings.png)、[分离窗口](windows-liquid-glass/glass-detached.png)、[关闭](windows-liquid-glass/glass-off.png)。[输入壁纸](windows-liquid-glass/wallpaper-grid.png)用于复现。

[完整运行日志](windows-liquid-glass/ui-run.log)与[CPU 样本](windows-liquid-glass/measurements.json)保留 14 次工作记录，queue 最大 0 ms、run 最大 114 ms；一次 Cancelled 是几何或设置变更的预期代淘汰，没有 Deadline 失败。日志回到 UI 的 elapsed_ms 包含主线程回调延迟，不能把 CPU run_ms 当端到端响应延迟。

## 实测发现与修正

- [首次普通未优化 debug](windows-liquid-glass/initial-debug-run.log)在背景合成阶段触发 250 ms 软截止，工作耗时 255 ms，正确回退；没有提高截止来掩盖失败。只给应用包 dev profile 设置 opt-level=2 后，同类完整三表面工作约 55–62 ms，最新运行全部 CPU 样本最大 114 ms。依赖包没有统一重新优化。
- 原生 resize 是异步事件，最初测试在新几何进入之前读取了上一帧 Visible 状态。探针现在先等原生 viewport 到达，再确认提交键和实际 frame 几何匹配。
- Window 状态在停用时保留固定 64 KiB 账本开销，源合同并不要求停用就销毁整个 GlassState。验收要求所有图像/缓存预留和 GPU 字节归零，只保留固定开销；窗口实体释放时 `close()` 连固定开销一起释放。
- 壁纸加载失败现在明确标记 ImageFailed，避免永久停在 Loading。系统策略进入 native revision，偏好变更不会命中旧缓存；Windows 高对比度 SPI 读取失败时保守禁用透明。
- 标签分离场景最初用两个窗口的普通设置写入模拟关闭，触发既有 CAS 冲突，截图暴露错误条。最终探针先等设置保存，再直接 remove_window；观察到关闭窗口 CPU 账本（含固定开销）和 GPU 字节/纹理全部归零，created=removed，且后续来源设置无产品错误。没有改写既有设置并发保护。

## 未覆盖与继续条件

按用户只保留最新编译产物的要求，所有检查结束后执行 `cargo clean --locked --target-dir target`，实际删除 23,156 个文件、15.2 GiB。先保存并恢复两平台最新验证二进制后，target 从 16,099,592 KiB 降为 387,460 KiB，仅保留 `target/debug/aether-gpui`（宿主 arm64、含 visual-test）和 `target/x86_64-pc-windows-msvc/debug/aether-gpui.exe`（Windows x86-64 debug）。研究资产、原始 bundle 和版本化证据均未作为编译缓存清理。

Windows 编译与链接已经完成，但本机没有执行 Windows 原生桌面场景。DirectX 实际像素、GPU 驻留、混合 DPI、多屏移动、系统高对比度切换和输入法硬件交互须在 Windows 桌面验收。最新 debug exe 是交叉编译验证产物，不是独立分发的 release 包。

源 T07 的原生可见性/恢复和 T08–T11 未完成门槛原样保留；未接入的 AppKit owner 重写可从 bundle 恢复。原先暂停的 Windows 审查与 AI HTTP fixture 原生 CI WouldBlock 修复仍暂停，本次没有把它们计作玻璃功能已修复。

## 架构与复杂度检查

架构对齐现有平台隔离 ADR：系统服务仍经门面，CPU Work、UI GlassState 与 TextureGroup 分工唯一；Settings 仍是唯一持久偏好；旧壁纸绘制仅在壁纸玻璃模式下互斥，没有第二套文件操作或窗口 owner。当前架构已记录[决定](../aegis/adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md)并同步 DESIGN。

optics（1,843 行）、pipeline（1,469 行）、state/mod（1,224 行）和 backdrop（810 行）随源单测迁入，均超过 800 行；大量篇幅为单元测试。本轮不重写已验证算法或拆散缓存/账本合同，新增 native 适配和设置 UI 独立成文件。复杂度增加有功能与测试保留的明确理由，建议 monitor；后续继续扩大这些模块时再按纯算法、状态和测试边界拆分。

退役边界：没有整体合并或切换 renderer；生产保留原 native owner，源重写只作研究归档。旧壁纸叠加由模式门控互斥，不删除关闭状态的既有路径。将来替换原生 owner 或需要任意 UI 背景折射时，重新建立对应原生与 renderer 验收。

</spec-entry>
