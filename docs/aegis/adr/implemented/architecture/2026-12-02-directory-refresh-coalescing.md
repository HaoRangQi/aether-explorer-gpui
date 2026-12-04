# Agent Note: 读取期间合并目录失效，完成后只补一次全量刷新

Status: implemented

## Problem

平台 watcher 对同一目录以160ms窗口合并失效，但活动Pane的每个失效都会直接调用 `load_pane_contents`。该入口经过 `Pane::begin`，取消当前token并递增generation。连续文件变化因而可能不断打断枚举，使列表追不上持续写入。

## Decision

`Pane`暂时拥有 `directory_read_active` 与一个布尔 `watcher_refresh_pending`；它们只描述读生命周期，不成为持久字段。`Pane::begin`仍取消旧请求、递增generation、开始一项新读取并清空旧待办。watcher失效遇到活动读取时只置待办，不重启；被接受的流式 `Finished`/`Failed` 或非流式目录结果完成读取时消费待办，并为当前活动tab启动一次保留状态的完整刷新。

显式刷新、导航与标签转移照旧创建新请求并取消旧请求。非活动tab不因watcher后台刷新；激活tab仍通过既有恢复入口重读所有分栏。entries与projection仍按原快照规则提交，不引入generation副本、刷新管理器、schema、增量索引或新的事件内容表示。

## Alternatives considered

- 每个失效继续立即取消和重读：实现最简单，但失效密集时当前扫描永远无法完成；确定性回归展示了该契约风险。
- 按变化路径只stat并修补现有entries/projection：长目录可能减少I/O，但需确认APFS事件中的路径、重命名配对、溢出、同名替换及选择/排序边界，并测量主线程更新成本；证据尚不足以承担这套长期维护。
- debounce后固定间隔不断重扫：在写入永不停止时仍会无限重复读取，不保证当前读取提交。

## Consequences

后续大目录实测把成功读取的完成点推进到了排序快照提交。后台扫描发出 `Finished` 后若马上换代，连续监听事件会反复淘汰已经读完的排序结果。保留快照、失败释放和尾刷合并的具体顺序见[目录交付与绘制决定](2026-12-02-directory-delivery-and-paint.md)。

一次当前读取可完成；在其期间任意数量的失效只产生一个待刷新位。完成后全量读取重新确认最后状态；如果尾刷期间又发生变化，再为该次读取安排一个尾刷，不取消正在执行的任务。重复并发被压缩到有界的单条后续需求，但持续写入仍可形成相继完整扫描；因此当前方案提供最终收敛，不宣称固定延迟或高频持续写入时不耗尽I/O。

原生自动场景使用明确的受控读生命周期，8次失效保持generation/token不变，读完成只推进一次generation，并验证读期间创建的文件在尾刷后出现。该场景没有伪造“真实大目录超过160ms”的性能测量。详见[证据](../../../../evidence/rustyfiles-refresh-native.json)与[接入规格](../../../specs/2026-12-01-rustyfiles-adoption-brief.md)。

## Retirement / revisit trigger

保留全量重读作为简单且可靠的失效恢复路径。待真实1k/10k/100k目录扫描、投影、提交和帧间隔测量表明它是用户可见瓶颈，并且平台事件能提供可靠无损身份时，再设计有边界的路径级更新；这时重新评审单一owner、删除不再需要的全量尾刷逻辑和选择/滚动语义。未满足条件前不新增APFS事件适配层。

## Baseline sync

此决定与 `DESIGN.md` 的Pane/目录加载所有权及成对快照提交对齐；新行为只在现有Pane读取generation中合并watcher来源的需求，不改变手动入口、存储或平台事件所有权。`docs/STATUS.md` 和Rustyfiles接入规格同步了实现与未验证边界。
