# 设置快速搜索与定位跳转 - Checkpoint

- Task ID: 2026-12-07-settings-search
- Current todo: 先目录匹配RED，再最小索引/输入/原生布局锚点与真实Window
- Active slice: settings-search-contract
- Blocked on: none
- Next step: 写匹配与可用性测试，随后接入产品锚点和搜索结果

## Checkpoint Update

- Current todo: 编译GREEN、实际键盘路径与全目录锚点回验
- Active slice: settings-search-window
- Completed todos:
- 匹配目录5项GREEN；中文壁纸、隐藏颜色展开、跨分类零写入实际Window通过
- Evidence refs:
- /tmp/aether-build33-search-green.log
- /tmp/aether-build33-settings-search.json
- Blocked on: none
- Next step: 修复快捷键测试实体名称并遍历所有可用目标，随后相关回归和签名build33重启

## DriftCheckDraft

- Scope status: 设置搜索实施仍在用户授权范围
- Compatibility status: 保持分类0–8和Settings唯一持久owner；纯视图查询和跳转
- Retirement status: 原分类保留；无新增数据库、ui_test生产依赖或兼容fallback
- New risk signals:
- none
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: 回验父滚动区布局后定位、滚轮自由滚动、录制焦点和全部目标
- Active slice: settings-search-layout
- Completed todos:
- 匹配5项GREEN；多个真实Window路径已验证；补齐中英法俄文案
- Evidence refs:
- /tmp/aether-build33-settings-search-anchor-red.json
- /tmp/aether-build33-settings-search-escape-red.json
- Blocked on: none
- Next step: 真实Window最终GREEN后做相关回归、lib/Clippy/release和build33重启

## DriftCheckDraft

- Scope status: 110目录入口已实际验证，仍聚焦设置搜索交付
- Compatibility status: 原分类和Settings保存owner不变；结果独立滚动；产品定位只读实际布局，不依赖测试BOUNDS
- Retirement status: 删除无效raw Escape和持续强拉选中结果的旧路径；布局期同步定位改为下一帧定位并验证可视。
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 完成定向回归、签名候选和用户build33重启
- Active slice: build33-restart
- Completed todos:
- 续作核对工作树；壁纸4+重启2、颜色6与polish20markers通过；主题测试按现有清色合同更新
- Evidence refs:
- /tmp/aether-build33-ui-first-pass.json
- Blocked on: none
- Next step: 实际Window定向回验与release正在执行；通过后stage、隔离启动、替换重启

## Checkpoint Update

- Current todo: 交付完成；同步证据文档与提交推送
- Active slice: build33-delivered
- Completed todos:
- build33签名release已22:19启动PID49792；7Window62markers/110目标、lib268、Clippy/fmt、ZIP和双启动全部通过
- Evidence refs:
- docs/evidence/plugin-platform/build33-checks.json
- docs/evidence/plugin-platform/build33-user-startup.json
- Blocked on: none
- Next step: 结构与docs检查、精确stage并中文提交推送origin/plugins；应用持续运行

## DriftCheckDraft

- Scope status: build33设置搜索交付已启动，剩余证据与提交收尾
- Compatibility status: 分类0–8和Settings保存owner不变，用户profile完整保留；Windows和外部AX边界保持
- Retirement status: 无效raw Escape、每帧强拉结果和旧ZIP已退役；原分类入口及build32恢复包保留
- New risk signals:
- none
- Advisory decision: continue
