<spec-entry category="debug" keywords="notice,menu,trash,undo,archive,sorting" date="2026-12-04" source="用户追加六项截图反馈;crates/aether-core/src/operations/execute.rs;crates/aether-gpui/src/state/projection.rs">

# 十项复核反馈修复

Goal：关闭 X 悬停暂停剩余倒计时；两种菜单缩小一档；废纸篓撤销真实恢复；解压同时保留有效、成功在前、失败红色且在最后并显示原因；时间统一倒序；大小未知的文件夹在大小排序中始终末尾。

追加：编辑路径按钮采用与个人目录一致的 Cookie7Sided 花瓣；文件信息复制按钮降低静态对比度、保留悬停反馈；永久删除经过明确确认、移到废纸篓直接执行；增加 SMB 连接和应用内浏览，支持主机地址选择共享。沿用 macOS 网络卷服务处理认证和挂载，不向示例私人服务器发起测试连接。

当前状态：系统废纸篓父目录打开被 TCC 拒绝的问题已通过精确回执恢复解决；不打开或列举该父目录，真实系统文件／目录恢复与冲突、替换身份测试通过。通知、菜单、预览、删除与 SMB 隔离验收已通过；默认应用身份、打包实看与推送进入收尾。真实 NAS 未连接测试。

Architecture：通知生命周期归 notice；菜单尺寸归 MaterialMenu 与 macOS NSMenu；文件事务和身份校验归 core operations/history，MacTrash 返回系统实际废纸篓位置；归一排序归 projection。恢复复用既有不覆盖移动，解压冲突复用既有提交策略。

Tech Stack：Rust、GPUI、objc2 Foundation/AppKit、ZIP、SQLite。

Baseline/Authority Refs：基线 design/ui-demo-review-20261202 @ e5098e6，工作树干净；DESIGN.md、docs/evidence/ui-feedback.md、file-operation-interactions ADR 与既有 archive/history/native UI tests。cusk 的 UI-demo 不属于本次工作。此前会话只读。

Compatibility Boundary：保留旧历史数据及 schema 4；旧 Trash 记录缺实际位置时明确不可撤销，不跳过它撤销更早的文件操作。恢复不覆盖原位置的新文件，不恢复身份不符的废纸篓对象。既有 extract_zip 直接调用保留 Abort 合同；操作入口的选择必须进入实际提交链。未指定时间/大小排序时保留名称排序的目录优先。用户 profile 按最新内容保留。

Verification：先运行失败回归，再修复并检查真实内容、同名冲突与输出身份；原生场景验证 hover 的剩余时间、菜单几何、成功/失败文字、目录和文件混合排序。默认包沿既有脚本构建、签名、启动实看，中文提交与推送沿用已授权分支。

Plan Pressure Test：已查明 extract 分支忽略 plan.conflict；MacTrash 丢失实际位置，快捷键按 can_undo 过滤；通知汇总又按原操作 outcome 计算撤销成功。projection 无条件把目录置顶。修复须覆盖 producer 与 UI consumer。旧路径原位替换，不另建文件操作系统。

Plan-Time Complexity Check：execute/history 较长；解压的阶段提交放到 operations/extract.rs，既有 commit 仍是唯一同名策略 owner。通知结果摘要放在 notice 直接相邻模块，生命周期仍归 notice。小型排序和菜单修改原位完成。ArchitectureReviewRequired：true。

实施与验收顺序：

1. 增加 archive KeepBoth（普通文件、同名目录、重复解压、实际输出可撤销）及 Trash 恢复/冲突/身份更换回归；执行 `cargo +1.99.1 test -p aether-core --test archive --test history_import --locked --offline` 观察 RED。用当前 TestAtomic/TestTrash 真实临时文件，不修改用户文件。
2. TrashReceipt 返回可验证实际位置；staging 保留回执；execute 记录对象及父目录身份；history 对 Trashed 走既有不覆盖恢复。旧历史无回执仍不可撤销；快捷键停止在最近有效操作，不越过不可恢复记录。原生 MacTrash 测试确认系统 Trash 后真实恢复。
3. 解压在私有暂存目录验证/写入，再用 commit 为各顶层输出提交；KeepBoth 使用实际空闲名、保留目录内部结构。处理 Skip、Abort 和 Replace 的既有语义，准确记录已提交结果及清理失败。执行 archive/history 与受影响文件边界回归。
4. 增加 notice 的暂停/继续、替换和旧定时器回归；使用剩余 Duration 冻结环形进度、离开后按剩余时间启动。结果按 undo_state/实际 outcome 汇总，失败最后以 error 色显示；错误原因使用结构化本地化结果，持久可查看。
5. projection 新增混合文件/目录的时间升降序及未知大小末尾回归。移除数值/时间排序前的目录优先，缺失值独立于升降序固定在末尾。Material 与系统菜单使用较紧凑字体、行高与图标，保留键盘和子菜单交互。
6. 运行 GPUI lib、平台目标测试、Clippy/fmt、原生 notices/paste-undo/六项复核场景及文档检查。使用既定 CARGO_TARGET_DIR、单个构建进程；visual-test 候选先冻结，默认包后构建。更新有效设计/证据与清单追加项，再打包 build 19、保留回退并实看。

TDD Route：行为 strict，菜单尺寸 light。Repair Track：修复实际文件结果、身份与 UI 摘要的同一合同。Retirement Track：退出 Trash 回执丢弃、extract 冲突忽略、快捷键跳过不可恢复记录、撤销使用旧 outcome 报成功、数值排序无条件目录优先及不可暂停计时。无新增 schema 或长期 fallback。

</spec-entry>
