# 远程目录可见性行为

<spec-entry category="arch" keywords="behavior,remote,visibility,permissions" date="2026-12-15" source="crates/aether-core/src/remote.rs:322；crates/aether-plugin-runtime/src/behavior.rs:17；crates/aether-plugin-protocol/tests/manifest_relations.rs:34">

将 SFTP、FTP、WebDAV 共用的目录筛选移交给 `remote.visibility.v1`。保留 API 0.4 材质 WIT 的 ABI；新增 API 0.6 行为组件，不为获取文件名而扩张所有旧插件的权限。参考原材质链、API 0.5 独立授权与 `RemoteService::list`，复用 Plan、Chain、Session、安装和撤销。ArchitectureReviewRequired: yes；TDD Route: strict。

1. 清单测试先证实旧实现不认识目标。仅允许 `remote.names.filter`；旧接口不能声明该行为。每批 ≤ 1024 个叶名、≤ 96 KiB UTF-8。IPC 检查形状、序号和输出长度。
2. 在 RemoteService 原过滤点接入可选策略。无组件沿用点文件规则；打开显示隐藏项及连接测试直接绕过。原协议、目录身份、同源检查、凭据和取消仍由 Core 负责。失败不提交半个目录，不转回内置规则。
3. 抽取行为链遍历，两个版本复用同一重载、代理、逆序返回、互斥和撤销规则。每次目录读取固定一条链；不创建第二个注册表。复用现有 5 秒远程总截止，单批上限 250 ms。
4. 独立 SDK、真实 helper 与 WebDAV 本地夹具验证多批、显示隐藏、禁用和撤销。审阅对话框使用宿主提供的数据范围说明。检查正常包、最小目录及仓库外构建。Windows 原生桌面和真实锁屏恢复独立记账。

</spec-entry>
