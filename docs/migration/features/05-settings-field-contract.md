# 设置字段和嵌套配置：逐字段迁移合同

主清单 [settings-fields.csv](../inventories/settings-fields.csv)覆盖当前 `ThemeSettings` **60个顶层字段**，每行都有旧默认、目标字段、新默认、校验、导入处理、风险与测试。这里补充字段之间的联动和所有嵌套结构；旧字段来源为 `src/types.ts` 和 `src/lib/settings.ts`，不是仅凭设置页截图反推。

## 1. 校验必须区分三条路径

| 路径 | 行为 |
|---|---|
| 用户正在编辑 | draft可以暂不合法；显示就地错误，不持久化半截HEX/负尺寸/未选provider。有效提交带expected_revision |
| 新应用读取自己的DB | 按schema解码，字段未知/新schema要解释；损坏不删库重建，不把任意JSON强转为有效设置 |
| 导入旧配置 | 只读inspect→normalize→plan；可恢复的越界值校正并逐项报告；危险/不支持字段保持待审核或unsupported；确认后事务写入 |

不要沿用JS `Boolean("false")`、`Number(null)`或`value || default`：前两者会改变类型含义，后者会让有效0失效。编辑阶段的错误不会用默认值偷偷吞掉；导入的校正必须在报告列原值/新值/原因。表里的2MiB、64provider、128script等是**新工程设计预算**，并非旧源码已限制；卡片应以小预算测试边界，不用巨大夹具。

## 2. 外观和布局联动

- **主题模式与配色绑定：** 主题模式默认跟随系统，也可固定浅色、固定深色或按本地时间切换；时间段支持跨午夜。浅色、深色分别保存完整配色快照，默认绑定白色和黑色。基础色、更多配色和自定义配色均所见所得；主题只调度对应快照，不依据槽名重算配色。缺省文字颜色按实际背景对比选取；明确设置的颜色仍保留用户值。旧配置首次读取时保留原配色并迁入当前主题槽，另一个槽使用默认配色。
- **旧预设盘：** 精品盘/中国色样板显示多个色块，但现实现点击仅将首色设为accent；迁移保留预设名称和seed行为，不伪称旧版已精确应用所有样色。用户自定义palette包含15项覆盖，按结构逐项迁移。
- **gridSize兼容：** 它只在缺少gridWidth/Height时作为旧输入补齐，不在新schema保留第二份同时可编辑的尺寸来源。
- **普通/媒体尺寸：** 普通100–400，媒体独立100–800，gap4–64。linked=true时实际media尺寸派生普通尺寸；切false保留并激活独立值；切回true明确同步，不允许布局与设置显示两个不同值。
- **列表密度：** ultra/compact/normal/relaxed基础高度28/36/44/60；gap单独定义为8。虚拟offset和实际行盒子使用同一个计算器，不能CSS/GPUI margin另加一份。
- **GPUI文件视图缩放：** 新增 `listZoom`、`gridZoom`、`columnZoom`，各默认100，严格有限整数（list/grid为50–200，column为70–200），键盘/滚轮/设置按钮每档10。它们分别乘以当前实现的列表密度、网格/媒体尺寸和分栏宽高，不回写原基准字段。Settings和Store仍为唯一持久化路径，缺字段的旧DB继承100；这些新增原生偏好不计入上面的旧ThemeSettings 60字段清单。文件名最小13dp、行高最小28dp，布局与框选/虚拟滚动共享实际几何。设置→外观可分别调整和复位；`settings_validation::file_view_zoom_*` 与 `AETHER_UI_SCENARIO=zoom` 覆盖校验、真实交互和独立持久化。
- **透明度与Mica：** 旧transparency/enableMica有持久化字段但未找到有效渲染consumer；不能写为已完整支持。新opacity若实现，限制在指定surface层，不能降低文字整体alpha；Mica只做legacy报告，不映射为LiquidGlass已应用。
- **玻璃：** 新默认0 blur、LiquidGlass=false。旧导入偏好可保留，但平台applied=false必须显示原因。系统ReduceTransparency优先于装饰效果，持久偏好和当前生效状态分开。
- **字体：** 使用系统真实family枚举，记录选择名，不把.ttc文件名作为family。缺失字体fallback可见；所有Material TextField、dialog、menu也必须覆盖，不能仅根div字体变化。

## 3. ContextMenuAction的11个字段

目标：`core/src/extensions/model.rs`和`template.rs`；执行计划`plan.rs`；系统执行在P06，UI在U13。

| 旧字段 | 新表示/校验 | 导入及验收 |
|---|---|---|
| `id` | 稳定ExtensionId，唯一；内部ID有独立命名空间 | 外来重复系统ID不能覆盖内置AI/历史/hash动作；重复自定义ID报告冲突 |
| `label` | 纯文本，非空，限制长度120字符 | `<script>`当文字不执行；超长在预览报告，UI换行/截断可查看全名 |
| `enabled` | 用户启用意愿与trust分开 | 导入的shell/terminal即便true也pending-review且不可运行 |
| `isSystem` | 由应用定义，外来输入不可信 | 导入true不能获得内置动作权限或隐藏删除入口 |
| `actionType` | 受限enum，映射typed AppAction或扩展计划 | 未知值列unsupported，不回落到执行shell；placeholder不显示可执行按钮 |
| `terminalApp` | 已知应用ID/程序目标 | 来源不是shell片段；未安装显示可重选 |
| `terminalArgs` | 优先结构化argv；旧串经受限转换 | 自动转换无法证明参数边界则要求审核，不按空格简单split |
| `command` | 明确高级shell模式或程序+argv | raw shell必须单独说明将执行任意用户命令，不能混入普通打开终端路径 |
| `urlTemplate` | http/https/mailto受控模板；逐占位符编码 | 不把含`{paths}`的shell escape当URL encoding；javascript/file执行协议拒绝 |
| `workingDirectory` | selection/current枚举，最终是Local目录 | virtual/remote拒绝；多选文件取明确共同/当前目录，不能猜最后一个 |
| `confirmExecution` | 对执行类动作不能绕过trust；确认策略记录 | 导入false不能自动取消首次审核；确认显示程序/参数/完整cwd与选中对象 |

模板新规范优先不让用户手写quote包围占位符。占位符为完整参数槽，路径作为单个argv传入；多个文件为argv列表；高级shell确需插值时只支持一个经过明确校验的引用规则。含错误双引号包裹的旧模板明确拒绝并给可转换示例，不继续建立不完整shell解析器。测试使用合法macOS文件名含空格、单/双引号、美元、反引号、换行，观察子进程接到的argv，不执行危险命令。

## 4. AIProviderConfig的7个字段

| 旧字段 | 新规则 | 精确验收 |
|---|---|---|
| `id` | ProviderId稳定唯一，不由name推导 | 改显示名不改变SecretId关联 |
| `name` | 用户显示名，非空，纯文本 | 同名不同id允许，UI仍可区分endpoint |
| `type` | claude/openai/ollama | 未知类型不自动当OpenAI发送凭据 |
| `apiKey` | 仅新输入的短暂SecretValue；DB为SecretId | 导入旧key忽略；普通Debug/Serialize不可输出 |
| `baseUrl` | 结构化http(s) base和provider endpoint策略 | 尾斜线、已含v1、自定义路径、IPv6分别测试；禁跨origin带认证重定向 |
| `model` | 非空字符串或明确待选状态 | 未配置模型时不偷偷换过时默认模型发送真实请求 |
| `enabled` | 是否可被选为active；不代表连接已验证 | 关当前provider后active=None，in-flight请求按捕获revision收口 |

active_provider_id必须引用可用provider；UI显示MissingSecret/Configured/Failed是运行状态，不能由旧 `hasPassword` 或非空字符串推断新Keychain可读。Keychain失败保留用户draft用于重试，不回落DB明文。API key不做会改变内容的不可见字符清洗；输入首尾空白是否允许按provider规则提示用户，不静默改密钥。

## 5. terminalScripts、LanguageOption、CustomColorPalettePreset

| 结构/字段 | 处理规则与测试 |
|---|---|
| `terminalScripts[].script` | 旧string[]转换为对象；文本保存为待审高级命令或结构化计划；导入不执行；超过64KiB拒绝该项并报告 |
| `terminalScripts[].enabled` | 只表达旧偏好；新trust未确认时false，不因旧true触发普通OpenTerminal自动执行 |
| `LanguageOption.code` | BCP47风格code + 实际资源注册；禁止用它拼任意文件路径；重复code报告 |
| `label/nativeLabel` | 纯显示文本，不是资源路径或脚本，长名可读 |
| `source` | built-in/imported/available由来源决定，外来声明不能覆盖内建zh/en |
| `completeness` | 从已验证key/占位符覆盖计算0–100，不信任导入的100 |
| `enabled` | 有有效资源才能启用；available仅候选，不显示翻译已安装 |
| `CustomColorPalettePreset.id` | 唯一稳定ID，删除/重命名不波及别的盘 |
| `name` | 非空纯文本≤120，重复显示名允许但ID不同 |
| `accentColor` | 严格#RRGGBB；错误拒绝该盘，不从其它色随意补seed |
| `colors` | 只接受settings-fields中的15色key；每值hex，未知key报告忽略；空表代表只改seed |

语言包只接受数据文件，不能支持下载JS/Rust模块作为语言扩展。占位符集合、复数/格式参数类型与基线对齐，缺key使用明确fallback而不是显示“undefined”。跟随系统语言要订阅locale变化，用户手动选择会关闭follow；同一设置revision通知所有窗口。

## 6. 字段级测试生成规范

每个顶层字段至少执行：缺失→新默认；合法最小/普通/最大→正确保存重读；类型错误→draft错误或import报告；一个直接consumer观察到变化；重置只影响该字段；两窗口并发revision冲突不静默覆盖。15颜色分别点击真实对应元素，不仅断言JSON值。

数组/嵌套还要测重复ID、空项、过长、未知枚举、缺required字段、混合有效/无效项和计划确认后源文件变化。导入测试使用本包合成fixtures及其明确修改副本，原参考文件不被写入。密钥测试用sentinel并确认输出不包含它；无需读取用户真实secret。

一个设置只有“可保存”没有“实际消费者”仍是partial。`settings-fields.csv`的target必须能指到新类型和消费位置；I01逐行核对60字段，不能仅检查设置页项目数。
