# 十项追加反馈修复与 build 19 交付 - Reflection

本轮十项代码、实际文件结果和 build 19 默认包验收齐备，8 份原生报告共 52 项通过；最终包已签名，沿 schema 4／revision 112 原 profile 启动并实看首页和系统菜单。

通知 hover 必须绑定真正处理事件的按钮，外层包装不会收到已停止传播的输入。系统 Trash 的整体目录访问与单项目精确回执权限不同，恢复保留系统回执并核对身份，不扩展访问范围。菜单返回后恢复文件区焦点，才能让用户的紧接 Cmd+Z 命中正确 owner。

架构与基线对齐。文件事务、冲突与历史仍归 core，平台负责系统集成，UI 消费同一 ResultSummary。修订已有通知和文件操作 ADR，SMB 挂载边界及取舍记入 DESIGN；无需重复创建独立 ADR。旧记录与 extract_zip 的直接 Abort 合同保留。完整复杂度和证据卡见 docs/evidence/ui-feedback.md 的 build 19 小节。

已退役回执丢弃、错误撤销计数、越过撤销屏障、解压忽略冲突和不可暂停计时路径。SMB 系统认证、断连与真实 NAS 兼容性需要实机服务继续验收；本轮使用隔离挂载夹具，没有连接用户示例服务器。其余产品整体迁移、真实外置设备和 vendor 独立套件边界保持既有任务记录。

Git 交付提交为 `bf6dacf30ae00fa9822294399ded7eca0e5fc42a`，已推送至 `design/ui-demo-review-20261202`，远端 HEAD 读回与本地一致；闭环结果也已写入 canonical work_state。

Method Pack output does not grant completion authority.
