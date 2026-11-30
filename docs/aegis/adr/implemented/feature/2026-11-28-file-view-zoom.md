# Agent Note: 文件视图独立缩放

Status: implemented

## Problem

三种文件模式有独立基准尺寸，但缺少在浏览时调整大小并记忆的统一交互。直接改写现有密度/宽高会丢失用户原有比例和媒体联动设置。

## Decision

核心 Settings 保存 listZoom/gridZoom/columnZoom 三个百分比。渲染按比例计算，输入统一提交到现有 set_setting/Store；Command 滚轮在文件视口捕获，避免内部容器先滚动。文件区焦点限定 +/-，输入字段继续正常编辑。

## Alternatives considered

统一全局倍率：设置较少，但用户切换模式后不能分别保留适合的大小；用户确认各模式独立。直接调整现有网格宽高/列表密度：无需新字段，但步进和比例不一致且会改写原基准；保留基准并新增倍率更容易复位。全应用缩放：可以复用字体/根布局缩放，但工具栏和对话框会跟着改变，超出文件显示大小的要求。

## Testing

三模式键盘/滚轮和设置控件均可用；旧配置继承100；范围70–200、步进10。核心和规则测试5项、实际事件7组、独立进程重启恢复、标准15项、界面专项16项通过。截图确认70%/200%与两级Miller、三个设置控件。源证据为 `docs/evidence/view-zoom-accept-final2.json`、`view-zoom-process-reload-final2.json`、`view-zoom-standard-final2.json`、`view-zoom-polish-final2.json`。

## Consequences

三个比例独立，不损失现有基准尺寸；小尺寸守住文件名13dp和行高28dp，大尺寸通过横滚承载。40px滚轮累计对应一档，避免每个像素保存。代价是新增三个持久化字段及视口capture处理；交互不引入新Store、窗口状态机或依赖。原viewport canvas被统一的viewport/zoom capture替换。未知字段仍按既有schema严格拒绝，因此退回旧二进制需要使用升级前的配对数据库快照。

`DESIGN.md`、README和设置字段合同同步了已确认行为；原迁移CSV只枚举旧ThemeSettings字段，保留其60字段的历史含义。架构继续按Settings→Store、GPUI派生几何和EntryKey选区分层。


## 2026-11-29 Follow-up

网格下限调整为50%，列表和分栏仍为70%；默认100和步进10保持。当前用户已在旧下限70，继续缩小时应接受60/50，不能改写基准尺寸来绕过下限。所有输入和设置按钮按ViewMode消费核心范围。核心旧测试原本将grid69视为非法，现按grid49/list和column69验证原子拒绝。
