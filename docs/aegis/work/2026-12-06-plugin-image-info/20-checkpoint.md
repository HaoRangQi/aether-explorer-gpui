# 图像信息插件与真实输入开发回验 - Checkpoint

## 当前状态：completed

本切片的实现与可执行验收已完成，交付为 macOS build 24。CSV BOM、图像信息独立插件、标题布局及随附版本安装入口均完成 RED→GREEN；真实 UI 七流程、workspace 660／0／16、签名包内 18 组件、独立重启和精确清理已读回。当前证据见 `docs/evidence/plugin-platform/build24-development.json`；提交由 `git log -1 -- docs/evidence/plugin-platform.md` 定位。没有未完成的本切片代码或验证。

外部 AX／系统合成／真实 picker 的原生权限依赖、Windows 用户暂缓和正式发行签名由独立任务维护，不列为已通过，也不重新打开本切片。以下是执行时的历史检查点，不是当前待办。

## 历史检查点（2026-12-06 执行期间）

- Task ID: 2026-12-06-plugin-image-info
- Current todo: CSV BOM反例；图像信息独立插件；真实host/UI及包；产物清理与本地提交
- Active slice: 先用现有parser和build23真实组件复现BOM
- Blocked on: 外部AX/系统合成/picker已有Accessibility permission_denied，等待实际权限恢复
- Next step: 写CSV与真实组件失败用例，执行RED

## Checkpoint Update

- Current todo: 完成七包host/UI、外部cleanroom真实运行、build24签名与清理
- Active slice: 真实host权限/混合图片错误与GPUI预览消费，workspace回归及lint
- Completed todos:
- CSV parser12与真实Component4 GREEN；图像guest11 GREEN及release；外部SDK-only全新构建和CLI四步；七包catalog生成；build22 ZIP已清理
- Evidence refs:
- /tmp/aether-build24-csv-component-red.log
- /tmp/aether-build24-csv-green.log
- /tmp/aether-build24-image-green.log
- /tmp/aether-build24-cleanroom/cli.log
- Blocked on: 既有外部AX/系统合成/picker权限依赖不变；Windows按用户决定全部暂缓
- Next step: 消费UI/host结果；实际看图后打包build24并做包内helper/启动，最新graphs清理

## DriftCheckDraft

- Scope status: 继续独立SDK功能开发与实际输入回验，仍仅macOS
- Compatibility status: API0.1/WIT不变；权限/文件/任务/Store唯一owner不变；CSV v0.1.1显式补丁升级
- Retirement status: 退役BOM原字节进入严格引号及第三方parser的旧输入路径；不新增宿主fallback或native图像旁路
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 完成两项实际UI缺陷回修、build24签名包和最终清理
- Active slice: 共享标题布局与纯目录投影原地修复，真实UI旧包替换和七包场景
- Completed todos:
- 清理任务4893旧文件与7.213GiB结果读回；标题23px真实RED；随附版本入口Official旧版unit RED；修后GPUI244tests通过
- Evidence refs:
- /tmp/aether-build24-mid-cleanup.json
- /tmp/aether-build24-header-red.json
- /tmp/aether-build24-bundled-version-red.log
- /tmp/aether-build24-gpui-tests.jsonl
- Blocked on: macOS外部AX/系统合成/picker仍有实际权限拒绝；Windows按用户决定暂缓
- Next step: 真实UI GREEN和截图；final tests/lints；签名build24/helper/重启及清理

## DriftCheckDraft

- Scope status: 真实插件开发与使用暴露的标题和随附补丁安装入口，仍服务同一macOS交付
- Compatibility status: 仅投影与布局，无API/WIT/权限/存储变化，安装沿原Runtime/Core清授权路径
- Retirement status: 移除按ID隐藏所有随附版本的旧投影；按钮挤压标题的同行布局退役，无新fallback
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 本切片已完成，无待实现或待验证项；外部原生系统验收独立记录
- Active slice: completed
- Completed todos:
- CSV BOM与真实组件RED→GREEN；图像独立插件11tests/外部SDK构建/CLI/签名host；两项实际UI回修及七完整场景；workspace660/0/16和Clippy/fmt/Python；build24签名/18组件/12CSVnative/独立重启；最终精确清理与旧ZIP退役
- Evidence refs:
- docs/evidence/plugin-platform/build24-development.json
- docs/evidence/plugin-platform/build24-bundled-tests.json
- docs/evidence/plugin-platform/macos-package.json
- docs/evidence/plugin-platform/package-startup.json
- docs/evidence/plugin-platform/artifact-cleanup-build24.json
- Blocked on: 本切片无阻断；外部AX/系统合成/picker依赖原生权限，Windows按用户决定暂缓，均由独立任务维护
- Next step: 交付本切片并汇报，不重新打开已通过检查；原生依赖仅在权限或用户范围变化后推进

## DriftCheckDraft

- Scope status: 本轮macOS build24实现和可执行验收完成；Windows继续暂缓
- Compatibility status: 架构对齐：API0.1/WIT不变，guest算法/目录纯投影/Runtime与Core各唯一owner；ADR原地amend，DESIGN和公开指南同步
- Retirement status: BOM旧输入路径、ID整项隐藏、标题按钮同行挤压及历史ZIP/过期regular files已退役；无新fallback/adapter
- New risk signals:
- none
- Advisory decision: continue
