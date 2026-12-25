# Agent Note: 用独立组件实现几何服务与可组合行为

Status: implemented

<spec-entry category="arch" keywords="behavior,geometry,proxy,around,material" date="2026-12-15" source="56c47a4, docs/research/2026-12-15-deepseek-harness.md, crates/aether-plugin-host/tests/behavior.rs">

## Problem

宿主只提供通用适配能力，外部包需要能替换算法并组合多个行为。沿用[插件平台](2026-12-06-plugin-platform.md)的审阅和进程边界及[精确替代](2026-12-06-plugin-archive-overrides.md)的身份约束。调整[壁纸玻璃](2026-12-05-wallpaper-glass-port.md)的计算职责，保留绘制预算和平台策略。

## Decision

从 DeepSeek Harness 借鉴服务定义、实现和消费者分离，以及按槽定义组合规则。几何提供者按包和服务 ID 精确匹配。材质依赖就绪才挂载控件和搜索项。具名色卡从选中的窗口材质逐层展开。应用内的行为代理按包和目标解析，锁定当前包内容，复用审核和撤销机制。具体参数与顺序见[公开契约](../../../../plugins/surface-and-behavior.md)。

API 0.4 使用有类型的 `enter`、`leave`。宿主保存每一层原输入，控制转交次数和完成顺序。`replace` 显式独占。窗口按需异步预热，保存参数结果，主题或参数变化时复用实例。位移、波纹和边缘高光在 API 0.3 组件内计算，宿主只得到固定网格。用户选择、系统无障碍策略、窗口句柄与图像仍由宿主管理。

几何的单槽和三槽总采样上限均为 1,000,000，包含边界值。公开 `SurfaceSpec`、`FieldSpec` 分配与 `RasterPlan` 使用同一个 inclusive 合同，不提高原 128 MiB / 250 ms 预算。逻辑单位、固定点范围、会话和错误语义见[渲染算法接口设计](../../../../plugins/rendering-algorithms.md)。

## Alternatives considered

宿主内置所有算法再开放开关会让新算法依赖应用发版。允许组件直接重入窗口会把线程、时限和撤销责任扩散到每个插件。逐像素跨进程传输还会放大内存和等待时间。固定网格与两阶段环绕保留了公开扩展能力，也使生命周期能由同一个运行层管理。

把公开协议收紧为不包含采样上限会拒绝原先合法的输入。修正宿主准入而不改变协议，既保留兼容性，也避免恰好达到预算的表面消失。

## Consequences

新行为类型需要先定义数据结构和接入消费端。已有目标的新增实现只需安装包。禁用、卸载或替换使旧会话失效，运行失败回到材质默认参数。算法不可用时停止形变，保留原有偏好。回归入口为 `behavior-services`、`surface-services` 以及独立 helper 的 `behavior` 和 `surface` 测试。

</spec-entry>
