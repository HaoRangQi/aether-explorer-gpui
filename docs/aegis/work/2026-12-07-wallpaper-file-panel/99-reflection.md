# 文件区壁纸连续显示 - Reflection

首个根因是普通文件面板使用不透明主题 token，壁纸玻璃也直接消费原 token 的 alpha；修复集中在原 `panel_background`，Palette 与槽几何消费有效颜色。用户随后明确模糊 0 不应有默认底色，第二个反例确认普通根图与玻璃 Backdrop 都固定以 18% 混色，与模糊无关。

最终由同一 transparency helper 派生根图强度与玻璃底色上限，普通绘制和 Backdrop 消费它，派生强度进入原请求相等判断。生产逻辑净增 33 行，无新持久字段、资源 owner 或后台任务；appearance 为 511 行，既有 integration 为 827 行，新增接线 7 行。新 Window 场景独立为 329 行。

普通壁纸与玻璃文件区的像素反例及 GREEN 已验证，build 31 已签名打包并沿真实 profile 启动。固定 18% 旧混色退役为 100%→18% 的连续图像强度；2048 缓存和 1× 折射继续限制细节，已在操作指南说明。Windows 和外部 AX 依赖继续单独保留。
