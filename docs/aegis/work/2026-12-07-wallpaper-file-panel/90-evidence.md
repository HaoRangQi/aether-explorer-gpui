# 文件区壁纸连续显示 - Evidence

最终 build 31 的默认 GPUI 库 **263 项通过、0 失败**；6 个实际 Window 场景共 **37 个 markers** 通过。全目标 visual-test／ui-profiler Clippy、fmt、默认 arm64 release、ad-hoc deep strict 签名和 ZIP 完整性通过。机器汇总见[build 31 checks](../../../evidence/plugin-platform/build31-checks.json)。前序 build 30 为 262 项、36 markers，最终统计不与其相加。

画面检查覆盖模糊 0 原图像素、50／100 渐增底色、回零恢复、普通壁纸浅深、列表／网格／Miller、零及半玻璃底色、显式 alpha 优先。实看用户当前壁纸的[模糊 0](../../../evidence/plugin-platform/build31-wallpaper-files.png)与[模糊 50](../../../evidence/plugin-platform/build31-wallpaper-files-blur50.png)，使用只读备份的隔离 profile；首次固定时刻 capture 早于异步图片加载，最终在缓存完成后获取。辅助功能用同一 Explorer 的有效颜色检查，真实系统偏好未改动。原生系统合成和外部 AX 未计通过。

[签名包双启动](../../../evidence/plugin-platform/build31-package-startup.json)与 7 项官方包内 helper 测试通过。2026-12-07 17:50 新版沿真实默认 profile 启动为 PID 67698，下载文件区打开，完整设置、代码插件和工作台记录不变。50,565,245 字节的 ZIP、当前应用和 build 30 恢复包保留；旧 build 29／30 ZIP 已退役。本轮未再次清空配置。

build 30 清理移除 1,577 个旧普通文件，回收 699,772,928 字节占用；build 31 最终审计无额外候选，保留 5,927 个当前文件及 7,495 个目录。库测试用 final-lib、UI 构建用 visual-final 的最新成功图；前期复用输出路径的失败混合日志不作为证据。前序完整工作区与广泛 helper 兼容证据仍归 build 29。

首轮回归中，测试注入的辅助功能策略被每帧系统策略刷新覆盖，因此改为直接检查面板解析结果；`wallpaper-panel` 按既有玻璃场景使用可见窗口，让真实 GlassState 执行。第一次 glass-port 在并行编译期间未取得完整活动标签槽；添加具体诊断后完整场景通过，未放宽生产预算或断言。

## EvidenceBundleDraft

- Artifact key: wallpaper-red
- Type: test
- Source: /tmp/aether-build30-wallpaper-panel-red.json
- Summary: 真实Window取样确认普通壁纸被不透明文件面板完全遮住；左右RGB均206,255,241。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: wallpaper-green
- Type: test
- Source: /tmp/aether-build30-wallpaper-panel.json
- Summary: 8 markers：浅深/三视图真实壁纸像素、显式RGBA、无壁纸恢复、系统策略、玻璃全局0/50/100与单次alpha通过；实际用户壁纸隔离截图已查看。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: blur-zero-red
- Type: test
- Source: docs/evidence/plugin-platform/build31-wallpaper-panel-red.json
- Summary: 模糊0原图225,70,35被固定混色为197,213,194；真实Window反例。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build31-green
- Type: test
- Source: docs/evidence/plugin-platform/build31-checks.json
- Summary: 263库测试、6Window场景37markers、Clippy/fmt、release签名ZIP、官方helper7及隔离双启动通过；真实profile启动build31。
- Verifier: root
