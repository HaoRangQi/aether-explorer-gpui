<spec-entry category="arch" keywords="notice,hover,timer,progress,lifecycle" date="2026-12-04" source="crates/aether-gpui/src/views/chrome/notice.rs;crates/aether-gpui/src/ui_test/runner/notices.rs">

# Agent Note: 普通提示使用紧凑浮层和统一三秒生命周期

Status: implemented

## Problem

普通提示由约40处生产者直接写入`Option<String>`，没有统一截止时间。`views/mod.rs`在正文后插入整行横幅，占用952dp宽度并改变文件视口高度。用户要求缩为紧凑提示，3秒自动消失，并在X外显示参考图中的Wave·4dp倒计时。

## Decision

`views/chrome/notice.rs`是普通提示的唯一生命周期和渲染owner。所有生产者调用`show_notice`，每次创建新的单调时钟截止时间与动画序号；保存的GPUI Task在替换或关闭时取消，窗口销毁时一同释放。新提示即使文字相同也重新计时。到期移除由Task负责，进度绘制读取同一截止时间，隐藏或无动画帧时仍能关闭。

浮层复用`gpui-base::Toast`的Alert语义，绝对定位于正文右下角，宽360dp、高64dp，长文本单行省略。小型关闭按钮放在48dp真实`CircularProgress::wavy()`的中心，使用4dp描边。Reduce Motion由库停止动态效果，计时不变。错误提示继续手动关闭，状态栏和文件布局保持原位置。删除旧普通横幅和`render_message`中的success分支，保留独立`render_error`。

2026-12-04：悬停关闭 X 时取消当前到期任务，将剩余 Duration 固定；圆环读取同一剩余时长，离开后以此时长重新启动。hover 直接绑定 MaterialButton，避免按钮阻断外层鼠标事件。每条提示以独立 serial 标识关闭按钮，替换或关闭时不保留额外 hovered 状态；静止鼠标下替换提示仍遵循按钮的实际 hover。Reduce Motion 停止波形，未悬停时仍按时关闭。文件任务可在末行显示红色失败数和首个原因，不增加浮层高度。

## Alternatives considered

- 使用库的`ToastManager`和`ToastStack`：已有排队、暂停和进出场状态，但本需求只有一条替换式提示、严格从出现计时3秒；引入堆叠和过渡会增加无用状态。复用语义根组件和真实进度组件即可。
- 仅依靠动画进度删除：代码短，但Reduce Motion或没有绘制帧时不保证到期执行；采用独立Task与同源时钟。
- 在每个生产者各加timer：局部改动直接，但旧timer可能清除新消息，且持续复制生命周期规则；统一入口替换所有直接赋值。

## Consequences

增加一个聚焦的瞬态反馈owner，所有生产者只迁移调用，未改变设置、数据库或业务任务语义。单条提示自动消失，完整操作结果仍由既有操作历史保留。错误不参与自动消失。基线`DESIGN.md`同步此行为。

2026-12-01的[快捷传送决定](../architecture/2026-12-01-file-workflow-execution.md)为Notice增加ShowResult/History类型化动作；沿用同一个截止时间和取消Task，没有新增计时owner。点击目标在新标签按输出身份定位，三秒到期后仍可在历史详情定位。

验证覆盖宽度与无重排、X与圆环中心、实际进度值递减、3秒关闭、同文替换、手动关闭、窄窗口长文、Reduce Motion、无绘制帧下到期及持久错误保留。RED记录为`docs/evidence/notice-red.json`，最终结果及实际绘制截图由`notice-final.json`和`notice-final-captures/`保存。

build 19 的 notices 原生 7 项另覆盖悬停超过原截止时间、冻结进度、移开后按剩余时间消失、悬停时替换及 Reduce Motion 到期；最初失败来自外层 hover 未收到按钮事件，修正后真实事件路径通过。当前基线同步至 DESIGN，报告见 docs/evidence/ui-build19-notices.json。

</spec-entry>
