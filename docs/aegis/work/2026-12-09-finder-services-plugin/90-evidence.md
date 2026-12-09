# 访达服务插件 - Evidence

<spec-entry category="quality" keywords="finder,services,plugin,nsservices,settings,verification,build41" date="2026-12-09" source="docs/evidence/plugin-platform/build41-checks.json；docs/evidence/plugin-platform/build41-finder-services-ui.json；docs/evidence/plugin-platform/build41-finder-service-real.json；docs/evidence/plugin-platform/build41-user-startup.json">

官方插件 `official.finder-services` 已落地。按用户截图要求，入口位于“设置 → 系统 → 访达服务”，不再作为插件页里的独立“系统集成”块。页面内完成安装插件、启用/禁用插件与“加入访达服务”开关；开关安装/移除 `~/Library/Services/Aether Finder Services.service` 并刷新 `pbs`。

| 检查 | 结果与范围 |
| --- | --- |
| [GPUI 库](../../../evidence/plugin-platform/build41-gpui-green.log) | **278 passed、0 failed**；包含 Finder 注册表路径校验、收件箱解析与运行时打开去重。 |
| [Core](../../../evidence/plugin-platform/build41-core.log)／[平台](../../../evidence/plugin-platform/build41-platform.log) | Core 9 passed；平台 39 passed、1 ignored（原有忽略项）；服务包复制/移除与外来包保护测试通过。 |
| [Clippy](../../../evidence/plugin-platform/build41-clippy.log)／[fmt](../../../evidence/plugin-platform/build41-fmt.log) | `--all-targets --features visual-test,ui-profiler -D warnings` 与格式检查 exit 0。 |
| [真实 Window](../../../evidence/plugin-platform/build41-finder-services-ui.json) | 2 场景、5 markers：`finder-services` 覆盖安装并启用、开关安装并持久化、开关移除、禁用清理；`finder-link` 覆盖 `/tmp` 收件箱请求打开两个目录标签。 |
| [服务注册与调用](../../../evidence/plugin-platform/build41-finder-service-real.json) | `pbs -dump` 显示 `NSBundlePath=~/Library/Services/Aether Finder Services.service`、中文标题“在 Aether 中显示”、`public.item`/`public.file-url`；`NSPerformService` exit 0，helper 写入 `/tmp/aether-finder-inbox`。 |
| 运行中消费 | 最终 build41（PID **4782**）日志出现 `AETHER_FINDER_REQUEST /Users/macos/Downloads`，收件箱清空；Downloads 标签已存在，因此复用而不新开。 |
| [签名包](../../../evidence/plugin-platform/build41-macos-package.json) | `dist/Aether Explorer GPUI-plugins-build41.zip`，50,771,222 字节、502 项；ad-hoc deep strict 通过；主程序、helper 与服务 executable 均 arm64。 |
| [原 profile 启动](../../../evidence/plugin-platform/build41-user-startup.json) | 2026-12-09 18:48 启动 build41，PID 4782；Settings revision 183、豆芽绿 `#C7EDCC`、`mode=auto` 与 Registry／Workbench 保持。恢复包 `/tmp/aether-build40-before-build41.app`。 |

实现细节：服务包由 `scripts/build-app.sh` 用 `xcrun clang` 编译 helper、复制四语言 `ServicesMenu.strings` 并签名后嵌入 `Contents/Resources/FinderServices`。helper 只读取 pasteboard 文件 URL、写请求 JSON 并激活/启动 Aether；应用轮询 `/tmp/aether-finder-inbox`，限制 1 MiB、32 条路径，按父目录打开/复用标签页，最多 8 个目录。`NSServices` 菜单项由系统按类型和用户启停筛选，不做 Finder 全量菜单复制。

已处理的偏差：最初用 `aether://` URL scheme 回传，真实包中 `application:openURLs:` 未稳定触发；改为宿主内收件箱后，冷启动/运行中都由应用主动消费，真实服务调用已通过。URL scheme 与对应解析代码已退役。服务进程对 `~/Library/Application Support` 的写入被系统服务环境拒绝，因此收件箱固定在 `/tmp/aether-finder-inbox`。

Windows、外部 AX／系统合成／真实 picker 依赖保持原任务暂缓；Finder Sync、第三方原生服务包与 Finder 全量菜单复制不属于本轮。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build41-ui
- Type: verification
- Source: docs/evidence/plugin-platform/build41-finder-services-ui.json；docs/evidence/plugin-platform/build41-gpui-green.log
- Summary: 系统分区安装/启用/注入/移除/禁用四条状态链与 /tmp 收件箱多目录打开；2场景5markers，GPUI278
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build41-startup
- Type: verification
- Source: docs/evidence/plugin-platform/build41-macos-package.json；build41-user-startup.json；build41-finder-service-real.json
- Summary: build41签名ZIP 502项；pbs中文服务注册与NSPerformService通过；原profile PID4782、revision183保持
- Verifier: root

## Build 42 修正

- “还原初始设置…”移入“系统”分组（权限与诊断／访达服务／关于与更新／操作指南之后），不再固定在侧栏底部；设置维护场景 5 markers 通过。
- 真实服务端口名从 21 字符 `aether-finder-service` 缩短为 15 字符 `aetherfinder`。macOS 对 `NSPortName` 的长度限制会让超长端口在 `NSPerformService` 时挂起；缩短后 `wrote=1 performed=1`，运行中的 build42 收到 `AETHER_FINDER_REQUEST /Users/macos/Downloads`。
- build42 ZIP 50,773,117 字节、502 项；原 profile PID 37221，Settings/Registry/Workbench 保持；服务包保留安装。

## 还原入口最终位置

- 按用户明确要求，“还原初始设置…”已放入“设置 → 系统 → 权限与诊断”页面底部“初始设置”分组，不再出现在侧栏。
- 设置维护场景 5 markers 通过；build46 PID 46070 沿原 profile 启动，Settings/Registry/Workbench 保持。
- 服务安装/移除刷新改为先 `pbs -flush` 再 `-update`，避免重装后缓存仍指向旧服务。
