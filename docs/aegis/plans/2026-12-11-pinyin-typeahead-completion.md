# 拼音定位增强恢复与完成

- Goal：完成原第 48 项，交付原文优先、全拼／首字母／词段、多读音及可复用缓存，并完成真实输入与新包验收。
- Architecture：沿原 `DirectoryEntries` 共享块持有派生匹配键，后台投影准备，文件区键盘 owner 只查当前可见顺序；输入缓冲仍为当前窗口短期状态。
- Tech Stack：Rust、pinyin 0.11（仅 plain／heteronym）、GPUI、已有隔离 UI runner。
- Baseline/Authority Refs：[原方案](../specs/2026-12-09-pinyin-typeahead-brief.md)、[保留意图](../work/2026-12-10-typeahead-completion/10-intent.md)、`plugins@07511d3`、暂停前 `/tmp/aether-build50-pinyin-*` 源码快照和 7-marker 报告。用户 2026-12-11 明确“现在把拼音任务做完”，解除暂停，直接执行。
- Compatibility Boundary：原 Tab／Pane／选择／滚动／排序／输入框／任务 owner 保留，不做搜索框拼音过滤，不改用户文件和权限。当前 build 55 保持至正常安全切换，正式发行环境另阶段。
- Verification：独立 matcher／缓冲／缓存测试，GPUI workspace／Clippy／MSVC 目标检查；三视图、过滤排序、改名／刷新、双栏／导航／输入框／IME 路径、10k 冷暖按键测量；正常 build 56 签名／ZIP／首帧和原 profile；文档／四语／精确推送与可恢复备份。

## 实施步骤

1. 读取恢复快照，先补当前基线失败的原文优先／多读音／词段与扩展名边界测试。新 matcher 复用暂停实现，修复已识别的扩展名词段缺口，避免任意 contains 匹配。
2. 恢复共享 64 项块的派生键缓存，沿后台投影准备并复用；测试 append／COW／重命名失效／旧快照不变。首次可见的未准备块不在按键中批量转拼音，后台准备完成后使用。
3. 输入缓冲显式绑定 RequestKey；1,000 ms 超时，重复同一单字符循环；失焦、Pane 切换、目录换代和 Escape 清理。不改输入法或文本编辑 owner。
4. 迁移原 7-marker 场景，补缺失保护路径与测量；实际检查渲染、选区和滚动，再完成相邻回归和跨平台静态检查。
5. 指南与中英 README／四语保持一致；生成正常 build 56，在线备份后正常退出旧包并切换；退役过期编译缓存，仅留最新活跃产物，保留明确回退备份；精确提交推送及完整恢复验证。

## 复杂度、修复与退役

- Pre-Edit Complexity：`interaction.rs` 与 `app.rs` 为较大原 owner，匹配算法移到独立 `filename_match.rs`，缓冲放独立 `typeahead.rs`；只最小替换原键盘分支及字段，避免扩张主 handler。
- Repair Track：当前按键遍历全量名称并当场转写、只选显示顺序第一个匹配、仅单读音且任意子串误命中；改为同一缓存／分级匹配 owner。
- Retirement Track：删除旧 `pinyin_forms`／contains 匹配及每键 names Vec；不保留第二 matcher。普通搜索、原选择和滚动路径继续使用。
- ADR signal：派生缓存归现有目录快照，输入状态归窗口；落地后同步 DESIGN／既有方案，避免误写新数据库或语义词典。
