# 打开方式悬停与应用图标 - Reflection

Goal status: satisfied。四项截图反馈已实现，正式build5已启动；设置revision90逐键一致。

## Root cause / Repair
原MaterialMenu仅有点击/键盘激活，图标未连接平台真实图像，CopyPaths分组靠后，20dp预留叠加内边距。MenuPopup桥接父/兄弟hover，应用层继续拥有来源状态和目录。额外RED证明同帧快速移动会被旧open快照过滤，现以最后指针目标通知当前状态owner。
DeeperCause: no。平台图像可提供，目录唯一性、动作ID与启动/剪贴板路径均不需替代；两处消费与两个入口均获原生覆盖。

## Verification / Risks
184项测试通过，0失败，1项既有终端原生fixture默认忽略。9项菜单、4项图标/窄窗、15项standard、19项polish共47项原生检查通过。Clippy -D warnings、fmt、限定diff和Agent Note格式/树均通过。浅深色、900×600和1200×800图标、按钮与截断实际截图已检查。
正常无visual-test构建已替换build4，旧bundle和数据库备份保留；进程10478的路径、完成启动及活动状态确认。包签名、ZIP CRC、解压后build5与签名均验证。已安装窗口未做AX读取，交互视觉证据来自隔离原生渲染。Confidence: B（原生Material路径为A，安装窗仅进程验收）。

## Retirement / Complexity Delta
删除两处独立应用枚举分支，集中load_open_with_applications；复制路径复用原动作，无新增动作、配置、数据格式、依赖或启动后备路径。原通用App符号只在OS不能提供图像时保留，已安装应用真实PNG与实际像素截图验证。
未新增超过800行的文件；既有operations.rs为832行，只增加级联打开通知；vendor menu.rs为2841行，新增内部悬停回调和窄轨道，未另设定位或键盘状态机。较长文件增长由其既有owner承担，图像缓存逻辑归VisualAssets，列表加载归open_with owner。Net entropy: increased-with-justification。治理建议：monitor既有菜单owner，不为本轮小修拆分公共组件。

## Architecture Alignment / Baseline Sync
Result: aligned。LaunchServices、平台AppKit对象、VisualAssets、MenuPopup与FileAction各守既有边界。硬逆转成本低，未新建架构ADR；amend既有打开方式Agent Note并同步DESIGN，保留原picker与默认关联约束。无架构漂移或退休待办。本记录只组织证据，不赋予完成权限。
