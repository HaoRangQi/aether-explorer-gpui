# 壁纸独立开关 - Reflection

用户要求关闭显示而保留配置，独立布尔值沿现有设置保存即可；不需要第二份壁纸 URL 或插件启停机制。旧设置缺字段默认 true，避免升级后意外关掉用户壁纸。异步图片 generation 与现有玻璃停用流程共同处理过期回调和资源撤销，Native 来源保持独立。

Settings／Workbench 34 项、GPUI 库 263 项、实际 Window 38 markers、Clippy／fmt／release／签名与隔离双启动形成了本轮证据；此前广泛插件 helper 验收继续引用原 build 31，不为开关重复计数。用户要求的 Finder 服务追加项单独完成只读评估，没有混入本轮生产代码。

ADR Backfill 为原玻璃 ADR 的参数与兼容边界补充，基线同步到 DESIGN；没有新增 owner 或独立 ADR。复杂度增加限于一个布尔字段、两个绘制条件和既有控件接线，测试旅程独立成文件。旧的“关闭必须移除”限制退役，移除入口保留明确清空语义。

Method Pack output does not grant completion authority.
