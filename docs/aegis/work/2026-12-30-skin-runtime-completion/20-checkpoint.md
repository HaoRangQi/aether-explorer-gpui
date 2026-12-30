# P5 独立 UI 运行时完整迁移 - Checkpoint

- Task ID: 2026-12-30-skin-runtime-completion
- 当前状态：全部 P5 功能与隔离包已完成验收，收尾文档和中文本地提交。
- Blocked on: none
- 下一步：文档及 Aegis 门禁通过后提交本任务，不推送、不发布、不操作现有预览。

## 已完成

1. 通用 Flex/Grid/Stack 画布、定位／样式／SVG／组件复用、滚动、局部事件和 resize。
2. 全部真实导航、标签、历史、树、任务及文件集合，保留业务唯一 owner。
3. 完整行／表头／列／树／Miller／网格／预览／详情／空载错模板和度量；旧平行绘制退休。
4. 原版全窗口 JSON；旧输入经纯投影进入同一 Ui 与 Canvas；编译后随机 ID 副本等权。
5. Arc／访达／资源管理器式外部样包，以及 canvas／workspace／surfaces 教学样包和作者指南。
6. 修复实际画面暴露的焦点／Escape、横标签方向、明暗 seed、旧导航竖轨与品牌留白、旧宽窗搜索及详情语义色。

## 最终候选证据

- 原生：`target/p5-delivery-native.log`，四组共 56 项通过；实际查看宽／暗／窄、原版副本、文件模板、旧导航和搜索画面。
- Rust：`target/p5-delivery-regression.log`，1019 通过、5 忽略，0 失败；含 GPUI 439 通过、4 忽略。
- Clippy／定向格式：`target/p5-delivery-clippy.log`、`target/p5-delivery-format.log`，exit 0。
- Python：`target/p5-delivery-python.log`，109 通过、9 Windows 跳过。
- 普通应用与 ZIP：`target/p5-delivery-app.log`、`target/p5-delivery-package.log`，exit 0；85.9 MiB arm64 包已解压验证。
- 历史反例、完整命令、覆盖边界、交付用法见 `90-evidence.md`；架构／ADR／退休闭环见 `99-reflection.md`。

## DriftCheckDraft / ResumeStateHint

范围保持完整 P5，没有以局部切片替代最终目标。旧 JSON 的数据兼容入口保留，旧绘制器已退休；系统确认、权限和真实文件执行不下放。advisory decision: continue。Windows 实机仍暂缓，未测系统窗口激活／硬件映射与覆盖率百分比，不影响本轮已约定的 macOS 隔离交付。

如会话再次中断，先检查本任务是否已本地提交；若源码未变，复用上述最终证据，只补文档／提交状态，不重跑有效矩阵。
