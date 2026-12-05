# 移植与保全检查点

<spec-entry category="quality" keywords="liquid-glass,checkpoint,archive" date="2026-12-05" source="本轮实现与验证；docs/evidence/windows-liquid-glass.md">

- 已完成：冻结源和差异梳理、Settings RED→GREEN、壁纸流水线与三个真实表面、设置 UI、平台无障碍策略和原生来源互斥。
- 已完成：63 个原始研究/证据附件原路径迁入，108 文件去向台账、7 提交 bundle、独立基线恢复、参考算法测试和索引合并。
- 已完成：宿主 workspace 505 passed、宿主与 Windows 全目标 Clippy、Windows PE32+ 交叉构建、脚本回归。
- 已完成：最终真实宿主窗口探针 passed=true，12,578 ms，7 个 marker；覆盖三表面、浅深主题、范围、resize、输入、设置、标签分离继承、真实关闭资源归零及失败回退。最终设置截图无错误条，可视 feature Clippy 也为 exit 0。
- 已完成：文档 gate、fmt 与 diff whitespace 检查；构建缓存清理后只保留 macOS/Windows 最新验证二进制各一份，target 为 387,460 KiB。
- 无漂移：没有 merge/cherry-pick 源分支、删除源分支、改动源工作区或恢复已暂停的 Windows 原生 CI 修复；没有改文件操作或重写 AppKit owner。

恢复入口：[当前证据](../../../evidence/windows-liquid-glass.md)、[研究归档](../../../research/liquid-glass/archive/README.md)、`liquid-glass-windows` 工作清单。目标基线仍为 `69390c7`，当前变更在本任务提交中保存；未获新的 push 指令，不推送。

Windows 原生桌面仍是后续环境依赖：DirectX 像素/驻留、混合 DPI、多屏和系统偏好动态切换。源历史 T07–T11 未完成状态保持可追溯，不合并为当前分支通过。

</spec-entry>
