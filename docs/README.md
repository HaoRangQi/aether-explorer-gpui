# 文档入口

看当前交付和封版缺口，请从 [STATUS](STATUS.md) 开始。安装见[中文 README](../README.md#快速开始) 或 [English README](../README.en.md#quick-start)。

## 按任务查找

| 要做的事 | 从这里开始 | 使用边界 |
| --- | --- | --- |
| 下载、校验或升级 | [双平台发行说明](releases/1.0.1-beta.md) · [Windows 说明](windows.md) | 按标签、打包提交和摘要核对，不以开发分支代替公开包。 |
| 整理文件和调整偏好 | [使用指南](usage.md) · [User guide](usage.en.md) | 以 macOS 为例。应用内看“设置 → 操作指南”；开发分支可用 [`s::` 直达设置或指南](usage.md#从文件窗口直达设置开发分支)。 |
| 了解产品或修改交互 | [产品范围](../PRODUCT.md) · [设计约定](../DESIGN.md) · [列表树形评审](research/2026-12-27-list-tree.md) · [Finder 服务](finder-services-feasibility.md) | 产品定位、实际交互与调研建议分别维护。 |
| 开发插件 | [开发指南](plugins/README.md) · [SDK 与 WIT](../sdk/README.md) · [独立示例](../examples/README.md) | 先选声明式包或代码组件，再核对 API、权限与平台打包差异。 |
| 构建与发布 | [发布、更新和回退](release.md) · [Windows 原生构建](windows.md) | 区分开发包、社区签名和正式发行，发行说明按版本保留。 |
| 维护官网 | [双语文案与下载区](site-i18n.md) · [截图槽位](site-images.md) | 同步静态中文、双语字典、下载目标和读屏提示。 |
| 评估迁移范围 | [迁移手册](migration/README.md) · [逐项功能覆盖](evidence/feature-coverage.md) | 旧规格作为对照；源码路径、已有证据与实机验收分开看。 |
| 查找验证依据 | [证据目录](evidence/README.md) · [升级与专项](evidence/2026-12-25-community-and-draft.md) · [大目录响应](evidence/directory-responsiveness.md) | 先看采样时间、机器、提交和方法，再引用结果。 |
| 追溯决策与历史版本 | [Aegis 工作区](aegis/README.md) · [索引](aegis/INDEX.md) · [历史交付](STATUS-history.md) · [研究目录](research/README.md) | 计划、原型、已结束的等待与历史进程不是当前指令。 |
| 核对授权与来源 | [项目许可证](../LICENSE) · [第三方声明](../THIRD_PARTY_NOTICES.md) | 上游、SDK 与示例分别按各自许可处理。 |

## 变更时同步哪些文档

**用户操作改变时，先从应用里走一遍。** 在[内置操作指南](../crates/aether-gpui/src/views/settings/guide/content.rs)给出最短步骤、限制与失败后的选择，标题应能被搜索。两份使用指南补完整例子，区分开发分支和已发布版本。涉及语言包的更新见[翻译规则](plugins/language-and-menu-plugins.md#编写语言包)。快捷键以运行时绑定为准。

跨入口的关键步骤登记在 [`GUIDE_TASKS`](../scripts/check-docs.py)：同一条记录关联应用内标题、两份手册的章节和关键字。改名或调整操作时一起更新。自动检查覆盖这些明确登记的任务；用 `operation-guide` 检查展开和实际按键，用 `settings-search` 检查键盘、点击、滚动和高亮。

1. **行为或接口改变**：按影响范围同步中英文 README 和使用指南、DESIGN、所属决策及平台或插件指南。改变决策时保留旧理由和替代关系；示例同步可执行命令与依赖。研究材料只补时间边界和后续去向。
2. **验收完成**：更新 STATUS、[证据首页](evidence/README.md)及[清单](evidence/manifest.json)。记录验证对象、结果、未覆盖项和复验条件。当前报告列入 `currentReports`，被替代时移入 `historicalReports`；两组不重叠，文件都保留在 `assets`。已结束任务的文字检查点、JSON 与恢复提示保持一致。
3. **公开版本切换**：新增对应版本发行说明，更新双语 README、官网下载入口、发布指南、STATUS 和清单。未经发布的行为单列；旧证据、失败与原始采样值不回填为新结果。
4. **新增资料**：补入口与相对链接。Aegis 子目录的文档逐一登记索引；新增证据逐项登记并暂存。真实配置、数据库备份、安装包和原始截图流留在本地。

## 提交前离线检查

在仓库根目录只暂存本次要入库的文件后运行：

```sh
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 -B scripts/check-docs.py
python3 -B docs/migration/tools/check_docs.py
git diff --cached --check
```

检查器按 Git 索引确定文件范围，读取工作区内容。它不访问外网或启动应用。网页维护另跑[官网本地测试](site-i18n.md)，签名、更新与系统交互仍需对应环境的验证。历次调整见[文档治理记录](evidence/documentation-governance.md)。
