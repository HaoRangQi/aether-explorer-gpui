# Shift 范围选择验收

状态：已验收。共享文件勾选框现在把 Shift 修饰键传给既有 `Selection` 范围算法，未新增第二套选择状态。

- build 47 隔离真实 Window 场景：`/tmp/aether-build47-final-shift-selection.json`，7 个 markers 通过，覆盖列表、网格、Miller、筛选、降序、键盘范围和双栏。
- Core／GPUI 回归：`cargo test --workspace --locked --offline` exit 0；`cargo test -p aether-gpui --lib --locked --offline` 为 284 passed；Clippy、fmt 和 docs 门禁 exit 0。
- build 48 包：[`build48-checks`](../../../evidence/plugin-platform/build48-checks.json)、[`build48-macos-package`](../../../evidence/plugin-platform/build48-macos-package.json)。

兼容边界：普通单项勾选、表头全选、三视图目录打开和持久设置保持；Windows 仅完成源码合同与测试，未做 Windows 原生 GUI 验收。
