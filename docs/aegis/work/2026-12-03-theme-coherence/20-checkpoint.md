# 实施检查点

- 诊断已完成：Forest 卡片四段色带仅第一色参与生成；截图四种近中性底色占 95.4466%。
- 配色卡、菜单和共享颜色修改已整合，主题 6 项单元通过。候选与实际应用共用 Scheme 覆盖和 WorkbenchTokens 解析，新增有界预设缓存。
- `useSystemContextMenu` 默认已 false，无默认值或迁移改动。Material 菜单采用 Standard，显式原生选择继续有效。
- 保留既有 scratch/gpui-build，原生场景串行且使用隔离 profile；用户预览 PID 97420 在新候选完成之前保持运行。
- 两个真实 red 已确认：旧 Forest 强调彩度不足；单项 colorTextPrimary 覆盖未传到候选 hover。修复后对比度矩阵、覆盖继承与缓存隔离通过。
- 独立审查的缩略图副作用、SSH 指纹文字搭配与覆盖继承问题全部修复。配色小预览移至已有 theme_preview 模块，catalogs 从 861 行减至 844 行。
- theme-coherence 最终 8 项、英文 900×600 布局与真实渐变 2 项、Open With 9 项通过。连同 theme-sidebar 5 项、重启 1 项、MD3 设置 9 项、系统菜单 8 项，共 42 项有效原生检查。
- 实图发现 Standard 的 tertiary 勾选项在 Forest 青蓝、Ocean 紫色，现由 Aether 显式 selected_roles 指定 secondary 配对；最终实图确认同色系。库默认、危险态优先与禁用衰减独立只读复核可接受。
- AX 启用状态和 Open With 固定键盘序号两处测试问题已根据真实失败修正；后者保持真实键盘触发和剪贴板断言。渐变起点改为与底布不同的 CONTAINER_LOW，两种模式均有像素证据。
- Workspace 280 项通过、2 项既有忽略；最终构建、全 feature Clippy、默认 feature、fmt、文档检查器单元与正式索引检查通过。vendor 独立 lib 测试的 11 项既有编译错误已记录，最终菜单行为有原生证据。
- 最终预览已沿用原 profile 启动，Forest 配色和 GKD-XA 目录恢复，实际右键菜单已查看。交付采样 PID 25382、窗口 130611；正常安装包未替换。源码、证据与记录按本轮范围提交。

范围仍与用户要求一致。预设候选色板缓存仅保存 16 个固定预设的浅深基础 Scheme，用户覆盖实时应用；无新的配色持久状态或第二套动作执行链。最终证据见 `90-evidence.md`。
