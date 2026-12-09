# Shift 勾选范围修复意图

- 用户目标：截图中两个端点之间也应被 Shift 连选。
- 范围：三视图共用 file_checkbox，复用 Pane.selection；不改目录打开、文件操作或持久设置。
- 基线：README.md、DESIGN.md、文件操作交互 ADR、selection.rs、list.rs、directory_open.rs、shortcut_rules.rs、gpui-base Checkbox。
- 验收：真实鼠标范围与三视图、表头和双栏；测试/lint、签名包、原 profile 重启及远端保存。
- TDD Route：strict；ArchitectureReviewRequired：yes。
- 影响：修饰键进入已有选区 owner，无 schema、依赖、fallback 或新 owner。
- 计划：[实施计划](../../plans/2026-12-09-shift-selection.md)。
