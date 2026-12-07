# 主题插件双分类小卡片

<spec-entry category="arch" keywords="theme,plugins,traditional,contrast,cards" date="2026-12-06" source="用户两张标注截图及两类各12款要求；6e1e37a；crates/aether-core/src/theme_plugins.rs；crates/aether-gpui/src/views/settings/catalogs.rs">

## Goal

删除底部“在插件中安装更多主题”和内置经典八色库。未安装主题包时无“更多配色”；安装后显示插件提供的“传统色”“传统色撞色”两组，各12款，复用截图中的背景／内容／强调／选中小卡片。用户已明确 UI 和安装条件，本计划固定实现细节，直接实施。

## Architecture

Core ThemePalette 增加可选 `category`（traditional／contrast，旧包默认 traditional）和 `surfaceSeed`（#RRGGBB）。seed 继续是强调主色；surfaceSeed 仅改变生成表面的种子。GPUI 在原 theme owner 合成表面与强调角色，预览、真实应用与用户高级覆盖共用解析。包内数据给出分类与配对，不在 UI 硬编码官方包。Settings CAS、ThemeRegistry、启停与卸载仍是原 owner。

## Tech Stack / Baseline

Rust／Serde／GPUI／现有 HCT Scheme。基线为 plugins/6e1e37a，参考 DESIGN.md、theme-plugins.md、Core 主题／工作台测试、原卡片／保存配色／主题插件三个 UI 模式。应用61534沿原隔离profile保留，交付后再精确重启。

## Compatibility Boundary

旧主题 JSON 缺可选字段继续解析；官方包保留原前八款及朱砂、藤黄、月白、石青这四款的 palette ID，升级为0.2.0。被移除旧色按现有安装规则解除当前选择；不静默更新已安装包，官方页提供明确随附版本安装入口。安装决定外观库是否显示，停用后显示禁用卡片，卸载最后一个包即移除入口。旧工作台缺包仍按既有主色快照降级，有包时读取完整当前方案；不新设持久 owner。基础色与用户高级覆盖保持。保存当前撞色到自定义配色时，将当前模式的15项实际颜色写入原 colors 快照，并在原 Settings 与 customColorPalettes 中保存可选 surfaceSeed，以恢复包括 SURFACE_CONTAINER 在内的全部生成角色。旧保存项缺字段继续有效；手动基础色清除 surfaceSeed，活动主题优先于保存的基础背景。旧工作台恢复不得残留前一配置的 surfaceSeed。

## Tasks / Verification

1. Core 数据与可选字段：先增加24款／分类12+12／非法类别和背景种子／旧包兼容测试，运行 `cargo test -p aether-core --test theme_plugins --locked` 观察 RED；最小实现 GREEN。
2. 真实撞色：原主题 owner 增加双种子 Scheme 与有界缓存；每款浅深文字对比>=4.5、预览等于实际合成、用户覆盖优先。先测试 RED，再实现；运行 GPUI lib 与相关主题测试。
3. 卡片与入口：复用原小卡片渲染，删除旧八色 UI 和安装 CTA；分类按包数据渲染，安装后可见、停用禁用、卸载消失。实际 Window 场景覆盖安装前后、两类12款、应用／基础色恢复、旧包升级／重启和宽窄浅深截图。历史 classic 场景更新到新插件卡片，不保留产品旧入口。
4. 文档／交付：同步公开主题格式、设计基线和决定；定向回归、Clippy／fmt、docs／Aegis，macOS新默认release签名包与原profile重启。仅每用途最新成功图清理普通文件，保留目录、占用文件与当前包；中文本地提交。

## 集成审查补充

2026-12-06：只比15个 WorkbenchTokens 的保存测试不足以证明完整 Scheme 恢复。续作补逐个 ColorRole 的保存／恢复反例及 Settings 持久化、导入、旧 Workbench 兼容测试；使用原 Settings 可选字段修复，不从已保存列表推断活动状态。另覆盖 zhuqing-ouhe 与基础鼠尾草共用强调 seed 时不得重复选中的真实反例。

## Pressure / Retirement / Risks

主题解析仍归 theme/mod.rs（现约700行）；若新增角色合成使其过大，独立 theme/plugin.rs 持有组合算法，原owner仅接线。Core主题272行、插件主题UI约300行可原地调整；不改共享组件或任意颜色状态owner。移除经典库／安装提示／旧32色分发，保留基础色、旧色值和历史证据。净新增分类与双种子合同有实际撞色需求；预览必须与真实scheme一致。外部AX权限与Windows暂缓仍按既有边界，不影响自有render与macOS交付；不声明这些外部验收通过。

</spec-entry>
