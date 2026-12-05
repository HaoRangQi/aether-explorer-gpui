<spec-entry category="quality" keywords="liquid-glass,regression,features,delivery" date="2026-12-05" source="docs/aegis/plans/2026-12-05-liquid-glass.md:T11;scripts/check.sh;docs/evidence/manifest.json">

# T11 最终回归与交付输入

前置：T07–T10 的实际产品门槛与审查均闭环。本文件只整理后续输入，不表示执行或通过 T11。完整范围继续以主方案和原用户验收为准。

## 最终候选的必要检查

使用唯一 `target/`，保留每条实际命令、退出码与关键输出。依次执行格式、workspace tests、default all-targets Clippy `-D warnings`、正常 `cargo build --locked` 与应用默认构建。覆盖 `visual-test` 及包含它的 `ui-profiler` 正常 feature 组合；feature-gated 诊断也须零 warning。独立 `optics_reference.rs` 的 23 项测试、设置/调度/GPUI 探针/原生事件及浅深主题的有效证据沿候选复用；源码修复影响哪些合同，就重验对应合同。

文档检查为 `python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'` 和 `python3 scripts/check-docs.py`。`scripts/check.sh` 开头及 EXIT 都执行 `cargo clean --locked`；本任务用等价逐命令验证，不在活动构建或用户使用程序时清空产物。现有 tree-sitter MCP 搜索不可用不阻塞既有检查，不为本任务安装新工具。

最终交付前必须验证关闭总开关立即回到原 Material，原生层与图像撤下，窗口恢复真实 opaque/background；用户壁纸、主题及文件设置保持。新字段沿原 Settings/Store 导入导出，旧二进制回退使用升级前配置，不宣称旧二进制能解析新增字段。

## 源码、文档与证据一起核对

父代理维护整合文档：更新 `DESIGN.md` 的外观/性能/设置合同、`docs/STATUS.md` 的本分支源码与实测范围，增加已实施 ADR，更新主方案与 T00–T11 门槛表。保留已交付 build 8/build 20 的历史范围，不能把本分支隔离源码写成已安装产品。ADR 写回使用 `recording-architecture-decisions` 与现有治理目录，记录 WindowEffects、VisualAssets/GlassState、theme 单 owner、互斥来源、DynamicTexture 原因及保留的 Material。

`docs/evidence/manifest.json` 的 currentReports 与 assets 按当前格式登记真实审过的 JSON/PNG/报告；`scene-*` 和 `os-native-*` 保持不同证明范围。raw assets 默认被 ignore，最终需要 `git add -f` 精确列出本任务证据；不修改全局 ignore 规则。仅复制实用代表资产，测量原始系列保留完整。文档检查此前因新增文件尚未 track 及 assets 缺项产生的中间失败，不能继承为最终通过；明确暂存本任务文档后正式检查。

基于实际 diff 检查 owner、旧分散裁决退场、800 行文件和大块增长；不以整体 `allow(dead_code)` 消除 unused。产品默认仍关闭，不捕获桌面，不 fork GPUI，不改 vendor/registry，不动真实 profile，不 push/发布或替换日常应用。完成 Aegis helper 的 checkpoint/evidence/drift/bundle/check，并做最终独立质量审查；检查结果只说明对应证据范围。

## 编译空间与最终交付

用户要求只留当前必要候选。阶段之间有新产物时先重新审计、展示精确删除清单，再在无活动构建的检查点清理过期文件；不同有效 feature 的依赖闭包不能仅按 mtime 删除。旧 `/tmp/aether-liquid-glass-proof/build-cleanup/delete-manifest.json` 绑定旧候选，不可再次直接执行。不得误删源码、当前使用的二进制或依赖。

T11 源码/检查 owner 独占 Cargo 与隔离 GUI，父代理独占整合 docs；彼此不覆盖 WIP。日常 PID 15525 保留；其他存活进程先辨认归属，不按名字清杀。最终报告提供源码提交、构建命令实际输出、测试、可打开的截图/效果说明、T00–T11 逐项结论及准确未测硬件组合。有验收缺口则写明该门槛与下一责任动作，不能回答全部完成。

</spec-entry>
