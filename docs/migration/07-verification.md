# 07 · 用证据判断完成，不以代码量判断进度

## 1. 验收组与命令

任务卡中的测试路径是未来新项目要创建的文件。本次文档交付没有运行这些新应用测试。测试名称查不到、过滤后0用例、跳过需要的系统测试，都不能填通过。

| 验收组 | 范围 | 主要卡 |
|---|---|---|
| BASELINE | 来源、独立目录、依赖、工具链、构建入口 | S01–S07 |
| CORE | 路径、文件写入、取消、网络、AI、历史 | C01–C16 |
| IMPORT | 新Store、旧数据只读导入、secret隔离 | C11、C12、I02 |
| UI | Material、状态、三视图、键盘、IME、a11y | U01–U15 |
| PLATFORM | 原子文件、Finder、预览、TCC、Keychain等 | P01–P09 |
| PERFORMANCE | 延迟、frame、内存、线程、耗电、缓存 | S07、V01–V04、I04 |
| RELEASE | 包结构、签名、公证、独立更新和安装 | P10–P12、I05、I06 |

新项目最小自动检查：

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked -p aether-gpui
```

单卡先跑该卡的定向测试。共享契约或依赖变化后才扩到受影响消费者及workspace检查；同一candidate上有效的证据可以复用，不为安心重复全矩阵。实现初期不存在的target先按卡创建，不跳过缺失target。

## 2. 每张卡的证据格式

保存为新项目 `docs/evidence/<ID>.md`：

```text
任务：C04
源码版本：填写实际新项目commit或本地变更标识
环境：实际OS、架构、Rust、依赖lock状态
输入：合成fixture名称、关键参数
命令：实际执行的完整命令
结果：退出码、执行的测试名称、关键断言
GUI/系统：操作步骤与观察；无需GUI的卡写不适用
产物：源码文件、截图/CSV/安装包相对路径
未覆盖：具体行为与其后续负责卡
消费者：谁已经调用了新接口；尚未接入则明确写待集成
```

不要预填“全部通过”。截图应来自该candidate的实际运行；组件库gallery截图只能作为设计参考。普通内容核查用直接读取，不对每个文件计算摘要；发行资产校验等真实完整性要求按发布卡执行。

## 3. 最高优先级的文件正确性用例

| 编号 | 精确场景 | 必须满足的结果 |
|---|---|---|
| F01 | 同目录move a.txt→所在目录 | 源不变，无新文件，SkippedSameDirectory |
| F02 | copy symlink指向目录外/父目录 | 复制链接本身，无递归扩张 |
| F03 | KeepBoth在所有999候选都占用 | 明确Conflict，不返回原名并覆盖 |
| F04 | 新建预检后竞争者创建同名目标 | create_new/no-replace失败，竞争者内容不变 |
| F05 | Replace已有目标，中途注入复制/提交失败 | 既有目标可恢复且内容正确，本次staging清理 |
| F06 | 大文件复制到第N字节取消 | 不提交半成品；已完成其它项保留并如实记录 |
| F07 | rename模拟EXDEV | 复制完成且源保留，CopiedCrossDevice而非Moved |
| F08 | 源在预览后被替换，再执行/undo | SourceChanged或明确冲突，绝不操作替身对象 |
| F09 | ZIP含newdir/与newdir/../victim.txt | 不覆盖已有victim，不越出输出根 |
| F10 | ZIP输出父目录有link→outside | no-follow阻断，不写根外 |
| F11 | ZIP重复规范化目标/大小或条目预算超限 | 预检与执行使用同一计划规则，不能部分错误覆盖 |
| F12 | 权限拒绝/磁盘满/废纸篓不支持 | 结构化错误可见，不永久删除、不伪成功 |
| F13 | keepBoth使mkdir目的变成foo copy，随后AI move | 后续步骤、history、undo都使用foo copy实际路径 |
| F14 | 导入旧canRollback=true历史 | 仅展示，不可执行undo |
| F15 | 本次复制产物被外部编辑后undo | 拒绝自动删除；未改产物撤销只去废纸篓 |

fault injection验证可控失败路径，真实macOS primitive集成测试验证原子性接口；两者不能相互替代。测试清理只清自己拥有的临时根，不把断言失败后的用户路径当垃圾删掉。

## 4. 网络、凭据与外部计划

| 场景 | 输入与观察 |
|---|---|
| SSH首次连接 | 本地测试server的未知host key；显示host/port/algorithm/fingerprint，未确认前不发送密码/用户认证 |
| SSH key变化 | 同一host换key；默认拒绝并失效session缓存，不用自动重试绕开 |
| 连接编辑 | 改host/用户名/auth方式；清楚选择保留/替换secret，不把旧密码静默发送到新主机 |
| FTP未终止banner | 服务端发多行开头后EOF；worker在deadline内退出，permit释放，无忙循环 |
| WebDAV重定向 | 同源、A→B→B、A→B→A、HTTPS降HTTP；观察真实请求header，不泄露认证到新origin |
| WebDAV资源上限 | 小预算下超量XML/条目；有ResourceLimit，不全量无限读入 |
| HTTP兼容端点 | Ollama loopback和用户主动配置的明文协议继续有明确入口与状态，不错误全禁内网 |
| AI畸形响应 | 非JSON、少项/多项、错误类型、超长名称、未授权源路径、额外删除；不得执行未确认动作 |
| AI取消/依赖失败 | 取消只阻止未来步骤，保留已完成effect；依赖前步失败的步骤跳过 |
| 导入命令配置 | 来自备份的terminalScripts/customTerminalCommand/扩展；保持未信任禁执行，用户明确启用后才可运行 |
| secret导出 | 用合成唯一sentinel做API key，检查settings backup/DB公开字段/日志/诊断无该明文 |

本地协议server只绑定回环临时端口，由测试启动并在结束关闭；不用真实账户或线上NAS替代fixture。网络库升级必须复验对应已知失败路径，不仅跑happy path。

## 5. UI和系统验收矩阵

所有关键流程至少覆盖浅/深色、中文/英文；文本缩放100/150/200%；窗口1200×800与900×600；普通/高DPI屏幕。不是每个单元测试都做笛卡尔积，选择布局风险最高的代表场景。

- **选择：** 单选/Cmd切换/Shift范围/框选/全选/方向键/typeahead；排序/过滤/虚拟滚动后按对象保留，不能选错文件。
- **分栏：** 第3列选择、祖先文件裁剪、列独立加载取消、横向滚动、preview绑定；每列虚拟化。
- **重命名：** 中文拼音候选框、组合Enter、Escape、emoji、组合字符、长文件名；输入焦点期间全局文件快捷键不抢占。
- **菜单：** 菜单栏、Material context menu、系统context mode、工具栏和键盘都走同一Action；disabled状态同义。
- **原生预览：** PDF分页、视频暂停/退出、Quick Look、overlay遮挡、关闭窗口、跨窗重建、快速切换；原生view不能穿过dialog继续接收事件。
- **Finder：** Finder→app、app→Finder复制、app复制文件→Finder粘贴、复制路径文本、跨app剪贴板变化、跨窗copy/move去重、重叠窗口、多屏坐标。
- **设置：** 系统主题变化、全部15色覆盖与重置、自定义font覆盖输入控件、布局数值限制、重启恢复、多窗口同步、语言包纯数据校验。
- **无障碍：** VoiceOver可读名称/角色/选中状态/行列，能触发动作；Tab顺序和focus ring可见；颜色不是唯一反馈；禁用动画后仍有明确进度状态。
- **权限：** 新签名app未授权/授权/撤销/重新启动；受保护与普通目录分别测试。不要通过旧app的FDA状态证明新app可用。

若自动化驱动不能可靠操作macOS原生窗口，明确手工步骤和结果；不因为已有单测就跳过GUI。测试不得擅自重置用户TCC或修改真实系统默认文件管理器。

## 6. 性能测量协议

### 数据集

| 集合 | 规模 | 用途 |
|---|---:|---|
| 普通目录 | 1k、10k、100k条目 | 首批、全量、sort/filter、滚动、取消 |
| 分组目录 | 10k，种类/日期/大小多组 | 组头与item一起虚拟化，非全量map |
| 媒体目录 | 200小图+200大图，独立PDF/视频小集 | 生成/解码/纹理缓存，快速切选 |
| 窗口标签 | 2窗口×5标签 | 非活动状态、共享任务、内存回收 |
| 受控远程 | 本地fixture server+注入延迟 | 冷连接、复用、取消、断线 |

先跑release构建。同机同缩放，关闭不相关高负载程序但不假装系统完全空闲。冷缓存与热缓存分开；不要在用户机器上用破坏性的全系统缓存清理命令。首次启动程序时间与目录首次读取分开记录。

### 指标与建议预算

| 指标 | 定义 | 首轮预算/判断 |
|---|---|---|
| 首批可交互 | navigate请求到首批实际绘制并可选中 | 10k轻文件本地SSD p95≤500ms |
| 完整列表 | navigate到Finished+最终sort稳定 | 记录实际分段，不给所有磁盘统一承诺 |
| frame时间 | 滚动期间呈现/渲染测量，记录采样工具 | 60Hz p95≤16.7ms；120Hz目标8.3ms另列 |
| 输入反馈 | 按键/选择事件到可见状态 | p95≤50ms，不含有意150ms搜索debounce |
| 取消 | 发cancel到worker释放资源 | 本地任务目标≤250ms；网络不超过规定deadline |
| 内存 | app及必要子进程RSS + 可获得的GPU纹理数据 | 相同场景对照；不得只数主进程漏WebView/helper |
| 可视item数量 | 活跃渲染元素数 | 随viewport+overscan，而非目录总数增长 |
| 空闲 | 无任务/动画/事件下30s CPU/frame采样 | 无持续busy loop或固定高频绘制 |
| 稳定性 | 20分钟来回切目录/预览/标签 | 缓存达到上限后回收，无持续线性增长 |

每场景至少3轮，保留全部原始行。CSV字段：`build_id,os,arch,hardware,refresh_hz,scale,scenario,item_count,media_bytes,cache_state,run,first_interactive_ms,scan_complete_ms,sort_ms,frame_p50_ms,frame_p95_ms,input_p95_ms,rss_mb,gpu_cache_mb,cancel_ms,notes`。不支持的工具指标留空并解释，禁止填0装成测量值。

如果旧版没法在同场景运行，报告缺少对照；如果旧版优化后收益缩小，保留该事实。新项目还可因维护性、平台交互和UI方向有价值，不需要捏造数倍性能提升来支撑它。

## 7. 发布验收的界限

Developer ID签名、公证、Sparkle更新签名、最低系统和真实安装是不同检查。`cargo build`只能证明构建；`codesign --verify`只能证明某些签名属性；FDA要在真实新app身份下操作受保护目录。

缺少发行账户/证书/地址时，完成其余源码和开发包工作，准确保留RELEASE阻断及所需配置；本手册交付可以完成，不能把尚未发行的新app标成已发布。具体脚本和命令见P10–P12。
