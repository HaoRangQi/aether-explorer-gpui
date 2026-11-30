# Agent Note: 打开方式使用同一分组应用列表

Status: implemented

## Problem
用户要求打开方式为子菜单，默认应用独占首行，其余兼容应用在下组。原菜单直接打开管理对话框，不适合反复快速选择应用。

## Decision
LaunchServices继续拥有兼容应用发现；先插入精确默认URL再按bundle id/路径去重，避免默认被兼容列表遗漏。`views/contextmenu/open_with.rs`把原应用索引编码为动作ID，生成默认独立组、其他应用组、管理入口组；Material与AppKit共用同一列表。应用点击借用现有后台启动job，管理入口继续使用原对话框。目录和非本地/多选保持禁用边界。

级联状态是`Option<FileMenuOrigin>`：Context或Operations。只接收当前来源的关闭通知，避免一个关闭的toolbar popup撤销另一个正在打开的context popup。MaterialContextMenu透传现有MenuPopup级联能力；定位、滚动与键盘行为复用库内实现。

`MenuPopup`把父项悬停转换为既有`on_submenu_change(true)`，同级项悬停转换为false；移入级联不撤销展开。每次进入项都报告最后指针目标，不能用本帧捕获的旧open值过滤通知，因为一帧内可以收到多次MouseMove；应用层使用当前来源状态去重加载。点击与键盘继续走原激活入口。

`workspace::application_icon`在主线程用NSWorkspace读取真实App图标，借用已有有界编码器输出最多64px PNG；AppKit图像对象不越过平台边界。应用目录加载统一在`load_open_with_applications`，图标按应用路径放入VisualAssets缓存，20dp子菜单及32dp管理弹窗共享图像，绘制不调用系统图标服务。MenuEntry携带可选图标路径，系统菜单使用同一App来源。系统无法提供图像时仍可用既有通用图标操作。

文件菜单将既有CopyPaths放在CopyNames下方，中文完整标注“复制文件路径”；保留⌘⇧C和多选换行语义。滚动菜单预留与轨道同为8dp，消除旧20dp预留与项内边距叠加的空带。

菜单的Standard表面使用surface-container-high，细outline-variant轮廓随既有揭示动画显隐。级联菜单以窗口而非父菜单展开方向限高；首行优先对齐owner，整体约束在窗口上下8px边距内。MenuPopup通过合并包围盒的上下留位和anchor offset补偿保持父菜单位置不变，仍由同一Popover拥有点击区域、焦点及外部关闭。打开方式不再附加480dp上限，短列表完整显示，长列表才按窗口滚动。

## Alternatives considered
保留直接管理对话框可以少改菜单组件，但不能满足快速子菜单操作。另做浮窗可完全控制布局，却会复制菜单焦点与窗口边界处理，因此只增加透传。两个菜单共用bool最简单，但原生回归复现关闭的工具栏菜单立即折叠右键子菜单，故以来源枚举替代这个含糊状态。

让应用项自己监听悬停改动较少，但会复制共享MenuPopup的焦点和收起行为；由popup发已有级联通知能维持原owner。每次绘制读取系统图标不需要缓存，却会让换色和动画反复访问AppKit，因此在目录加载时缓存有界PNG。另造复制路径动作会重复已有ID、快捷键与剪贴板逻辑，故只调整原动作位置和文案。

子菜单继承父菜单向上展开的方向会把顶部owner的可用高度挤成两行，即使窗口下方空闲。单独绝对定位可以逃离父高度，却会超出Popover的外部点击范围；合并包围盒并补偿anchor能保留既有生命周期，避免第二个浮窗owner。回归必须实际点击较下方应用：布局探针也能记录被clip裁掉的坐标，坐标落在窗口内不足以证明可见或可用。

## Consequences
增加单一菜单目录owner及MaterialContextMenu的级联桥接；启动命令和默认关联写入接口不变，点普通应用不会修改默认关联。4项列表单测覆盖默认顺序、索引、无默认/无推荐与仅默认；原生场景覆盖两个入口、键盘、换文件启动、管理与目录禁用。测试仅在test-support截取实际应用启动边界，正常产品不包含该钩子；真实LaunchServices发现继续执行。

## Baseline sync
`DESIGN.md`同步级联结构、来源状态和默认分组；原生picker ADR继续约束管理对话框，既有菜单action id和系统NSMenu投影保持。无默认关联或数据schema迁移。

本轮是可逆的既有行为补齐：沿用本篇Agent Note原地同步，不另立架构ADR。目录发现、原生对象和菜单交互owner均不变。
