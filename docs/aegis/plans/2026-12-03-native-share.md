# 使用 macOS 的系统共享面板

选中一个或多个本地项目后，从工具栏「共享」或文件菜单打开 Finder 同款系统选择器。不做一份应用自己的服务列表；AppKit 按文件类型和本机设置决定显示什么。导入、复制到、移动到以及设置／扩展的 JSON 导出仍是原有操作。

## 实施与验收

1. 在 `ui_test/runner/native_share.rs` 从真实文件选区点击工具栏探针，先证实当前入口缺失。
2. 把 `Share` 加入 `views/file_actions.rs` 的共同动作目录，由工具栏、Material 和系统文件菜单复用。空选区或含非本地条目时不可用。按激活时选区冻结路径和对象身份；从背景线程检查是否仍可用，错误不改成部分共享。
3. 平台层 `aether-platform-macos::share` 把原始路径转换为文件 `NSURL`，利用主 run loop 在实际触发点附近呈现 `NSSharingServicePicker`。不在 AppKit 追踪期间持有 GPUI 状态借用。选择器关闭或选中服务后释放本次状态，不为宿主应用决定投递结果。
4. 在隔离窗口检查实际系统服务列表收到两份正确的文件 URL、取消与重新打开、空选区、文件菜单与普通工具栏。测试使用合成文件，不点击任何真实投递目标。

依赖原生菜单[主线程时序约定](../adr/implemented/bug-fix/2026-12-01-native-menu-reentrancy.md)，以及 `workspace::file_url` 的无损路径桥接。设置和数据库不变，不引入第三方服务。

## 实际验收与输入边界

2026-12-03，隔离 `native-share` 场景完整通过 4 项：空选区禁用、系统 delegate 收到两个准确文件 URL、取消后重新打开并释放上一 picker、原生文件菜单复用冻结选区。最终截图确认显示 macOS 提供的服务，未选择真实投递目标。

工具栏使用 AppKit 事件，选区准备使用 GPUI 输入，原生菜单选择经过真实 NSMenuItem target。取消必须由外部原生驱动对主窗口发送真实 Escape；测试轮询生产 `share_pending`，由实际 delegate 回调判断完成，不直接改变产品状态。先前的测试内 `picker.close()` 有时不触发及时关闭，已删除该路径。`native-share` 缺少 `AETHER_UI_SHARE_EXTERNAL=1` 时立即说明外部输入要求，避免留下等待无人取消的系统面板。

```sh
AETHER_GPUI_DATA_DIR=/absolute/isolated/profile \
AETHER_UI_SCENARIO=native-share AETHER_UI_SHARE_EXTERNAL=1 \
  /path/to/aether-gpui --ui-smoke /absolute/output/report.json
```

外部驱动依次观察 `ShareSheet.Popover`、等待服务列表呈现、对该测试进程的主窗口按 Escape，重复三次。最后以报告 `passed=true`、4 条 completed、`error=null` 验收；单次外部取消等待上限 60 秒。生产分享代码不含这个等待或测试状态。

本轮沿用已有原生时序决定，仅在 `DESIGN.md` 补充分享 owner 和完成语义；未引入需单独 ADR 的不可逆选择。原始报告、回归命令与结果见[收尾证据](../work/2026-12-03-remaining-wrapup/90-evidence.md)。
