<spec-entry category="arch" keywords="tags,palettes,settings,visibility" date="2026-12-08" source="用户追加颜色标签圆点及默认关闭更多配色；crates/aether-gpui/src/state/tags.rs；crates/aether-core/src/settings.rs">

目标：文件上的内置颜色标签显示对应色点；更多配色默认不出现在外观页，可从插件页重新打开。保留当前主题、自定义颜色、安装包和原配色分类。

实现：沿用 Store 标签投影及 TAG_COLORS，列表与 Miller 在文件名后显示色点，网格在图像边缘显示紧凑色点，首页最近文件复用标记。多色按已有七色顺序显示，自定义文字标签不伪造颜色。共用渲染函数，无新标签状态或磁盘读取。新增 Settings.showMorePalettes 布尔字段，默认 false，使用原验证、CAS、广播、导入导出及工作台安全键。插件页提供“显示更多配色”开关，外观及设置搜索共用条件；关闭不触及主题解析。

基线：现有首页标签色点、侧栏标签投影、列表名称单元格与网格卡片；wallpaperEnabled、enableGradient、useSystemContextMenu 使用相同设置开关链。源码基线 437752b，原 5 个 .DS_Store 不动。Windows、Finder Services、第二组参考图继续暂停。

TDD Route: strict。先验证默认关闭、旧 profile、错误类型、开关往返与主题保留；工作台导入导出和搜索不可跳到隐藏入口。通过后增加实际 Window 场景验证添加／移除标签、单色／多色／文字标签、三种视图、浅深色、窄网格、开关及重启。检查实际截图。

交付：运行相关 Core／GPUI 测试、Clippy、fmt、docs gate；生成新的 release macOS build 37，保留 build 36 恢复包，原 profile 重启，核对启动与设置保留。更新证据和工作状态，精确中文提交及正常 push。

</spec-entry>
