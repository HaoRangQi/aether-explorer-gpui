# Agent Note: 侧栏初态与主题配色一致性

Status: implemented

## Problem
侧栏派生Default使六组全展开，类型、位置、标签挤占常用入口。主题按钮能更新Material paint，但旧palette把secondary旋转150°，tertiary和浅色neutral旋转110°，导致蓝色主题出现粉色表面、绿色主题出现紫色次要按钮。另有两个可复现的同步缺陷：reload_settings读取新accentColor却沿用旧seed；顶部seed按钮未刷新已创建的强调色输入，输入框仍显示上一个值。

## Decision
SidebarState明确默认展开个人收藏、设备、远程访问，收起类型、位置、标签；手动切换仍由窗口现有状态拥有。主题沿用单个SeedScheme的全部accent角色，浅色低彩度表面沿用seed色相，深色炭灰保持原样。Explorer::apply_theme从当前settings解析seed，启动、切换和重载共用入口，删除两处调用方解析。seed按钮复用经典配色已有的输入缓存失效方法。

theme仍是palette与过渡owner，Material bridge和WorkbenchTokens仍消费同一paint。用户显式颜色覆盖继续优先；没有清空用户数据、增加配置字段或建立另一套主题状态。

2026-12-03 补充：用户实际截图揭示 Forest 四段色带只有第一色参与应用，近中性底色又占据绝大部分画面。改为单 seed 的 Material Content 方案，浅色底布／阅读面／浮层使用同色相和不同 tone；深色阅读基底保持炭灰，高层容器轻微染色。16 个预设只存名称与 seed，卡片展示实际生成的背景、内容、选中和强调色。候选与 apply 共用四项 Scheme 覆盖和全部 WorkbenchTokens 解析，避免单项文字覆盖向 hover 继承失真；最多 32 个缓存只存固定预设的基础 Scheme。

Material 右键、操作及打开方式菜单显式采用 Standard，复用语义色、状态层、图标禁用衰减和既有动作目录。组件新增可选 selected_roles，Aether 指定 secondary-container/on-secondary-container；库默认保持不变，危险动作仍优先使用 error。实际截图发现 Standard 原有 tertiary 选中项偏色，因此在调用方统一选择语义，不全局改写 tertiary。显式系统菜单偏好继续保留。设置预览只读活动 Pane 与既有缩略图缓存，不创建 I/O 任务。Content 容器消费者必须配套 on-container 文字色，SSH 指纹块已补齐。背景渐变从 surface-container-low 起始，避免与新底布同 tone 而失效。

## Alternatives considered
保留互补色、只把部分控件改成primary可以维持原有多色风格，但会让其他消费者继续偏色，因此删除源头的150/110度替换规则。切换主题时清空全部颜色覆盖能强制整套配色，却会破坏用户手工定制，因此保留显式覆盖并单独验证。只在reload_settings补seed能修当次重载，但仍保留重复入口，故统一在apply_theme解析。

本轮不把装饰四色硬塞给所有控件：不同明度背景与文字需要成对生成。Content 保留来源彩度，表面限定彩度控制阅读负担。菜单选 Standard，使其高层表面与文字／危险动作搭配稳定；不采用由 tertiary container 主导的大面积鲜艳菜单。原生菜单仍遵循系统外观，只有显式选择该模式时使用。

## Consequences
选中项与所选主题保持同色系，浅深色对比度继续至少4.5:1。侧栏分类与标签原生回归显式展开所需分组，不能再依赖旧的全展开初态。

新增默认值及20seed×浅深色的色相回归。theme-sidebar原生场景覆盖真实按钮输入、Material/Component/工作台颜色一致、浅深色截图、快速换色、显式覆盖和重载；独立进程恢复同一profile验证持久化。183项workspace测试、54项原生场景、Clippy、格式与范围diff检查通过。实时安装窗口AX检查仍受系统权限限制，视觉证据来自应用自身隔离原生渲染。

## Baseline sync
DESIGN.md同步色相来源、主题输入owner与侧栏初态。与[分类与设置](../feature/2026-11-29-category-settings.md)部分重叠：仅补默认折叠，分类范围与Pane所有权不变。其他既有Agent Note不涉及主题输入或配色生成；不修改其决定。这是可逆的产品行为修复记录，不建立新的架构边界。

2026-12-03 同步 `DESIGN.md` 的 Content 方案、浅深表面、真实候选预览与菜单角色。沿用本 ADR，不新增主题 owner 或持久化字段；本轮证据与完整验证见[配色一致性记录](../../../../evidence/theme-coherence.md)。
