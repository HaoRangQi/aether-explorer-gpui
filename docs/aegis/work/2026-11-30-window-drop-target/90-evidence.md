# 整窗拖动非标签区落点修复 - Evidence

## 直接证据与命令

- RED：`docs/evidence/window-landing-red.json`在生产修复前记录file-area松手frame从新落点恢复原值；错误包含两组实际几何。
- GREEN：`window-landing-final-targeted.json` 7项；`window-landing-final-tabs.json` 20项；`window-landing-final-standard.json` 15项；`window-landing-final-polish.json` 19项。均为隔离profile、签名QA包的实际GPUI事件派发。
- `cargo test --workspace --locked`退出0：184通过、0失败、1项既有native-terminal fixture忽略。`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`退出0。`cargo fmt --all -- --check`退出0。
- 正常`cargo build --locked -p aether-gpui`退出0；`window-landing-product-delivery.json`记录build7签名/ZIP与解包签名、准确旧进程退出、正常包启动完成、47项设置和revision94未变。旧包与SQLite备份在本地dist。
- 提交前另直接回读正式包CFBundleVersion=7、codesign退出0、运行进程路径与交付报告一致；没有再次重启。
- 两张精选实际渲染：`window-landing-final-targeted-captures/non-strip-release-target.png`及`actual-strip-merged.png`。源码中临时诊断trace已移除。

## 提交前文档校验

`python3 -B -m unittest discover -s scripts -p test_check_docs.py` 12项通过；`python3 scripts/check-docs.py`链接/精选证据/Aegis索引通过；Note tree及format各9篇通过；Aegis bundle/check通过；`git -c core.whitespace=cr-at-eol diff --cached --check`退出0。仅暂存修复源码、对应回归、文档及精选证据，不纳入应用包/profile或其他诊断流。

## 执行问题与边界

裸debug二进制的完整标签场景曾停滞且无报告，采样为AppKit空闲；仅停止隔离测试进程。改用既有签名QA入口后20项完成。polish首次遗漏`GPUI_A11Y_ACTIVE=1`导致AX名称检查中止，补齐所需环境后同一QA二进制19项全通过；没有修改生产逻辑规避检查。

真实鼠标、跨屏不同缩放、遮挡/悬停置前与全屏目标未全部验收；最近Orca AX读取返回permission_denied，未绕过。原生派发不替代真实系统输入。上游Material独立lib测试的9个缺失素材/2个既有类型错误未在本缺陷重跑，整体迁移与安全/外部集成/发行边界继续保留。置信度B。

历史大transcript未重载；接续摘要只用于定位，交付JSON、测试结果、源码diff和当前版本/进程已直接回读。

## EvidenceBundleDraft

- Artifact key: final-verification
- Type: verification-report
- Source: docs/evidence/window-landing-verification.json
- Summary: 原代码RED回弹，修复后7定向+20标签+15标准+19界面原生派发通过；184项workspace、Clippy/格式、正常build7签名交付通过，真实系统输入边界保留
- Verifier: codex
