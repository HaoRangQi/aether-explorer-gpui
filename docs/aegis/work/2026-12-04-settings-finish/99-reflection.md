<spec-entry category="learning" keywords="AI,GPUI,scroll,settings,continuation" date="2026-12-04" source="crates/aether-gpui/src/views/ai_settings/content.rs;crates/aether-gpui/src/ui_test/runner/ai_settings.rs;docs/evidence/ui-feedback.md">

# 本轮取舍

AI 的难点是确认后的持久化和恢复。把四字段计划、SQLite 原子记录和资源准备分开后，能复用已有设置验证、主题应用和迁移备份，不必先改造全部手动保存。旧提案中未实施的全局日志、自动清理和启动 staging 清理已移除，文档只描述当前行为。

真实截图仍会发现自动行为测试遗漏的缺陷：空白输入标签重叠、嵌套 flex 把图片压成 0px，以及空收藏禁用 AI 入口。窄窗验收现在实际滚动到最后图片并核对按钮位置；开发包继续做真实窗口查看，不能仅凭打开进程就结束。

旧 keymap 和 Help 分支已删除；新增 owner 按职责拆分。后续扩大 AI 字段范围时，需要对应的类型限制、保存副作用、撤回和资源恢复证据；不直接向模型开放整份 Settings。

复杂度建议为 monitor：共享 app 已缩小，设置根只增校验接线；测试注册超过 800 行，下一次增加场景时可拆注册目录。当前无需引入额外平台或并行 owner。

</spec-entry>
