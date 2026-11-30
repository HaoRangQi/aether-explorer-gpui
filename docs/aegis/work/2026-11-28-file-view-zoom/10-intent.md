# 三模式缩放

用户确认三模式独立比例；成功证据为真实事件调整、设置独立持久化、实际渲染和相关回归。范围与基线见 spec/plan。owner 为 /root；在 feat/view-zoom 本地分支原工作树执行，尚无远程推送授权。旧 bundle、用户 profile、未跟踪证据保留。

ImpactStatement：核心新增三个整数偏好；GPUI 文件视图读取倍率并沿用选区与虚拟几何；外观设置复用 Material 控件；不改变文件操作与服务。TDD strict，ArchitectureReviewRequired yes。用户批准独立比例；范围 70–200、10 步进为可逆实现默认。统一全局比例被舍弃，因为切换视图不应改变其它模式大小。
