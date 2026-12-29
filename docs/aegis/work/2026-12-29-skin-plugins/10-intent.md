# 默认 UI 与第三方皮肤共用协议

<spec-entry category="arch" keywords="skins,plugins,appearance,layout" date="2026-12-29" source="76b13ff；crates/aether-core/src/skin_plugins.rs；用户要求默认 UI 同样插件化">

在 `plugin` 分支完成 Phase 5。用户查看首轮结果后明确：皮肤必须改变完整结构，主题只做颜色变化；当前交付原版与岚两套。原版保持原结构，岚按用户图实现全高品牌／山景／竖标签／真实目录树侧栏、底部工具，以及右侧独立标题／路径工具行和文件／详情分栏。两套共享原生文件与标签组件，不根据包 ID 分派渲染。皮肤不拥有文件业务状态或权限。

读取基线：`PRODUCT.md`、`DESIGN.md` 的标签与主题合同、`docs/aegis/plans/2026-12-28-plugin-boundaries.md`，以及 Core 皮肤注册表、GPUI 主题、导航、预览和插件安装路径。TDD Route：strict。ArchitectureReviewRequired：yes。

最新实施授权为“先做出来看看吧”，计划见 `docs/aegis/plans/2026-12-29-structural-skins.md`。验收两种真实骨架、主题优先且不改变结构、目录树展开／折叠／导航，以及外部原版副本、更新、重启、停用回退。目录、标签、勾选和后台任务在切换期间保持。浅深色与窄窗检查实际截图；最后启动新独立预览供用户查看，旧 PID 89067 保留。简约移入旧协议兼容夹具，不删除已安装数据。仅本地提交；不合并、推送、发布；Windows 暂缓。自动桌面验收仅独立隐藏内屏。

</spec-entry>
