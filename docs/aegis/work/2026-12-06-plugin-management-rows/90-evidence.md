# 插件统一横向行与官方禁卸载 - Evidence

<spec-entry category="quality" keywords="plugins,rows,official,lifecycle,build27" date="2026-12-06" source="crates/aether-gpui/src/views/plugins/row.rs；docs/evidence/plugin-platform/build27-checks.json；build27-ui.json；build27-macos-package.json；build27-package-startup.json">

## 实际结果

四类插件已使用同一个横向条目：图标、名称／说明／状态、右侧紧凑动作。官方来源使用原 `bundled`／`PluginSource::Official`，已安装官方包只提供启用／禁用；第三方保留卸载。侧栏仍可单独选择配置，代码插件仍经过权限审阅、禁用撤权、明确冲突、回退和原贡献配置。主题小卡片集中在外观页，管理页不再重复整个色卡库。

默认 release 已打包为 build 27；ZIP 为 `dist/Aether Explorer GPUI-plugins-build27.zip`，50,241,251 字节。arm64、ad-hoc deep-strict 签名、helper JIT entitlement、8 个代码包、传统／撞色各 12 款及 2 个材质 JSON、ZIP CRC／普通文件内容比对通过。

通过 LaunchServices 沿原隔离 preview profile 两次独立启动。2026-12-06 23:02:48 +08:00，第二次 PID 为 31174，schema 7、DB integrity `ok`、revision 8 和完整设置不变，首帧及原生窗口完成，空闲无 helper 子进程。

## 检查与反例

- 原真实 Window RED：`/tmp/aether-build27-rows-red.json`，`official plugin exposes uninstall: plugin-uninstall:aether.sidebar-customizer`。
- `cargo test --locked -p aether-gpui --lib --message-format=json`：260 passed，0 failed；默认 features。
- `cargo clippy --locked -p aether-gpui --features ui-profiler --lib --message-format=json -- -D warnings`：exit 0，无诊断；`cargo fmt --all --check`、`git diff --check`：exit 0。
- 10 个实际 Window 场景、50 个 markers 全部通过：共享行 3、侧栏 8＋reload 1、主题 12＋reload 1、材质 8＋reload 1、八官方功能 6、仓库外压缩替代 9＋reload 1。报告和完整 marker 列表见 `docs/evidence/plugin-platform/build27-ui.json`。
- 共享行场景实际安装四类官方包，验证均无卸载；实际导入和卸载第三方侧栏。主题／材质／功能／压缩既有场景继续实际覆盖对应本地生命周期。1200×800 浅色和 900×650 深色验证文字／动作不交叠、行高小于 155 dp；截图已查看。
- 材质旧 fixture 曾错误期待“禁用后移除安装控件”；读回实际安装与消费合同后，改为验证官方安装保留、来源控件禁用不可更改偏好、效果与资源撤销。生产行为未为测试改变。压缩首轮缺少必需外部包环境；读回原开发证据，复用现存三包并设置 `AETHER_ARCHIVE_EXTERNAL_PACKAGES` 后完整通过。
- 现存 build 26 的前序 Core／平台／签名 helper 证据仍解释其原范围；本切片没有把它们算成本轮重新运行。

## 边界与退役

架构对齐：共用 `row.rs` 仅拥有布局，各 Registry、Settings CAS、权限和实际效果 owner 不变；没有存储迁移或 API 变更。退役四类重复布局、管理页重复色卡和官方卸载入口；公开 Registry 卸载 API 保留，继续服务恢复、管理和测试工具。本地卸载没有退役。

ADR action 为 skip：这是可逆的管理 UI 和布局调整，没有新的 canonical owner、格式、协议或兼容分支。公开指南和当前交付状态已同步，原插件平台／归档 ADR 继续解释数据与执行边界。

复杂度：`packages.rs` 为 229 行、`themes.rs` 292 行、`materials.rs` 144 行、`runtime.rs` 689 行、共同行 66 行；本切片没有新增 800 行以上 owner。runtime 保留较长的原权限操作渲染块，应继续监控；没有为统一样式再建 Registry 或适配层。

外部 AX、系统合成观察和真实 picker 未新增通过证据；内部截图不替代它们。Windows 全部继续暂停。当前源码增量尚未提交，不将包的 build number 冒充 Git commit。产物清理见 `docs/evidence/plugin-platform/artifact-cleanup-build27.json`，只删除经成功图判定过期的普通文件，保留当前／在用产物及目录结构。

清理实际移除 6,670 个过期普通文件，`target` 的 `du` 占用由 17,821,308 KiB 降到 11,882,392 KiB，约回收 5.66 GiB；5,119 个当前文件与 7,425 个目录保留。新版包和独立重启验证后，仅删除已核对版本号的旧 build 26 ZIP，`dist` 保留当前 app 和 build 27 ZIP。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build28-delivery
- Type: verification
- Source: docs/evidence/plugin-platform/build28-checks.json；build28-ui.json；build28-macos-package.json；build28-user-startup.json；artifact-cleanup-build28.json
- Summary: 本连续任务已统一交付默认macOS build28；详细命令、范围、截图、原始证据及外部权限依赖见工具栏90-evidence.md
- Verifier: root 2026-12-07：直接读回报告、执行签名helper和独立启动、最终GPUI测试与清理
