# 插件统一横向行与官方禁卸载

<spec-entry category="quality" keywords="plugins,rows,official,lifecycle" date="2026-12-06" source="用户标注截图与全部统一样式、官方只能禁用要求；views/plugins/packages.rs；views/plugins/themes.rs；views/plugins/materials.rs；views/plugins/runtime.rs">

## 范围与接受条件

侧栏、主题、材质、功能插件共用截图中侧栏安装行的排版：24 dp 图标，名称与说明，右侧紧凑操作；安装后显示实际状态。官方安装前可安装，安装后只提供启用／禁用，不提供卸载。本地插件继续可启用／禁用和卸载。代码插件启用仍经权限审阅，禁用仍撤回授权。高级配置与贡献替代不删除；主题预览保留在外观页，插件页不再重复整个色卡库。

沿原 `bundled`／`PluginSource::Official` 判定安装来源，不通过 ID 前缀推断。只改变管理界面允许的操作，不改变公共 Registry／服务卸载接口、包文件格式、存储 schema、底层恢复和测试工具合同。官方身份不授予额外运行权限。保留用户运行中的 build 26 和数据，build 27 通过后替换。

## 路线与边界

TDD Route 为 strict，ArchitectureReviewRequired 为 true。已读四种原有 renderer、Settings CAS、CodePluginRegistry 与公开插件 ADR。重复四份样式会继续漂移，选择一个仅负责排版的 `views/plugins/row.rs`；各 renderer 仍拥有自己的操作，不新建通用插件 Registry。runtime.rs 已约 715 行，应删掉重复卡片而不是增加管理层。辅助信息和冲突控制保留在对应行后，不改变其 owner。

1. 在 `ui_test/runner/plugin_rows.rs` 增加真实 Window 场景：首次安装、来源识别、官方无卸载、第三方可卸载、统一宽窄布局。先在 build 26 runner 上观察 RED。
2. 提取共同横向行，迁移四个 renderer。按钮沿用原 probe 和监听器；侧栏保持可选择配置。主题选择回到外观页，官方无卸载按钮，本地卸载保留。
3. 更新 sidebar/theme/material/official/archive 旧场景：官方卸载断言改为禁用与安装记录保留，本地卸载路径继续覆盖；主题效果与保存恢复仍必须通过。
4. 定向 lib／Clippy／fmt、实际 GUI 与浅深宽窄截图；默认 release 打包 build 27，验证资源、签名、ZIP、原 profile 重启。按每用途最新图精确清理过期普通文件，保留目录和在用文件。

## 退役与证据

退役各类独立的大卡片／通栏操作和官方卸载入口；保留原执行、授权、参数和配置合同。没有数据迁移。证据使用 `/tmp/aether-build27-*`；实际 Window、包内签名 helper 和运行进程分别检查，不将外部 AX／系统合成权限视为通过。Windows 仍按用户暂停。

</spec-entry>
