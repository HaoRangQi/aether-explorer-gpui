# Evidence

## 2026-11-29 最终后续验收

- Otty最小化：同一PID72370/window37886，旧目录打开调用后窗口不可见；应用reopen后同窗口可见且标签数量未变。原生fixture RED/GREEN：`docs/evidence/terminal-reopen-{red,green}.log`；后者显式运行被默认忽略的桌面集成测试，连续两次通过。
- 完整最新检查：`/tmp/aether-final-fmt.log`、`/tmp/aether-final-tests.log`（169通过/0失败/1原生fixture默认忽略）、`/tmp/aether-final-clippy.log`（-D warnings），均exit0。
- grid50%边界与三模式缩放：`zoom-floor-final.json` 7组通过；`zoom-floor-reload-final.json` 独立进程读回通过，截图 `zoom-floor-final-captures/zoom-grid-200-minimum.png` 已查看（旧截图命名保留，实际grid下限为50）。
- 原生面板与自选名称：`native-picker-name-final.json` passed=true；布局：`layout-final.json` passed=true。原生选择确认不在自动覆盖中。
- 签名正常包、旧包和SQLite备份：`terminal-reopen-product-package.json`。正常产品无visual-test runner，`codesign --verify --deep --strict` exit0。
- PID54356默认profile启动，window114196 onscreen=true，实际截图 `terminal-reopen-product-native.png` 已查看；启动日志无错误。`terminal-reopen-product-restart.json` 记录窗口/签名/只读配置结果。
- `grid60-settings-api.log`：Settings API只改gridZoom70→60，revision56→57；正常产品读回grid60/list70/column70，Otty原路径保持。
- 笔记tree/format/archive校验通过（4/4/0）。源码diff whitespace检查通过；全树diff检查另有前序 `feature-coverage.csv` 两行CRLF提示，未改动该既有证据。

## 前序缩放验收

- 设置2项：`cargo test -p aether-core --test settings_validation file_view_zoom --locked`，先缺字段/未知字段RED，新增schema后GREEN。
- 模式/步进/滚轮规则3项：`cargo test -p aether-gpui view_zoom --locked`，GREEN。
- 真实+键：`view-zoom-red.json`为未接线RED；`view-zoom-first-green.json`为同事件GREEN。
- 最终缩放回归：`docs/evidence/view-zoom-accept-final2.json`，7组PASS。包含三模式真实按键/滚轮/普通滚动/边界/几何/选区/锚点，两级分栏，输入焦点和modal/sidebar scope，设置steppers/reset/disabled边界，以及新窗口读回。
- 独立进程读回：`view-zoom-process-reload-final2.json` PASS。
- 标准15项和界面专项16项：`view-zoom-standard-final2.json`、`view-zoom-polish-final2.json` PASS。
- `cargo test --workspace --locked`：157 passed，0 failed，`view-zoom-workspace-final.log`。
- fmt和正常产品Clippy `-D warnings`：exit0，`view-zoom-clippy-final.log`。visual-test Clippy额外发现三个已有unit let绑定，机械移除后复查。

图片在 `docs/evidence/view-zoom-accept-final2-captures/`，包括设置页、70%/200%的三模式、两级Miller。实际签名/产品重启结果在最终报告追加；当前不以runner通过替代正常产品启动。
