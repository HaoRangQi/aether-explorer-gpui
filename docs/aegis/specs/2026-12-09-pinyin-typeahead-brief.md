# 中文与中英混合文件名的键入定位方案

<spec-entry category="arch" keywords="typeahead,pinyin,filename,mixed-language" date="2026-12-09" source="用户先想方案的要求；crates/aether-gpui/src/state/interaction.rs:41；crates/aether-gpui/src/views/interaction.rs:277；https://crates.io/crates/pinyin；https://github.com/mozillazg/rust-pinyin">
状态：用户已批准实施，当前 build 56 正在按本规范验收；最新交付和证据以 [STATUS](../../STATUS.md) 为准。下方“现状”记录 2026-12-09 调查基线。

目的：文件区聚焦时输入英文字母，即可定位中文及中英混合名称。继续选中并滚动到项目，不隐藏其他文件、不改排序、不触发打开。

现状：handle_file_key_down 在文件区焦点且无对话框时接收单个字母/数字，700 ms 内累积；重复同一个首字母会循环。typeahead_index 对当前 projected.indices 的名称进行不区分大小写的 starts_with。文件名不是英文字母开头时不能按拼音找到；现有流程没有拼音依赖，也没有拼音缓存。目录投影已在 app/directory.rs 的后台任务内建立。

推荐规则：

1. 为文件名构建原文、无声调全拼、中文首字母三种匹配表示，英文字母和数字在原位置保留。匹配按原文开头、全拼开头、首字母开头、词段起点依次选取；同级按当前显示顺序，不改变目录排序。
2. 中文与英文切换、空格、下划线和连字符建立词段起点。允许从起点定位，如 VSCode_项目说明 的 vscode、vscodexm、xiangmu、xm；避免任意字符子串匹配带来大量不相关结果。扩展名不单独作为词段入口。
3. 示例：项目说明.md 支持 xiangmu、xm；项目Aether说明.md 支持 xiangmuaether、xmaether 及英文段 aether；2026_项目说明.md 支持 2026xm 和中文段 xm。原文完全匹配优先，例如输入 xm 时原生英文名 xm-notes 优先于拼音首字母相同的中文名。
4. 大小写忽略，拼音不要求声调，ü/v 使用同一归一规则。未知汉字保留原文，已提交的中文原文仍可匹配；输入法候选和组合输入期间不抢键。
5. 连续输入建议从 700 ms 延长到 1,000 ms，便于全拼；同首字母快速重复继续循环，超过间隔重新定位。更换目录、活动 Pane 或切入文本框时清理旧缓冲。无匹配保持当前位置，不猜测其他词。
6. 多音字优先使用字库提供的多个合法读音，使 重庆 同时可按 chongqing/cq 与 zhongqing/zq 定位。逐字保留读音候选并在匹配时推进查询位置，不枚举整串读音组合；不能把单字字库宣传成词语语义识别。

实现路线：推荐跨平台纯 Rust 的 pinyin 库；已核对 crates.io 0.11.0、MIT、plain 与 heteronym features，README 展示 ToPinyin/ToPinyinMulti。实施时只启用所需 features，并补第三方声明。仅用 macOS CFStringTransform 可复用系统转写，但会让 Windows 行为另走实现；自带常用字小字典无法覆盖任意用户文件名。这两条不作为首选。

缓存和归属：独立文件名匹配模块持有规则，现有键盘处理器只传查询和当前可见顺序；Pane 按 EntryKey、display_name 和请求 generation 复用短期匹配数据。目录新增/重命名只更新相关条目，后台计算并拒绝旧结果；排序/筛选复用键，不每次按键全量转拼音。不引入数据库索引、全盘扫描、网络服务或第二套选区。

验收：中文全拼与首字母；中文前/英文前/数字前的混合名；直接英文优先；多音字、无拼音字符、大小写、标点、无匹配；循环和输入超时；三视图、双栏、过滤排序、重命名及目录切换；输入法/重命名框/搜索框/弹窗零抢键。用实际输入事件检查选择与滚动，10,000 项目录测量首键及后续按键耗时，不能只靠转换单测宣称体验完成。

边界：先扩展文件区的键入定位；搜索框的拼音过滤是另一个用户流程，若要做需明确授权。移动弹窗上方输入框当前是可选的目标筛选/路径入口，选好对侧目标时可留空直接确认；可考虑将标签改为“筛选目录或输入路径（可选）”，本轮不擅自改动。
</spec-entry>
