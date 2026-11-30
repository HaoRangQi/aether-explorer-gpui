# 分类、设置与打开方式交付证据

## 可复查结果
- `cargo test --workspace --all-features --locked`：181项通过；`docs/evidence/category-settings-workspace-final.log`。
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`通过；`docs/evidence/category-settings-clippy.log`。
- `cargo fmt --all -- --check`通过；`docs/evidence/category-settings-fmt.log`。
- 61组native交互通过：open-with6、category-settings8、standard15、polish19、zoom7、notices6；`docs/evidence/category-settings-regression-summary.json`及引用的各JSON。polish需`GPUI_A11Y_ACTIVE=1`，首轮遗漏后按正确条件重跑通过。
- 实际查看最终设置深浅色宽窄截图、全圆角输入以及`category-settings-delivery-captures/open-with-context.png`。默认首行、单一分隔线、其他应用下面一组，级联有独立滚动，无重复默认项。
- 原生菜单应用启动在test-support边界捕获当前路径和应用：避免测试打开用户编辑器；真实LaunchServices发现与菜单事件仍执行。普通构建不含visual-test/test-support。

## 正常包与配置
`cargo build -p aether-gpui --locked`正常构建，0.1.0 build3；按现有build-app.sh结构装配图标、许可证、Sparkle及Entitlements，本机ad-hoc签名，非Apple公证。`codesign --verify --deep --strict`对bundle和ZIP解压副本均通过，ZIP完整性通过。

旧PID87954按可执行路径核对后请求正常退出；旧bundle和SQLite均备份。SQLite backup保留完整快照，单文件只读校验使用immutable模式（backup的WAL属性不要求配套wal/shm）。新PID50904已启动且可执行路径正确；重启前后revision63、47个已存设置全部相同。Otty和list/grid/column70/60/70保留。详见`docs/evidence/category-settings-product-delivery.json`。

## 验证边界
Orca Computer Use缺少Accessibility权限，安装后窗口的自动AX/截图读取未完成；不绕过权限，不声称做过该检查。相同候选的真实native渲染和交互已在隔离窗口验证。启动由launcher成功结果及新进程确认。

全工作树`git diff --check`发现原有feature-coverage.csv两行CRLF行尾；该文件非本轮修改，保留。排除这份既有CSV的本轮相关diff检查通过。

## 架构与复杂度
分类taxonomy、Projection计数、Pane筛选与设置presentation各有单一owner；打开方式只加32行MaterialContextMenu透传，沿用既有MenuPopup键盘/几何，不新建菜单引擎。菜单目录201行、contextmenu409行、file_actions676行、settings581行；app.rs只加2行状态，原有大文件未承接新分类/菜单实现。代价是三个小owner和明确的瞬态来源状态，消除重复扩展名表与双入口bool冲突。新增分支属于已要求的默认/其他/管理分组；旧菜单直弹对话框已退出主菜单，管理与预览仍复用该对话框。

## 架构对齐与基线
与PRODUCT/DESIGN及现有Pane/Tab转移、picker异步契约对齐。新增两份feature ADR记录真实取舍，DESIGN同步当前owner、生命周期、计数范围与级联来源。无数据库迁移、全盘索引、远程提交或旧provider操作。证据支持本轮交付；安装窗口自动观察保留上述权限限制。置信B。

## EvidenceBundleDraft

- Artifact key: regression
- Type: automated-regression
- Source: docs/evidence/category-settings-regression-summary.json
- Summary: 181测试和61native场景通过，fmt/Clippy通过
- Verifier: root

## EvidenceBundleDraft

- Artifact key: product
- Type: local-delivery
- Source: docs/evidence/category-settings-product-delivery.json
- Summary: 正常build3已启动；ZIP及解压签名通过；47个存储设置保持；安装窗口AX观察受权限限制
- Verifier: root
