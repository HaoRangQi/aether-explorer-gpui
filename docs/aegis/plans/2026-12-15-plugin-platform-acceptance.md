# yh-5 插件平台接续与最终验收

<spec-entry category="arch" keywords="plugins,surface,behavior,migration,acceptance" date="2026-12-15" source="用户 yh-5 原始目标；bd1d601；docs/plugins/surface-and-behavior.md；docs/research/2026-12-05-plugin-architecture.md">

## Goal

完成原始六项插件化目标及接手清单，不把渲染算法、迁移或通用框架缩成示例演示。当前分支为 `feature/plugin-platform`，接手 HEAD 为 `bd1d601dd5216c89dea1043604d5b0dd1aad9ca0`，工作树干净。

## Architecture

沿用已实施的 API 0.3 几何服务、API 0.4 行为链、进程外 Wasmtime、统一 Store 与插件审阅流程。保持宿主只有一个渲染调度、账本和纹理 owner。第三方包不取得壁纸像素、路径或系统窗口句柄。

## Tech Stack

Rust 1.99.1、`wasm32-wasip1`、`cargo-component` 0.21.1、GPUI Kit 0.11.0，使用当前锁文件与现存独立构建目录。

## Baseline / Authority Refs

- 用户原始六项目标和 a–d 接手清单。
- `docs/plugins/surface-and-behavior.md`、`docs/plugins/material-plugins.md`。
- `docs/research/2026-12-05-plugin-architecture.md`、`2026-12-15-deepseek-harness.md`。
- `docs/aegis/adr/implemented/architecture/2026-12-15-behavior-components.md` 与壁纸玻璃、插件平台 ADR。
- 三种现行模式：纯计算 `SurfaceSession`、两阶段 `Chain`、API 0.2 archive 的有界输入和宿主提交。
- `target/plugin-platform-fjW6X1wP/acceptance.log` 及有效的 surface、behavior、安装撤销报告。候选和输入未变时复用这些证据。

## Compatibility Boundary

保持已发布 WIT、旧 IPC 消息或清单版本兼容；[API 0.5](2026-12-15-ai-codec-plugin.md) 与 [API 0.6](2026-12-15-remote-visibility.md) 分别新增独立 WIT 和类型化消息。不提高 128 MiB / 250 ms 绘制预算，不迁移文件事实、任务、Store、系统权限或窗口所有权。不删除源码、研究、Git 历史、用户数据或正在使用的应用；过期构建目录移入回收站，不清空回收站。

## Verification

1. 为 `FieldSpec` 和 `RasterPlan` 增加百万采样边界回归，运行 `cargo test --locked -p aether-gpui --lib views::glass::`，先记录 RED，再记录 GREEN。真实 Wasm 的已有误差和性能用例在渲染候选变化后重跑。
2. `cargo fmt --all -- --check`；对受影响的 GPUI 与插件 crate 运行 Clippy `-D warnings`；检查文档链接与精确 diff。
3. 可见 macOS 桌面运行 `appearance-transparency`、`wallpaper-panel`、`liquid-glass-port`，保留原生报告和实际截图。锁屏只能说明可见性条件不满足，不能替代验收。
4. 在真实 Windows 桌面构建、启动并验收同一插件合同。交叉编译和 CI 单测不替代桌面路径；无连接时明确记录所需入口与下一责任人。
5. 从最新应用和 SDK 的有效成品核对资源、配置隔离与签名；保留最新产物后，把无人使用的编译缓存移入回收站，分别记录工作区减量与实际可用磁盘。

## Tasks

- [x] 第 4 项：先复现公开 `SurfaceSpec` 与宿主单槽采样上限不一致，再在原 `optics.rs` / `pipeline.rs` owner 统一 inclusive ceiling；详细接口设计与真实 Wasm 消费通过，见本轮证据记录。
- [x] 第 5 项：核对默认折射、原生材质、增强行为的插件路径和宿主剩余职责；[迁移台账](../../plugins/rendering-algorithms.md)覆盖新增的模型格式适配和远程目录筛选。未安装时保留原行为。
- [x] 第 1–3 项：核对重载、动态转交、正序进入 / 逆序退出和失效；材质和远程目录共用 `Chain::evaluate`，不同值域分别校验。
- [x] macOS 可见窗口：透明度、壁纸、默认折射和第三方水波，含最小化释放、恢复重绘、前景对比度和卸载。
- [x] 高反差网格自动对比度：在原预算内按行淘汰不合格档位，验证 `Readability` 整组撤回、浅色模糊背景全尺寸三槽恢复及逐槽 4.5 门槛。
- [x] 归档与精确替代：通过[独立 SDK 夹具](../../plugins/archive-and-overrides.md)构建三个包，原 `archive_external` 5 项全部通过。
- [ ] 真实锁屏解锁：由桌面用户配合，验证实际会话从隐藏到恢复。
- [ ] Windows：获得真实桌面及构建环境后执行原生验收。
- [x] 第 6 项本机核对：空外置目录启动、独立安装、组合、替换、停用、卸载与重启。各阶段的运行时、界面与成品证据见[验收记录](../work/2026-12-15-yh5-plugin-acceptance/90-evidence.md)，空目录不等于核心已无全部可选依赖。
- [x] 交付 11 包和 0 包正常预览、六组件 SDK；回收编译缓存并用只读成品验证两款应用和 5 个组件。详见[检查点](../work/2026-12-15-yh5-plugin-acceptance/20-checkpoint.md)。
- [ ] 完成以上真实锁屏与 Windows 桌面检查后，再关闭 a–d 接手清单和六项跨平台验收。

## Repair / Retirement

百万采样错误的 owner 是几何准入，修复同一预算边界，不增 fallback。旧 `<` 判定在新回归通过后撤掉，保持原数值上限和缓存总额。折射参考模型只在测试中编译；生产路径不恢复宿主算法作为插件失败时的隐藏替代。

## Plan-Time Complexity Check

`optics.rs` / `pipeline.rs` 复用同一几何准入与采样循环。逐行合成和对比度判断替换重复的整幅遍历，不增加调度器或候选策略。归档夹具独立构建，不进入发布目录。ArchitectureReviewRequired: yes；TDD Route: strict。Windows 与锁屏依赖不阻塞独立的本机代码和文档工作。

</spec-entry>
