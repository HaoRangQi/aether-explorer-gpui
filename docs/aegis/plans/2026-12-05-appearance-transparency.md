<spec-entry category="arch" keywords="appearance,opacity,glass,rgba" date="2026-12-05" source="用户两张截图与追加要求；crates/aether-gpui/src/views/settings/colors.rs；crates/aether-gpui/src/views/appearance.rs；crates/aether-gpui/src/views/glass/integration.rs">

Goal：0% 表面不透明度去掉应用强制添加的底色；15 项高级颜色均支持 0–100% 不透明度，背景提供实体、透明玻璃和全透明快捷选择，文件区能透出背景。
Architecture：继续由 Settings 保存颜色，使用兼容的 #RRGGBB / #RRGGBBAA；主题解析器保留 alpha；所有背景共用现有原生或壁纸玻璃底层，不新增光学执行器或持久化 owner。
Tech Stack：Rust、GPUI ColorPickerState 的现有 alpha slider、Material 控件、AppKit NSGlassEffectView。
Baseline/Authority Refs：7ebf67b；DESIGN.md；已有颜色、数值滑块、palette 批量保存、玻璃接线四类模式；本机 SDK 的 NSGlassEffectViewStyleClear。
Compatibility Boundary：旧六位颜色、强调色 seed、调色板、导入导出和恢复主题保持兼容；全局不透明度方向不变；系统降低透明度/高对比度继续使用实体材质；Windows 旧审查和 CI fixture 保持暂停。
Verification：设置真实存储和导入导出回归、主题 alpha、玻璃 0/100 边界、真实窗口颜色控件/文件区/恢复主题路径；宿主 workspace tests/Clippy/fmt 和 Windows 交叉检查。

## 根因与编辑边界

RGB-only 校验、解析及 picker 提交会丢弃 alpha；原生玻璃固定 Regular；壁纸 grade 强制最低 8%/12% 着色；文件面板、列表行及壁纸 reading background 重复覆盖同一个底色。CanonicalOwner 为 Settings、theme 和现有 root/玻璃合成层。PatchShape 为生产者与消费者一并修复，不在单个截图场景加例外。

Pre-Edit Complexity：settings.rs 已 922 行，只修改颜色校验，回归独立成文件。新增解析/材质策略放 theme 小模块；colors.rs 复用四个现有滑块，预设小组件按职责拆分。root 和玻璃模块仅调整既有绘制顺序与颜色，不扩张固定光学槽位。

## 执行与验收

1. 新增 `aether-core/tests/appearance_transparency.rs`，覆盖全部颜色 alpha、0/100、非法输入、强调色旧合同、Store/公开导出/导入及配色库；运行 `cargo test -p aether-core --test appearance_transparency --locked` 取得 RED，再修改校验并取得 GREEN。
2. 为主题与玻璃写 alpha/零着色回归，运行 `cargo test -p aether-gpui --lib --features ui-profiler --locked transparency` 取得 RED。加入 RGBA 解析、保留主题 alpha、移除固定最小着色，原生使用 Clear。保留系统辅助功能的实体覆盖。
3. 高级颜色加入第四条不透明度滑块；所有背景使用同一组“实体 / 透明玻璃 / 全透明”入口。预设复用 preference_batch，恢复仍设 null。单层绘制文件面板，普通列表行不再重复盖底；交替行与列头跟随面板 alpha。
4. 加入真实窗口场景，通过可见设置入口改变 alpha、HSL 后 alpha 保留、保存回读、文件区透明和恢复主题。检查实际截图和原生窗口；针对同一候选执行 workspace tests、两平台 Clippy/Windows build、fmt 与文档检查。
5. 同步 DESIGN 和证据，精确提交本任务文件且不 push；只保留最新宿主与 Windows 验证二进制，重启预览供用户体验。

Repair Track：改正透明度从保存到实际绘制的完整合同；不再将 0% 转成强制着色。Retirement Track：删除 RGB-only 高级颜色路径、Regular 原生样式和多层文件背景覆盖；保持强调色为不透明 seed。壁纸玻璃仍沿用同源背景、预算及可读性策略，Windows runtime 待目标环境。

</spec-entry>
