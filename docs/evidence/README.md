# 验证证据

本目录保存有明确候选和时间边界的结果。当前本地预览为 **0.1.0 build 7**，对应修复代码与本清单一同提交；整体产品状态和未关闭事项见[STATUS](../STATUS.md)。旧报告中的PID、配置revision、绝对路径和“当前”只表示原采样时点。

## 当前候选

| 内容 | 报告 |
| --- | --- |
| 测试、原生检查、格式与Clippy汇总及验证边界 | [window-landing-verification.json](window-landing-verification.json) |
| 正常产品、签名、ZIP、配置保留及启动状态 | [window-landing-product-delivery.json](window-landing-product-delivery.json) |
| 未修复代码的回弹复现 | [window-landing-red.json](window-landing-red.json) |
| 文件区、侧栏、标题品牌区落点，离开标签栏、取消与合并 | [window-landing](window-landing-final-targeted.json) |
| 标签重排、拆窗、跨窗转移、模态拒收与所有权回归 | [tab-windows](window-landing-final-tabs.json) |
| 标准流程与界面回归 | [standard](window-landing-final-standard.json)、[polish](window-landing-final-polish.json) |

这些报告支持本批184项工作区测试与61项原生派发检查通过，不代表迁移清单的全部功能已验收。真实鼠标、跨屏与全屏等系统输入验收仍待补齐。上游Material独立lib测试的既有缺失素材和类型错误边界继续保留。build 6菜单候选的[汇总](menu-placement-verification.json)及所属原生结果保留为历史证据。

## 代表截图

| 观察对象 | 保留的实际渲染 |
| --- | --- |
| build 7非标签区落点与真正标签栏合并 | [非标签区目标](window-landing-final-targeted-captures/non-strip-release-target.png)、[标签合并后](window-landing-final-targeted-captures/actual-strip-merged.png) |
| build 6贴顶长列表，浅深色 | [深色紧凑](menu-placement-final-open-with-placement-captures/cascade-top-dark-compact.png)、[浅色](menu-placement-final-open-with-placement-captures/cascade-top-light.png) |
| build 6贴顶短列表，管理入口完整可见 | [深色紧凑](menu-placement-final-open-with-placement-captures/cascade-top-dark-compact-short-list.png)、[浅色](menu-placement-final-open-with-placement-captures/cascade-top-light-short-list.png) |
| build 6真实应用图标 | [窄窗口管理框](menu-placement-final-open-with-icons-captures/app-icons-dialog-dark-compact.png) |
| 历史build 3分类与设置层次 | [分类](category-settings-delivery-captures/categories-images.png)、[设置](category-settings-delivery-captures/settings-light-appearance-1200.png) |
| 历史普通提示与终端恢复 | [倒计时](notice-final-captures/notice-countdown-middle.png)、[终端恢复后的产品窗口](terminal-reopen-product-native.png) |

上表之外还保留被历史Markdown报告直接引用的少量截图，具体以清单为准。截图支持其对应候选的观察，不以历史截图证明当前实现。

## 保留规则

[manifest.json](manifest.json)是Git入库清单：`currentReports`列出build 7最终报告，其余`assets`是历史报告、表格和选定图像。顶层紧凑JSON包含RED、诊断、中间GREEN及交付快照，保留它们用于追溯，不能把文件名含`final`或`passed`当成跨候选结论。`IMPLEMENTATION-STATE.json`明确为2026-11-27历史快照，当前入口已迁至STATUS。

原始截图流、AX树、日志、临时profile、数据库、应用包和下载物仍留在本机。`.gitignore`默认忽略新产物；保留JSON或图像时，先人工检查内容，再用`git add -f`明确加入，并同步清单。已有历史报告引用的原始日志以本地路径标注，不伪装成检出后可用的链接。本轮没有删除原始证据。

在项目根目录运行：

```sh
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
```

检查器只验证Git中的文档相对链接、证据清单完整性、JSON语法和Aegis索引路径；不访问外网、不启动应用，不判定报告结论是否充分。它使用Git索引识别入库内容，新增文档及证据须先暂存。本地`check.sh`和CI均在Cargo检查前运行这两条命令。
