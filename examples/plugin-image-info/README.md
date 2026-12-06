# 图像信息

使用公共 experimental SDK 0.1 开发的独立 Component。按实际内容识别 PNG、JPEG、GIF、WebP、BMP，批量输出文件名、格式、宽度、高度、像素数和实际字节数。伪装或缺失扩展名不影响命令的内容识别；预览入口按扩展名匹配。

## 构建、打包和使用

需要 Rust 1.99.1、`wasm32-wasip1` 和 `cargo-component` 0.21.1：

```sh
cargo test --locked
cargo component build --release --locked
```

将 `target/wasm32-wasip1/release/aether_plugin_image_info.wasm` 作为 `plugin.wasm`，连同 `aether-plugin.json`、本说明与 LICENSE 按[公开 CLI 流程](../README.md)打包、校验和检查。

在“设置 → 插件”安装“图像信息”，明确允许读取所选文件并启用。选择一张或多张本地普通图片，打开“插件工作台 → 查看图像信息”。也可将“图像信息表”设为匹配扩展名的数据预览提供方。停用后入口撤销，卸载不影响源图片。

## 边界

- 至多 1024 个文件，每个至多 32 MiB；未知大小同样受读取预算约束。通过 SDK 的选区 token 读取，无任意路径、网络、shell、文件写入或内部 crate 依赖。
- 使用 `image = 0.25.10` 的 header decoder，不解码像素；decoder 分配预算 32 MiB。宽高是编码图像尺寸，不应用 EXIF 旋转，不报告方向、色彩空间或动画帧数。成功表示读到了支持格式的有效头部，不代表所有像素或动画帧完整。
- 单个坏文件、头部不支持、读取变化或超限在该行显示 typed 错误；取消、撤权或输出／进度失败结束调用。不得把错误行称为有效图像结果。
- 每批至多 128 行／96 KiB 文本，总文本至多 8 MiB，单元格至多 16384 UTF-8 字节；不静默截断。进度单位为文件数。

本机测试覆盖五格式、伪扩展名、截断头、多文件错误、已知／未知大小限制、typed 错误、连续批次及进度／发布失败；真实 helper 与应用证据见[插件验收入口](../../docs/evidence/plugin-platform.md)。
