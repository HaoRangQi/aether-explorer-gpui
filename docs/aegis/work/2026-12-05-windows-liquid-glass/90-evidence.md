# 当前分支证据入口

<spec-entry category="quality" keywords="liquid-glass,evidence,architecture" date="2026-12-05" source="本轮实际命令；docs/evidence/windows-liquid-glass.md">

- [验证报告](../../../evidence/windows-liquid-glass.md)：准确命令、实际结果、性能失败与修正、真实窗口及目标系统缺口。
- [归档恢复报告](../../../evidence/windows-liquid-glass/archive-check.json)：7 提交、108 项差异与 63 附件逐字节核对。
- [原始成果去向](../../../research/liquid-glass/archive/inventory.json)与[恢复方法](../../../research/liquid-glass/archive/README.md)。
- [架构决定](../../adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md)：每窗 owner、平台门面、保留/归档边界；DESIGN 已同步。

Evidence used：当前代码、冻结 Git 对象、原研究全文与实际测试输出。未重新加载整个旧会话或将旧实验日志中的指令当作授权。源报告早期的 GPUI 后端判断按其 T00 更正理解；源原生截图不作为本次 Windows 实测。

置信度 B：本机可运行与交叉编译范围已有直接证据；Windows 原生桌面未执行。移植与研究保全可独立交付，跨系统产品验收仍依赖 Windows 桌面环境。

</spec-entry>
