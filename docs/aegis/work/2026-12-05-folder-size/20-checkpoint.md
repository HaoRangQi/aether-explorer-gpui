# 修复与验收检查点

<spec-entry category="quality" keywords="folder-size,checkpoint,verification" date="2026-12-05" source="本轮实际检查；docs/evidence/folder-size.md">

实现与运行验收已完成：core pending 预算先 RED 后 GREEN；多选完整统计、重叠去重、目录数、隐藏文件、链接排除和不可读项有回归。列表粗算、Enrichment 配对提交、详情精算、花瓣动画和请求取消均已接通。Windows 占用空间改为实际句柄分配查询，查询失败明确保留不完整状态。

宿主最终 workspace 为 519 passed、0 failed、4 ignored。宿主与 Windows 全目标 Clippy、Windows xwin build 均 exit 0。最终窗口场景 9,022 ms、8 个 marker、passed=true，覆盖刷新、关闭取消及重开重算；加载与完成截图已实际查看。真实 scene 验收使用测试帧推进，不代表原生 VSync 或 Windows GPU 实测。

本轮构建缓存已清理，保留最新宿主 arm64 和 Windows x64 二进制及 Cargo 缓存标记。完整命令、测试失败到修正的过程及目标系统边界见[验证证据](90-evidence.md)。独立提交由当前 work_state 列表 `folder-size-calculation` 记录，不 push；暂停的 Windows 审查与 AI fixture 继续保持暂停。

</spec-entry>
