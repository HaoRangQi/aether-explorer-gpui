# 从水波材质开始写 Aether 插件

其他可选组件：[AI 请求与响应适配](ai-codecs.md)和[远程目录筛选](remote-visibility.md)。API 0.3 / 0.4 的材质和行为合同保持不变。

## 先装包，看三个独立插件如何组合

1. 在「设置 → 插件 → 我的插件 → 安装插件…」依次导入 `ripple.json` 和 `ripple.aether-plugin`。若已启用「壁纸折射」，先禁用该材质，保留计算组件即可。水波的对应服务可用后，「外观 → 表面材质」才出现「水波」选项。
2. 在「壁纸与背景」启用并选择一张图片。回到「表面材质」，选中「水波」，打开 Liquid Glass，把「波纹强度」设为 42%。系统开启减少透明度或提高对比度时使用实体表面。
3. 导入 `soften.aether-plugin`。柔光环绕将传给算法的强度减半，滑杆仍显示你选的 42%。再导入 `dusk.aether-plugin`，切换浅色和深色，观察明暗与高光变化。两包也能一起处理原生玻璃。
4. 停用暮色代理，柔光仍然有效。停用水波光场，来源按钮、「波纹强度」及其搜索结果一起消失。重新启用光场，原值恢复。

SDK 压缩包中的可安装文件在 `packages/`。源码目录 `examples/plugin-ripple`、`plugin-refraction`、`plugin-soften`、`plugin-dusk` 各有独立 `Cargo.toml`、锁文件和清单。修改 `plugin-ripple/src/lib.rs` 中横向位移的 `12.`，即可试验自己的波纹。想保留两版时，另取清单 ID，并相应修改材质的 `pluginId` 和材质 ID。

## 在 SDK 解压目录构建

本机验证使用 Rust 1.99.1、`wasm32-wasip1` 和 `cargo-component` 0.21.1。SDK crate 版本为 0.1.0，清单 `apiVersion` 对应 WIT 接口版本。首次使用可执行下面的安装命令。

```sh
rustup toolchain install 1.99.1 --profile minimal
rustup target add wasm32-wasip1 --toolchain 1.99.1
cargo +1.99.1 install cargo-component --version 0.21.1 --locked
```

在 SDK 根目录执行以下命令。`bin/aether-plugin` 是随包提供的 Apple Silicon 工具。

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo +1.99.1 component build --locked --release --manifest-path examples/plugin-ripple/Cargo.toml
mkdir -p local-ripple
cp examples/plugin-ripple/aether-plugin.json local-ripple/
cp target/wasm32-wasip1/release/sample_ripple.wasm local-ripple/plugin.wasm
bin/aether-plugin pack local-ripple --output local-ripple.aether-plugin
bin/aether-plugin validate local-ripple.aether-plugin
bin/aether-plugin inspect local-ripple.aether-plugin
```

其余三份源码对应 `aether_plugin_refraction.wasm`、`sample_soften.wasm`、`sample_dusk.wasm`。打包时使用各自目录的清单。更新同 ID 的包需要重新审阅。

## API 0.3.0 · 表面算法

<spec-entry category="arch" keywords="Wasm,geometry,surfaceField" date="2026-12-15" source="sdk/aether-plugin-sdk/wit-v03/plugin.wit, crates/aether-plugin-protocol/src/ipc.rs">

启用 SDK feature `surface`，实现 `v03::Guest`，调用 `export_surface_plugin!`。清单 v2 使用 `contributes.surfaceField.id` 声明服务。材质 `surfaceField.pluginId` 和 `serviceId` 必须同时匹配。调色、色散、滑杆名称及预设由材质声明。代码组件不接收壁纸像素、路径或文件权限。

`field` 接收逻辑宽高、圆角半径、0–1 强度和两条不等距采样轴。依次遍历 y 和 x，返回 97 × 97 组 `[dx, dy, light]`，共 28,227 个 `i16`。位移的一个单位是 1/256 逻辑像素，亮度为 0–32,767。幅面、长度和通道不合法时放弃结果。宿主做插值、遮罩、壁纸采样、颜色合成和对比度检查。每个窗口的绘制预算为 128 MiB，单次工作软截止为 250 ms。

完整的逻辑 / 采样单位、边缘加密坐标、固定点范围、调用与撤销、错误和迁移责任见[渲染算法接口设计](rendering-algorithms.md)。

</spec-entry>

## API 0.4.0 · 行为重载与环绕

<spec-entry category="arch" keywords="behavior,around,proxy,replace" date="2026-12-15" source="sdk/aether-plugin-sdk/wit-v04/plugin.wit, crates/aether-plugin-runtime/src/behavior.rs">

启用 SDK feature `behavior`，实现 `v04::Guest`，调用 `export_behavior_plugin!`。清单 v2 的 `contributes.behaviors` 是非空数组。每个目标在同一包内只声明一次。例子见 `examples/plugin-dusk/aether-plugin.json`。行为和几何组件都使用空 `capabilities`，各自独立打包。

| 目标 | WIT 输入与输出 | 有效值 |
| --- | --- | --- |
| `window.material.v1` | `Value::Window` | `effect` 为 0 清透、1 常规、2 模糊。`radius` 为 0–64，模糊时为 0 |
| `surface.style.v1` | `Value::Surface` | `strength`、`rim` 为 0–100，`dispersion` 为 0–15，`saturation`、`brightness` 为 0–200 |

`enter(dark, input)` 收到当前主题和上一层传入的值。`priority` 为 −128 到 127，数值大的外层先进入，同优先级按包 ID 升序。`replace` 总在末端，每个目标最多启用一个替代包。

| `mode` | 允许的返回值 | 后续调用 |
| --- | --- | --- |
| `around` | `Decision::Forward(value)` | 调用下一层，返回后执行本层 `leave` |
| `proxy` | `Forward` 或 `Finish(value)` | 每次按输入决定转交还是直接返回 |
| `replace` | `Finish(value)` | 替代默认实现，结果交给外层 |

每个转交的层只执行一次 `leave(dark, input, output)`。`input` 是该层进入时的原值，`output` 是内层结果。按相反次序退出。直接返回的层跳过自己的 `leave`。没有替代或提前返回时，默认保留传入的材质参数。主题和参数变化时后台重算。失败时恢复原始材质参数，并在设置中提示。启动预算共 30 秒，每次整条链限时 250 ms。包更新和停用会撤销旧实例，迟到的响应不会覆盖新链。

API 0.4 只开放表中两个版本化目标。API 0.6 的目录行为使用独立的 WIT 和文件名权限。组件不能调用网络、系统窗口句柄或任意应用函数。系统无障碍偏好始终优先。

</spec-entry>
