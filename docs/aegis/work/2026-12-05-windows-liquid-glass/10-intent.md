# Windows 分支玻璃移植与研究保全

<spec-entry category="arch" keywords="liquid-glass,port,intent" date="2026-12-05" source="用户本轮要求；docs/aegis/plans/2026-12-05-windows-liquid-glass.md">

目标：选择性吸收冻结源 `28126b5` 的玻璃效果和全部研究，适配目标 `69390c7` 之上的 Windows 分支，不直接合并。用户追加要求未来删除源分支也不能丢失成果。

基线读取：`DESIGN.md`、`docs/aegis/BASELINE-GOVERNANCE.md`、Windows 平台隔离 ADR、源施工方案与 T00–T11 历史门槛。没有适用的 baseline 快照目录；以现有代码和 ADR 核对 owner。

影响：Settings schema、每窗异步状态、背景与三表面绘制、平台系统偏好、设置 UI、研究/证据索引。ArchitectureReviewRequired=true。共享代码保持平台门面，未替换文件操作或原生窗口 owner。TDD Route=strict，先跑 Settings 缺 API 的 RED，再接实现；源纯逻辑测试随模块保留。

完成条件：本分支单测、Clippy、Windows 交叉构建和真实宿主窗口探针有效；108 项去向完整、63 原附件字节不变、7 提交可以仅靠共同基线和 bundle 恢复。Windows 原生桌面条件不在本机伪造，通过范围写入当前证据。

保护边界：源会话和工作区只读，源分支本轮不删除；Windows 原审查与 CI fixture 修复继续暂停。5 个预存 `.DS_Store` 不 stage。不擅自 push。

</spec-entry>
