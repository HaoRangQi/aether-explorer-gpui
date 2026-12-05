# 实施证据入口

[逐关记录与实际验收](../../../evidence/liquid-glass.md)。

T00–T06 已通过，最新源码提交为 47443e5。各阶段命令、数值和原始结果见下方 evidence entries 及逐关记录。T07 冻结候选的平台 55 项、GPUI 222 项、默认 all-targets check、visual-test build 和格式检查已通过；独立静态预审 Critical / Important / Minor 均为 0。最终 Native 实际可见性、真实帧与 off 像素兼容尚待宿主解锁后验收；T08–T11 未执行。JSON 与代表图保存在 docs/evidence/liquid-glass/ 并登记 manifest；T11 按明确名单强制加入受忽略证据。继续使用本工作区唯一 target，不替换日常应用。

## EvidenceBundleDraft

- Artifact key: t05-final
- Type: test-and-review
- Source: docs/evidence/liquid-glass.md
- Summary: T05：89 glass/0failed，无 warnings，六文件 fmt/diff 通过；规格与独立质量审查完成、无 findings；提交 5e64530。产品视觉/性能仍待 T06/T09/T10。
- Verifier: /root + /root/t05_quality_review

## EvidenceBundleDraft

- Artifact key: t06-sidebar-first-visual
- Type: native-scene
- Source: /tmp/aether-liquid-glass-proof/t06-sidebar-release/product.json
- Summary: Sidebar-only release first scene passed=true in 697 ms; primary viewed grid refraction and intact foreground. Extended geometry regression remains open; T06 not passed.
- Verifier: primary-agent

## EvidenceBundleDraft

- Artifact key: t06-sidebar-geometry
- Type: native-scene-and-input
- Source: /tmp/aether-liquid-glass-proof/t06-sidebar-stages/product.json
- Summary: Sidebar geometry/input passed=true in 2060 ms: scroll/collapse stable attempts, toggle withdrawal, 900-1200 resize, Cmd-L/Escape. Primary viewed stable and first-frame Material fallback. Toolbar and ActiveTab pending.
- Verifier: primary-agent

## EvidenceBundleDraft

- Artifact key: t06-toolbar-aa-raw-geometry
- Type: native-product-scene
- Source: /tmp/aether-liquid-glass-proof/t06-aa-green/product.json
- Summary: 97项glass通过；product passed=true/1666ms/专属marker；主代理实看圆角暗点消失、Toolbar父圆角干净、网格位移和不透明正文成立
- Verifier: 主代理实际查看最终JSON与原始PNG

## EvidenceBundleDraft

- Artifact key: t06-final
- Type: verification
- Source: docs/evidence/liquid-glass.md
- Summary: T06 223lib/103glass全绿；default4.51s/release2m34s/fmt/diff通过；产品4960ms10markers与5类旧回归，主实看和独立R1复审0findings；提交47443e5
- Verifier: 主代理直接读代码/原始JSON/log及实看图，独立t06_quality_final定向复审

## EvidenceBundleDraft

- Artifact key: t07-native-three-red
- Type: native-runner-red
- Source: /tmp/aether-liquid-glass-proof/t07-red-restore.json
- Summary: 三个专属原生RED：不变设置忽略偏好；applyErr残留effect/透明；native退出后非黑原背景被GPUI setter覆盖。policy855ms/failure784ms/restore1011ms。
- Verifier: 主代理直接读取三个JSON；尚无GREEN结论

## EvidenceBundleDraft

- Artifact key: t07-native-hidden-frame
- Type: diagnostic
- Source: /tmp/aether-liquid-glass-proof/t07-native-root/native-frame-failure.json
- Summary: 真实 App::debug_state：窗口未激活，实际 Hidden，display-link 未 attached，3 个回调待消费；仅定位证据，非验收通过
- Verifier: 主代理直接核对原始 JSON

## EvidenceBundleDraft

- Artifact key: t07-screen-locked
- Type: diagnostic
- Source: /tmp/aether-liquid-glass-proof/t07-native-gui/cua-screen-locked-response.json
- Summary: 精确测试窗三种输入路由均 refused(screen_locked)，frontmost 为 loginwindow；主代理已异步请求解锁，视觉门槛未过
- Verifier: 主代理直接读取最小原始拒绝响应及独立进程回读

## EvidenceBundleDraft

- Artifact key: t07-frozen-checks
- Type: verification
- Source: /tmp/aether-liquid-glass-proof/t07-candidate-checkpoint.json
- Summary: 冻结候选platform55/GPUI222/default4.63s/visual-build18.95s均exit0零warning，主代理读原始日志；父另直接执行fmt/diff均exit0。最终Native视觉仍受screen_locked阻断
- Verifier: 主代理核对原始日志并直接执行格式检查

## EvidenceBundleDraft

- Artifact key: t07-static-quality
- Type: independent-static-review
- Source: docs/aegis/work/2026-12-05-liquid-glass-implementation/t07-quality-review.md
- Summary: T07冻结源码独立静态预审Critical/Important/Minor均0，aligned；最终真实帧、系统合成、off像素与markers未验，宿主只读复查仍screen_locked，T07未过
- Verifier: /root/t07_quality_review独立预审；/root直接读取报告并复查宿主

## EvidenceBundleDraft

- Artifact key: single-app-retention
- Type: artifact-cleanup
- Source: /tmp/aether-liquid-glass-proof/build-cleanup-single-app/result.json
- Summary: 用户要求只保留target根目录单一app；最新T07候选按项目资源签名打包后清除17909个Cargo产物，target仅285516KiB；旧测试app删除，签名及单入口检查通过；T07视觉仍待验
- Verifier: /root直接检查打包、签名、cargo clean和最终目录
