# 插件统一横向行与官方禁卸载 - Reflection

<spec-entry category="learning" keywords="plugins,rows,fixtures,lifecycle" date="2026-12-06" source="docs/evidence/plugin-platform/build27-ui.json；views/plugins/row.rs；ui_test/runner/material_plugins.rs">

共同行应只抽排版。保留四类各自的安装、权限、冲突和设置 owner，比建立统一插件管理状态层更小；同一真实 Window 场景可同时检查来源允许的动作与布局几何。用户禁止官方卸载后，旧的官方卸载 fixture 不能机械替换成禁用后仍期待“安装消失”；必须回到原消费合同，分别验证安装／参数保留、控件禁用和实际效果撤销。

四类 renderer、直接生命周期和重启恢复均已验证；默认 macOS build 27 打包与沿原 profile 重启完成。后续外部 AX／系统合成／真实 picker 仍由既有环境待办承接，Windows 维持暂停。本切片没有引入公开协议或持久状态分叉。

</spec-entry>

Method Pack output does not grant completion authority.
