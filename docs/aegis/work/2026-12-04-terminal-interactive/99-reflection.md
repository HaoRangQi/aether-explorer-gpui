# 终端启动与交互会话修复 - Reflection

<spec-entry category="learning" keywords="terminal,clipboard,undo,models,i18n,volumes,context-menu,verification" date="2026-12-04" source="docs/evidence/ui-feedback.md;docs/aegis/work/2026-12-04-terminal-interactive">

## 结果与证据

终端交互、追加 UI、粘贴同名处理与 Cmd+Z、模型刷新搜索单选、集中错误本地化和单段波浪已完成，build 17 的 14 份原生报告 106 项保留。后续 build 18 修正空白菜单命中、AI 设置记录排版与高亮、首页背景／间距及外置卷分类，受影响 8 组 73 项通过；独立菜单专项 2 项不重复计数。平台 33 项、GPUI 117 项、Clippy、fmt、默认构建和签名通过。build 18 沿原 schema 4 profile 启动，revision 110 与完整设置保持。最初锁屏使默认包截图停在加载帧；2026-12-04 解锁后已对同一进程实看完整首页，原依赖关闭，证据见 `docs/evidence/ui-build18-package.json`。本轮已随 e5098e6 提交推送。

## 根因与修复边界

终端问题来自平台应用分类和非交互 shell 生命周期；修复归 terminal 模块，UI 只派发。漏翻来自后台提前字符串化，UiError 保留结构直到 UI 线程。粘贴的旧通用确认和沿用 Replace 不符合明确源目标的操作意图，改为无冲突直执、有冲突逐次选择，并复用现有任务、身份校验和历史。失败返回后恢复既有工作区焦点，未增加另一份焦点或撤销状态源。

visual-test 与默认 features 共用 binary 路径导致候选误用；最终在构建 exit 0 后冻结测试可执行文件。菜单固定序号测试随分组变化失效，改用现有动作身份定位。打包的只读 SQLite 检查无法初始化已清理的 WAL sidecar，在交换应用前停止；改用 rw 连接加 query_only 读取，同 schema profile 和旧包保留。

外置入口原先直接打开 `/Volumes`，将挂载目录误当作设备类别；现在由平台系统属性和协议分类，UI 只消费 `is_external`。AI 历史条目在滚动容器中被 flex 压缩，明确禁止条目缩小并分组；高亮直接消费 scope／history。空白菜单原先从选区反推目标，改用捕获阶段的命中目标；选区与操作目标各保留原职责。三视图测试在 Escape 动画结束前重开菜单得到空快照，等待浮层退出后验证实际行为，不改生产生命周期。

## 复杂度与架构对齐

对照 c32925b 的实际 diff，生产大文件 settings.rs 为 861→897、app.rs 为 1290→1314，没有新增跨越 800 行的生产文件。最大新生产模块 providers/editor.rs 为 406 行；既有生产文件最大净增长 operations.rs 为 375→644，增加预检／冲突和共用卷展示。预检块约 125 行、存储页渲染超过 80 行，分别保持既有执行与展示职责。file_actions.rs 为 773→753，配置终端派发迁入 60 行的 terminal 子模块；volumes.rs 为 323→428，56 行 device 子模块独占 DiskArbitration FFI。AI 记录 content.rs 为 324→406。settings.rs 保留兼容字符串导入入口，新增结构化警告入口；未产生第二份配置、卷列表或持久撤销栈。

净复杂度增加有明确功能和兼容理由；建议监测 operations.rs 的预检／展示块及 app.rs 聚合职责，下次新增传送类型或卷展示能力时提取同职责 helper。本轮不为行数额外拆分现有状态机。退役非交互终端、日常终端／Trash／粘贴通用确认、旧字符串错误呈现、模型文本输入、按选区猜菜单目标及外置入口直接浏览 `/Volumes`；保留永久删除独立确认、导入审阅、普通扩展 confirm、导入诊断字符串 API 和原容量查询入口。

Aegis 架构记录检查采用既有三个实施决定：设置定制与 AI 设置原位修订，文件交互新 ADR 保留本轮明确合同和取舍。新增独立撤销栈被放弃，原因是与 Store 历史分叉；取消预检被放弃，原因是丢失身份检查。DESIGN、双语 README、STATUS 和工作记录已同步当前入口及 owner。分类为已执行的持久决定，架构与当前基线对齐。

## 已知边界

build 18 当时的替换、永久删除和 MacTrash 没有应用内可验证恢复；后续 build 19 已增加带系统回执的 Trash 恢复，见 `docs/aegis/work/2026-12-04-review-fixes/20-checkpoint.md`。跨窗测试是应用内事件，未覆盖系统 NSDraggingSession 或硬件鼠标。工作区三个显式／既有忽略不计通过，覆盖率未测；vendor 独立套件既有问题没有扩展处理。Otty 既有 pane 的输入 IPC 不改；Finder 仅完成可行性研究。外置筛选经过本机系统属性、单测和 UI 夹具验证，真实外置盘插拔及弹出未测。实际 profile 截图留本地，版本库只存隔离夹具画面。

交付目标和已授权范围保持一致，默认包实看和 Git 交付均已完成。后续反馈由对应切片承接，真实设备和整体迁移缺口仍见 STATUS。

</spec-entry>

Method Pack output does not grant completion authority.
