# 完成独立GPUI文件工作台 - Checkpoint

## 当前接续状态（2026-12-01）

- Task ID: 2026-11-27-gpui-completion
- Current todo: 整体迁移覆盖与安全、系统输入、外部集成及发行验收仍未关闭
- Active slice: acceptance_pending
- Blocked on: 相应外部端点、权限、显示环境及发行凭据按事项具备后验收
- Next step: 先读[STATUS](../../../STATUS.md)和功能覆盖表，对照当前代码复核历史缺口。不要继续下文已完成的UI施工，也不要把历史安全行号当成当前结论。
- 已交付切片：本地预览0.1.0 build 8，含既有UI、整窗非标签区落点修复及双多标签窗口的单页起拖边界修复，见[当前证据](../../../evidence/single-tab-verification.json)。本检查点不将产品整体标为完成。

## 历史过程（2026-11-27—30）

以下PID、授权、分工和下一步仅记录当时状态，不作为当前操作指令。

- Task ID: 2026-11-27-gpui-completion
- Current todo: 文件操作安全残留修复；AI共享任务与明确provider；远程管理器；metadata/diagnostics消费者；完整UI与release验收
- Active slice: 已落实设置导航左对齐与新应用图标，重建并启动最新原生预览，窗口留在设置页
- Blocked on: 外部模型CLI未认证，真实外部安全复核仍未完成
- Next step: 保持最新PID53441预览窗口；整体下一步仍为两个核心P1修复和未完成功能，后续构建不得覆盖或关闭用户操作

## 22:37检查点（历史）

- 当前窗口：PID 40298，运行 `dist/Aether Explorer GPUI.app/Contents/MacOS/aether-gpui`，隔离配置 `/tmp/aether-gpui-user-preview-20261127`，无capture、无自动退出。CUA已实际读取AX与截图，文件列表正常显示；不关闭用户窗口。
- 已完成：清理原target 24.8GiB、10个旧fixture目录；最新开发包签名验证并启动后再清理5.1GiB编译产物。target已不存在，dist仅最新244MiB app。脚本每轮前后清理；先验证候选bundle，再替换旧bundle；签名失败保留旧app并清理部分输出。macOS Bash夹具验证debug/release、失败保留与退出状态。
- 远程核心：`test_draft`无持久化测试Keep/Set/Clear；Agent仅SFTP且不读Keychain；16个凭据/协议/SSH主机key相关测试通过。初始4个行为失败已记录。
- 编译恢复：未完成的RemoteEditor引用导致首轮编译失败。已移除悬空引用，恢复现有远程表单入口；新完整远程管理器尚未实现，不能标完成。state/remotes.rs保留为后续草稿状态机。
- 既有a11y真实GREEN：`ui-crash-green.json`记录12场景通过。新预览由当前源码构建；未在用户窗口运行自动runner。
- 安全复核仍有两个P1：staging路径交Finder Trash可被可写祖先替换；AI dir:N未携带批准时的目录identity。报告 `docs/evidence/core-security-rereview.md`，root接修。
- AI界面仍需修：共享录制任务与明确active provider；完整runner新增AI场景尚未执行。媒体与诊断原生服务已落但消费者尚缺。
- 证据：`preview-restart-build.log`、`remote-draft-red.log`、`remote-draft-green.log`、`build-cleanup.log`、`build-retention-check.log`、`user-preview-bundle.log`。本次重启刷新了`user-preview.log`；历史闪退保留在`ui-crash-red.log`及系统IPS。
- 状态：本地预览已交用户看效果，整体应用仍在实现/验收；外部模型review与完整功能验收未通过。

## 23:40恢复与预览检查点

- 恢复时旧PID40298已经不存在；未发送kill或quit。上次设置左对齐与新图标仅有讨论，源码尚未落实。
- 已落实：设置导航244dp固定宽、48dp等宽行、12dp padding/gap、20dp固定图标槽和左对齐标签，完整辅助功能名称保留；新薄荷青/鸢尾紫折页A图标由可复现Swift矢量源生成十个ICNS尺寸。
- `scripts/build-app.sh --debug`成功，编译3m17s；签名验证后替换bundle，清理4.2GiB构建输出，target已不存在。最终bundle签名二次验证退出0，包内图标与当前ICNS直接比较一致。
- 实际运行PID53441，沿用原隔离profile，无自动退出参数。CUA实际AX和截图确认设置页七项导航图标和文字分别左对齐、选中背景等宽。当前窗口留在设置页供用户查看。
- 本slice的预览要求完成；未操作文件或网络功能。英文运行时切换未执行，整体验收/安全审查和原有P1待办状态不变。
- Evidence: `docs/evidence/preview-alignment.md`、`preview-alignment-build.log`、`preview-alignment-runtime.log`、`preview-alignment-state.json`。
- DriftCheckDraft: continue；仅完成用户最后的视觉预览请求，无架构或数据契约变化。下一步尊重正在运行的用户预览。

## Checkpoint Update

- Current todo: 完成本批UI尾项与原生回归，保留整体安全待办边界
- Active slice: 标签显示标题、检查器AX名称、滚动条/分栏/快捷键/导航动效回归
- Completed todos:
- 第二UI候选已构建签名并重启PID15687，search clear与标签写入/菜单/缩略图已实际验证
- Evidence refs:
- docs/evidence/ui-polish-20261128.md
- Blocked on: none
- Next step: RED复现→修复→全回归/构建→最新bundle运行
