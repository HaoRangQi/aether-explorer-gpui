# 2026-11-27 设置左对齐与新图标预览

## 范围

接续最后的用户要求：应用设置导航左对齐，采用独立新图标，重新编译并启动给用户查看。其余核心功能、安全审查和迁移验收继续沿用原有未完状态。

## 候选

- 设置导航：244dp宽、48dp等宽行、12dp水平padding与图文gap，MaterialButton左对齐，固定20dp图标槽，标签与完整辅助功能名称保留。
- 应用图标：薄荷青底，鸢尾紫的两片折页构成A，横向折面呼应文件夹。新矢量源为`packaging/macos/generate-icon.swift`，预览`packaging/macos/icon.png`，打包继续消费原路径`packaging/macos/icon.icns`。
- 图标用AppKit/CoreGraphics直接从矢量渲染十个原生尺寸，再用系统iconutil生成ICNS。图像服务的透明底调用返回400，未采用该服务产物或切换到外部API。

## 已有检查

- `rustfmt --edition 2024 --check crates/aether-gpui/src/views/settings.rs`：退出0。
- Swift矢量生成与`iconutil -c icns`：退出0；实际查看1024px图标。
- ICNS容器长度、块边界与128/256/512/1024资源存在性断言：退出0。
- 编译：`scripts/build-app.sh --debug`成功；dev编译3m17s，候选签名验证后替换应用，清理4.2GiB编译产物。日志`preview-alignment-build.log`。
- 最终bundle再次执行`codesign --verify --deep --strict`：退出0；包内图标与当前源ICNS直接字节比较一致。
- 实际启动PID53441，原隔离profile `/tmp/aether-gpui-user-preview-20261127`，无capture或自动退出参数。
- CUA读取实际应用AX，发送Cmd+,，随后实际AX与原生截图显示设置页：七个导航项从“外观”到“关于与更新”均左对齐；图标和标签分别成列，选中背景等宽。中文现场视觉验收通过。
- 应用窗口留在设置页，用户可直接查看。未执行英文运行时切换；本slice不宣称完成英文或全部功能验收。

## 边界

此视觉预览不改变文件、凭据、AI、数据库或远程访问边界。整体验收仍包含尚未关闭的核心P1、功能消费者与外部模型安全审查；本记录只据实际运行结果关闭此次预览请求。
