# 壁纸独立开关 - Checkpoint

- Task ID: 2026-12-07-wallpaper-toggle
- Current todo: 先RED，再最小生产修改与真实Window回归
- Active slice: toggle-contract
- Blocked on: none
- Next step: 完成wallpaperEnabled持久化、共享开关、加载取消和玻璃停用

## DriftCheckDraft

- Scope status: 沿用户追加完成独立开关；Finder 服务另做只读评估
- Compatibility status: 默认 true；URL/blur 和原生玻璃保持；Settings CAS 与工作台原 owner
- Retirement status: 关闭不再通过移除实现；移除仍明确清空
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: macOS build32交付与用户原profile重启
- Active slice: macos-delivery
- Completed todos:
- Settings18与Workbench16通过
- 真实开关4与独立重启2检查通过；普通与玻璃开关画面实看
- GPUI库263与Clippy通过
- Evidence refs:
- /tmp/aether-build32-ui-latest.json
- Blocked on: none
- Next step: 相关真实Window回归、release签名与双启动后替换用户当前应用

## Checkpoint Update

- Current todo: 归档、产物退役和中文提交推送
- Active slice: delivery-closeout
- Completed todos:
- 34项Core、263项GPUI、7场景38markers、Clippy/fmt与release通过
- build32签名包双启动及用户原profile20:26重启通过，PID47065
- Finder Services只读评估完成，可接入公开AppKit系统服务
- Evidence refs:
- docs/evidence/plugin-platform/build32-checks.json
- docs/evidence/plugin-platform/build32-user-startup.json
- Blocked on: none
- Next step: 保留build32运行并完成文档提交推送，交付Services结论

## Checkpoint Update

- Current todo: done
- Active slice: completed
- Completed todos:
- build32壁纸开关、测试、签名包、用户原profile重启及证据归档完成
- 旧产物1639个普通文件精确退役，build31 ZIP退役，当前文件与目录保留
- Evidence refs:
- docs/evidence/plugin-platform/build32-checks.json
- docs/evidence/plugin-platform/build32-user-startup.json
- Blocked on: none
- Next step: 当前切片结束；用户追加的设置搜索与跳转另由root实施
