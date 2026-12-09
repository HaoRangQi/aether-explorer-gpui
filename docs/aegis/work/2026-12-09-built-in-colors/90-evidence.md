# 基础配色新增白黑豆芽绿 - Evidence

<spec-entry category="quality" keywords="theme,seeds,monochrome,compatibility,build40" date="2026-12-09" source="docs/evidence/plugin-platform/build40-checks.json；docs/evidence/plugin-platform/build40-ui.json；docs/evidence/plugin-platform/build40-user-startup.json">

基础配色现为 23 项，前三项依次为白色 `#FFFFFF`、黑色 `#000000`、豆芽绿 `#C7EDCC`；原 20 项名称、颜色和相对顺序不变，默认仍为薄荷。白色与黑色使用既有 Material Monochrome 生成灰阶表面和文字；浅色基础 tone 限制在 94、深色最低 12，避免端点量化后氛围层次重合。豆芽绿继续原 Content 算法。`accentColor` 与 `mode` 仍是唯一持久来源，选择白黑不替用户切换浅深模式；当前用户选择仍为海盐 `#83B3BD`，未被本任务改写。

| 检查 | 结果与范围 |
| --- | --- |
| [GPUI RED](../../../evidence/plugin-platform/build40-seeds-red.log)／[色相探针](../../../evidence/plugin-platform/build40-hue-probe.log)／[GREEN](../../../evidence/plugin-platform/build40-gpui-green.log) | 新合同先失败：新增顺序与白黑 SURFACE 灰阶断言 2 项 RED；探针确认豆芽绿深色 PRIMARY 为 `#FFFFFF`（Content 提亮），选中容器色相 153.30° 对源 seed 155.09°。修复后 **275 passed、0 failed**。 |
| [Clippy](../../../evidence/plugin-platform/build40-clippy.log)／[fmt](../../../evidence/plugin-platform/build40-fmt.log) | `--all-targets --features visual-test,ui-profiler -D warnings` 与 `cargo fmt --all -- --check` 均 exit 0。 |
| [release](../../../evidence/plugin-platform/build40-release.log)／[visual](../../../evidence/plugin-platform/build40-visual.log) | 主程序、helper 与 Window 测试二进制构建通过。 |
| [真实 Window](../../../evidence/plugin-platform/build40-ui.json) | 5 场景、28 markers：主题侧栏 5、独立重启 1、md3 设置 9（遍历全部 23 项）、插件主题 12、插件重启 1。选择、浅深、文件区、工作台、清空旧覆盖和保存重启均通过。 |
| [签名 ZIP](../../../evidence/plugin-platform/build40-macos-package.json) | `dist/Aether Explorer GPUI-plugins-build40.zip`，50,708,922 字节、453 项；111 个普通文件逐字节一致；主程序 116,732,976 字节、helper 20,457,568 字节，均 arm64；ad-hoc deep strict 通过。 |
| [两次隔离启动](../../../evidence/plugin-platform/build40-package-startup.json)／[用户启动](../../../evidence/plugin-platform/build40-user-startup.json) | 启动标记齐全；两次隔离启动和原 profile 启动均保持 Settings／Registry／Workbench。2026-12-09 16:56 沿原 profile 启动 build 40，PID **49650**；Settings revision 179、代码 Registry 1、Workbench 0 未变；恢复包为 `/tmp/aether-build39-before-build40.app`。 |

已实际查看六幅新色真实窗口画面：[白色浅色](../../../evidence/plugin-platform/build40-theme-white-light.png)、[白色深色](../../../evidence/plugin-platform/build40-theme-white-dark.png)、[黑色浅色](../../../evidence/plugin-platform/build40-theme-black-light.png)、[黑色深色](../../../evidence/plugin-platform/build40-theme-black-dark.png)、[豆芽绿浅色](../../../evidence/plugin-platform/build40-theme-sprout-light.png)、[豆芽绿深色](../../../evidence/plugin-platform/build40-theme-sprout-dark.png)。白黑表面、文字、选中和强调为中性灰阶，层次可辨；豆芽绿表面与选中保持绿色；深色截图在 900×800 窄窗下无折行溢出。文件区同样逐色检查：[白浅](../../../evidence/plugin-platform/build40-files-white-light.png)／[白深](../../../evidence/plugin-platform/build40-files-white-dark.png)、[黑浅](../../../evidence/plugin-platform/build40-files-black-light.png)／[黑深](../../../evidence/plugin-platform/build40-files-black-dark.png)、[豆芽绿浅](../../../evidence/plugin-platform/build40-files-sprout-light.png)／[豆芽绿深](../../../evidence/plugin-platform/build40-files-sprout-dark.png)，标签、缩略图和圆点未受影响。[23 色设置页](../../../evidence/plugin-platform/build40-md3-settings-23.png)与[进程重启后主题](../../../evidence/plugin-platform/build40-theme-after-restart.png)确认末项月白可达、保存选择在独立进程恢复。

翻译随主题名同步：英文 `White`／`Black`／`Sprout green`，法文 `Blanc`／`Noir`／`Vert tendre`，俄文 `Белый`／`Чёрный`／`Нежно-зелёный`。原 20 色和主题插件包（中国色等）未改变，原 Content 分支继续服务全部彩色 seed。

测试语义修正：原色相测试把深色主强调色与选中容器直接比较；豆芽绿深色 PRIMARY 被 Content 提亮为纯白后产生 56.19° 假偏差。现改为与来源 seed 的色相比较，仍约束选中色不脱离主题；灰阶由新增合同单独覆盖。原“固定第 20 项／旧索引”假设已退役，md3 与插件主题测试改为按颜色或末项查找，避免新增项改变既有场景含义。

Windows、外部 AX／系统合成／真实 picker 的环境依赖保持原任务暂缓；Finder Services 与第二组配色不属于本轮实施。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build40-checks
- Type: verification
- Source: docs/evidence/plugin-platform/build40-checks.json；docs/evidence/plugin-platform/build40-ui.json；docs/evidence/plugin-platform/build40-gpui-green.log
- Summary: 23色与灰阶端点、GPUI275、Clippy/fmt、release/visual、5 Window 28 markers通过
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build40-startup
- Type: verification
- Source: docs/evidence/plugin-platform/build40-macos-package.json；docs/evidence/plugin-platform/build40-package-startup.json；docs/evidence/plugin-platform/build40-user-startup.json
- Summary: 签名ZIP 453项/111文件一致；两次隔离启动与原profile启动PID49650；Settings/Registry/Workbench不变
- Verifier: root

## Artifact Cleanup

2026-12-09 17:03 按“只保留最新构建图与当前交付物”的既有规则清理：[编译产物报告](../../../evidence/plugin-platform/artifact-cleanup-build40.json)与[dist 退役记录](../../../evidence/plugin-platform/build40-dist-cleanup.json)。

- 删除 17,994 个过期普通文件，逻辑 10,282,151,641 字节、分配 10,208,817,152 字节：`target` 内 4,226 个当前 build40 release／visual／lib-test 构建图之外的 deps 与旧示例文件，`/tmp` 旧应用副本、候选包与截图，以及 7 个 build 33–39 ZIP。
- `target` 由 15,283,328 KiB 降至 9,207,388 KiB；`dist` 由 533,956 KiB 降至 187,948 KiB；文件系统净释放 7,522,127,872 字节。保留当前 build40 应用与 ZIP、build39 回退包、`target/*/build`、`.fingerprint`、插件 guest 与所有当前构建图文件。
- 首次验证时 Cargo 因缺少本 crate 的 `.o` 中间对象重建了 release helper（224 秒）与 visual 主程序（133 秒）；重建后二次 release／visual／test 构建均为 fresh，build40 进程 PID 49650 未受影响。

## Delivery Backup

2026-12-09 17:12 生成可独立恢复的 build 40 交付[备份](../../../evidence/plugin-platform/build40-backup.json)，位于 `~/Backups/Aether Explorer GPUI/build40-20261209-171255/`，共 434 MiB：build40 ZIP、当前 app、build39 回退 app、`refs/heads/plugins` 完整历史 bundle、SQLite 在线 profile 快照与 `SHA256SUMS`。

- 校验：ZIP 通过 `unzip -t`；两份 app 通过 `codesign --verify --deep --strict`；app 版本 40；bundle 记录完整历史且指向 d9708fe；profile 快照 `integrity_check=ok`。
- 快照时用户 profile 为 revision 183、`accentColor=#C7EDCC`（豆芽绿）、`mode=auto`，应用 PID 49650 保持运行；说明新配色已在真实界面被选择。
- 远端 `origin/plugins` 与本地 HEAD 均为 d9708fe，备份源码 bundle 与远端一致。
