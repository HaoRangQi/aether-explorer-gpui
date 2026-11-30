# 菜单表面与级联窗口边界 - Reflection

Goal满足本次截图反馈。根因停在共享MenuPopup：父方向错误决定子菜单可用高度。修复和退役同处完成：删除submenu_need/column_inset的父方向耦合，子菜单以窗口约束；无第二浮窗owner、fallback或配置迁移。保留现有Popover外部关闭、焦点与完整点击包围盒。

原生布局探针会记录被clip裁掉的元素，初版坐标检查错误通过；实际第六App点击作为RED→GREEN验收，短列表末项点击补齐。后续同类检查须验证实际可交互。

架构对齐：沿用现有popup owner及DESIGN。menu.rs从2841到2834行，净减少7行；测试runner增加96行，源码没有新增重载owner。无需本轮拆分或新ADR，原Agent Note已就地同步。置信度B：产品主路径、渲染和回归直接覆盖；上游独立套件缺测试素材和既有类型错误，安装后AX未检查，缺口已记录。
