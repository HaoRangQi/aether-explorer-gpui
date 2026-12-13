# 浅深配色绑定与 50% 列表缩放复盘

实现收敛在 Settings 作为唯一持久 owner：主题方式只决定何时应用浅／深槽，不二次改写所选配色；完整快照维持基础、雅色与自定义配色的所见所得。默认前景按实际背景选择，避免槽名替代对比度判断。列表只将下限改为 50%，网格保持 50%、分栏保持 70%。

自动化覆盖白／黑默认、槽切换、雅色和自定义快照、旧配置迁移、本地定时与跨午夜、Workbench 往返、重启、真实窗口渲染及三种视图缩放几何。首轮缩放场景的失败来自测试没有全选预填文本；修正夹具而非产品输入路由后，完整场景通过。

build 60 已在 `dist/` 生成并完成结构验证，旧 ZIP 移入废纸篓，debug 构建缓存清理。Screen Locked 期间只对隔离 profile 启动并读取截图；真实用户进程、profile 和设置未触动。剩余动作仅是解锁后将真实 profile 的 build 59 进程安全切换到 build 60 并检查实际设置页。正式发行仍需产品签名／公证／更新源凭据，ad-hoc 预览包不替代正式发行。

build60 后续收尾新增了官方雅色升级回归：隔离 runner 将 `official.chinese-elegance` 从旧版 `1.0.0` 更新至 `1.1.0`，并确认保持启用与 `star-sage` 选择；7 项报告及 runner 窗口截图已归档。release all-features 回归主 GPUI 目标为 326 项通过，结果和原始日志分别列在 `docs/evidence/plugin-platform/build60-delivery.json` 与 `build60-tests-release.log`。

状态结论按证据边界分开：绑定、对比度、列表 50%、非活动样式和隔离 fixture 的版本升级已有代码／自动证据；真实 profile 的 build59→build60 迁移以及该用户数据下的设置页复查仍被 `screen_locked` 阻塞。解锁后需先正常退出旧实例，再启动 build60 验证；本轮没有并行打开或修改真实 profile。
