# 用独立算法替换 Aether 的表面绘制

修改水波插件的位移公式，重新打包并安装，就能在同一个 Aether 程序里换掉折射算法。无需修改宿主或申请壁纸读取权限。构建、安装和组合的入口见[从水波材质开始写插件](surface-and-behavior.md)。本页给出 API 0.3 的完整数据合同、运行边界，以及算法迁移后的职责。

<spec-entry category="arch" keywords="rendering,surfaceField,geometry,WIT,lifecycle,migration" date="2026-12-15" source="sdk/aether-plugin-sdk/wit-v03/plugin.wit；crates/aether-plugin-protocol/src/ipc.rs；crates/aether-plugin-runtime/src/surface.rs；crates/aether-gpui/src/views/glass/pipeline.rs">

## 材质选算法，框架持有调用和回收

```text
材质 JSON ── 精确绑定 pluginId + serviceId ── 有效材质快照
                                                   │
                              窗口可见、来源和系统策略允许
                                                   │
                   PluginService ── 独立 helper / Wasmtime
                                                   │
                             API 0.3 field：几何 → 位移和高光
                                                   │
                        IPC 校验 → 网格插值 → 壁纸采样与合成
                                                   │
                            原有预算 / latest-only / 纹理组
```

一个代码包声明一个 `contributes.surfaceField.id`。不同包可以同时安装、启用；当前窗口使用所选材质指定的包和服务。比如 `sample.water` 绑定 `sample.ripple / waves`，默认壁纸折射绑定 `example.refraction / lens`。`example.refraction` 是官方目录中可独立安装的代码包，身份不授予额外权限。

对应代码包未启用、服务 ID 不匹配或父材质不可用时，来源、滑杆、依赖色卡与搜索项一起撤回。原选择、强度、颜色和子槽配置保留。重启用后重新解析同一快照；安装顺序不影响依赖的最终可用性。材质清单和组合规则见[材质插件格式](material-plugins.md)。

## WIT 输入只含逻辑几何

公开 world 为 `aether:plugin@0.3.0 / surface-plugin`，Rust SDK feature 为 `surface`。

```wit
export activate: func();
export field: func(
    width: f64, height: f64, radius: f64, strength: f64,
    xs: list<f64>, ys: list<f64>
) -> list<s16>;
export deactivate: func();
```

| 输入 | 单位与范围 | 用法 |
| --- | --- | --- |
| `width`、`height` | 逻辑像素，均至少 2 | 当前量化表面的幅面，不是壁纸原图尺寸 |
| `radius` | 逻辑像素，0 到短边的一半 | 宿主已限制后的圆角半径 |
| `strength` | 0–1 | 当前范围 / 强度参数，经过行为链处理后的值 |
| `xs`、`ys` | 各 97 个逻辑坐标 | 两端对齐采样像素中心，中心对称且边缘加密 |

坐标原点在表面左上角，x 向右、y 向下。插件不收到表面的窗口位置、壁纸像素、路径、文件 token、窗口句柄、时间或主题对象。平移、颜色合成和实际窗口裁切属于宿主；明暗与样式可通过材质的浅深配置和 API 0.4 行为链调整。

`strength=0` 的含义由算法定义：水波返回零位移和零高光；默认透镜取消主体起伏但保留边缘折射。关闭材质使用 `enableLiquidGlass`，不以零强度替代停用。API 0.3 没有逐帧时间输入；水波是静态空间场，不承诺动画。

### IPC 和 WIT 的单位不同

`SurfaceSpec.width/height` 为量化后的采样像素数；`scale` 为每逻辑像素的采样数乘以 1,000,000，允许 500,000–2,000,000。`radius` 和 `range` 也使用百万分之一单位。helper 将其转换后才调用上述 WIT；插件无需自行猜测 backing scale。

内置的三个槽与最多八块可见皮肤透镜共用 1,000,000 个采样点，不按区域叠加预算。当前产品将折射采样 scale 限制在 0.5–1.0，保留实际窗口的原生几何；大窗先降低采样率，最小比例仍超限的槽不进入折射流水线。协议允许的 2.0 不等于产品默认开启 2× 折射。

### 按宿主给出的坐标采样

每条轴以首尾实际像素中心为端点。左半轴分三段，每段 16 个间隔：距边缘最多 8 px、再到最多 48 px、最后到中点；短轴按可用半长压缩这些段。右半轴镜像。直接遍历 `ys` 再遍历 `xs`，不要按均匀 97 等分重算坐标。

## 输出是 97 × 97 个固定点三元组

返回值必须恰有 `97 × 97 × 3 = 28,227` 个 `i16`。节点 `(ix, iy)` 的起始下标为 `(iy * 97 + ix) * 3`。

| 通道 | 编码 | 含义 |
| --- | --- | --- |
| `dx` | 1/256 逻辑像素，−128 到 127.99609375 | 壁纸采样位置的横向位移 |
| `dy` | 同上 | 壁纸采样位置的纵向位移 |
| `light` | 0–32,767，映射到 0–1 | 当前节点的高光强度，再乘材质的 `rimLight` |

公式结果先按上述单位量化；位移超出 `i16` 表示范围时在插件内限制。`light` 不得为负。宿主双线性插值位移和高光，自己计算圆角 coverage。红、绿、蓝采样位移分别乘 `1 + dispersion`、`1`、`1 − dispersion`，随后应用当前 tint、alpha、saturation、brightness 与高光。

开启自动对比度时，宿主从指定的 alpha 到完全不透明依次尝试最多 8 档。每行采样、合成后检查前景区域，包括圆角的部分覆盖像素和双线性过滤影响的边界。某行的最低对比度一旦低于 4.5，该档就不可能合格，可以跳过剩余行。只有检查完整个表面才会采用这一档；不同档位之间不假设对比度单调。关闭自动对比度时直接使用指定的 alpha。

插件不能扩大可绘制区域，覆盖宿主前景，或返回自定义 GPUI 树。第三方自由实现的是场的计算公式；图像与系统能力仍走明确的公共边界。需要不同输入或输出的算法应定义新版本合同及真实消费者，不能向现有字段塞入未经定义的消息。

## 每个版本拥有独立会话，旧结果不能越过撤销

1. **审阅和启用。** 清单 v2 必须声明 API 0.3 和独立 `surfaceField`，`capabilities` 为空。此 world 不与文件命令、archive 或行为 world 混用。安装仍验证包内容和清单，启用由原插件 Store 持有。
2. **按需启动。** 窗口可见、壁纸来源可用且系统允许透明度时，后台打开 `SurfaceSession`。启动截止为 30 秒；helper 清空继承环境，验证包、实例、epoch 与握手后执行 `activate`。两个不同组件使用独立进程。
3. **调用。** 同一会话至多一个在途请求。实例、包内容和请求序号匹配后才接受响应。单个窗口的整组计算共享 250 ms 软截止，包含 IPC、插值、图像采样和可选对比度检查；不是每个槽各获得 250 ms。
4. **缓存。** 场缓存键为量化幅面、半径、强度和 scale。origin、色散与调色只影响采样，不重算几何。包替换撤销原会话并清掉相关窗口的旧缓存，不能复用另一算法的场。
5. **取消。** 布局变化时丢弃过期结果；已发送的响应可在原截止内排空，使下一次序号连续。包停用、卸载或更新立即撤销实例；迟到响应不能恢复旧材质。停止不会改写用户的参数。
6. **释放。** 最后一个会话 owner 释放后回收 helper。取消、关闭或故障通过原 `GlassState` 退休图像、CPU 预留和纹理。共享注册表只有会话弱引用，不因登记本身让进程常驻。

helper 的 Wasm 线性内存上限为 256 MiB，每次纯计算调用设置 1,000,000,000 fuel。它们与每窗口 128 MiB 的宿主 CPU 账本是两种约束，不能把其中一个测量冒充整个进程树 RSS。IPC 单帧上限为 1 MiB；固定网格的原始数值仅 56,454 B，流水线还预留帧解码、返回向量与两条轴的容量。

## 失败回到可用表面，并保留原因

| 失败位置 | 宿主结果 | 恢复动作 |
| --- | --- | --- |
| 依赖缺失 / ID 不匹配 | 当前来源、相关控件和搜索不可用，设置不丢失 | 安装或启用匹配的代码包 |
| 启动、组件陷阱、进程断开、错误请求 / 响应 | 撤销失败会话，停止形变并显示几何服务不可用 | 在插件页重新启用或安装对应包 |
| 非法幅面、输出长度、负高光、越界消息 | 拒绝响应，不向纹理上传非法结果 | 修正插件合同并重新审阅包 |
| 布局 / 参数 / 来源代数变化 | 旧结果不发布，使用当前 Material 底 | 等待最新一代完成 |
| 自绘组件所有候选档均未达到 4.5 | 该组件回到基础色，其他纹理照常绘制 | 检查组件前景与基础色对比度 |
| 内置表面所有候选档均未达到 4.5 | `Readability`，撤回整组纹理并显示实体材质 | 提高壁纸模糊度或换用更均匀的背景 |
| CPU / 采样预算或 250 ms 截止超限 | 使用实体表面，原账本退休相关资源 | 缩小负载或优化算法；不放大预算 |
| 系统减少透明度 / 高对比度 | 实体表面优先，不启动受限效果 | 由用户调整系统偏好 |
| 窗口不可见 | 按 `window.is_visible()` 暂停可见表面的计算 | 窗口重新可见后验证准备与绘制 |

正常收到 `Shutdown` 时调用 `deactivate`；故障和强制终止的回收由宿主保证，不能依赖插件清理函数一定执行。

隐藏窗口立即释放纹理和 CPU 缓存。已有壁纸的窗口重新可见时，首次冷绘采用 0.5 采样比例，保持原布局、文字与图标分辨率和对比度门槛。下一次布局或设置变化按正常自适应比例绘制；原请求不变时不重复计算。静态失败仍需显式重试或改变请求。最小化恢复和真实锁屏解锁分别验收。

## 迁移的是变化和算法，不是系统窗口所有权

| 能力 | 原实现 / 当前插件 owner | 宿主保留的通用责任 | 实际消费与验证入口 |
| --- | --- | --- | --- |
| 默认透镜位移、主体起伏、边缘高光 | 原 `views/glass/optics.rs` → `examples/plugin-refraction/src/{lib,optics}.rs`；独立 `refraction.aether-plugin` | 网格插值、圆角 mask、受限壁纸采样与合成 | `pipeline::Work` 调用 `SurfaceSession::field`；`wasm_surface_matches_reference_and_runs_the_full_pipeline` |
| 第三方水波算法 | `examples/plugin-ripple/src/lib.rs`；独立 `sample.ripple` | 同一几何合同和预算，无 sample ID 特例 | `surface-services`、两个独立组件的 `surface` 集成测试 |
| 原生玻璃 / 柔雾的效果与半径 | `native-glass.json` / `native-blur.json` 声明 `NativeStyle`，API 0.4 可动态重载 | `WindowEffects`、系统可用性和实际系统调用；Windows 原生 Liquid Glass 仍 unsupported | `resolved_native_style` → `update_window_effects`；`behavior-services` |
| 浅深材质参数与增强行为 | 材质的 light/dark 配置、`sample.soften` 环绕、`sample.dusk` 代理 / 替代 | 两阶段调用顺序、范围校验、取消和无障碍优先级 | `resolved_surface_style` / `resolved_native_style`；`compose_replace_proxy_unwind_and_revoke` |
| 工具栏的颜色、渐变、阴影与圆角 | 可安装的工具栏材质包 | 原控件、布局、焦点、点击和辅助功能 | `plugin-materials` 的同进程第三方替换和卸载像素断言 |
| 独立色卡及其子槽 | 父材质声明 `presetSlot`，独立包声明 `extends` | 有效快照、稳定顺序、点击时再次校验及 Store 写入 | `material-slots` / `material-slots-reload` |
| 文件校验、ZIP 编码、数据预览等可选代码功能 | 八个原有官方代码包，各自通过公开 SDK 构建 | 受限文件输入、任务事实、验证和文件提交 | 原插件平台 / archive / preview 的既有消费链 |
| 模型请求编码、响应解析和模型列表 | [API 0.5 AI codec](ai-codecs.md) | 认证、HTTP、计划校验和操作确认 | `AiService`、真实 Wasm 与本地 HTTP 夹具 |
| SFTP、FTP、WebDAV 目录可见性 | [API 0.6 目录筛选](remote-visibility.md) | 连接、协议、叶名提取、原始目录项和显示隐藏项开关 | `RemoteService::list`、真实 Wasm 与多批 WebDAV 夹具 |

`optics.rs` 的透镜参考模型只在 `cfg(test)` 下编译，用于数值误差比较；生产构建缺少算法会话时返回失败，不暗中重新执行旧宿主透镜。宿主保留的 SDF 是裁切遮罩，不是另一份折射算法。

平台桥拥有系统句柄和原生绘制调用。普通壁纸的解码、模糊、合成和对比度检查仍是公共图像能力。未启用 AI 或目录组件时保留既有默认行为。最小版没有外置代码包，但仍带有 HTTP、SSH 和 FTP 客户端等宿主依赖。

## 用真实消费者验证接口

`aether-plugin-host/tests/surface.rs` 验证两个独立算法、重复调用、禁用后旧实例失效及另一包继续可用。GPUI 的真实 Wasm 测试比较四种幅面误差，再跑三槽完整 CPU 流水线。`surface-services` 验证独立安装、缺依赖、服务停用与材质撤回；`behavior-services` 验证动态代理和环绕链接入两个实际消费端。

`third_party_surface_changes_the_full_pipeline_without_changing_the_host` 在同一宿主和同一图像 / 参数下分别安装默认折射和第三方水波，验证实际输出像素不同、整组返回完整、绘制账本归零。它证明算法进入完整 CPU 消费链；真实可见桌面的合成仍由原生场景单独验收。

在 Aether 应用源码中先构建 helper 与 `refraction`、`ripple` 两包。将 `AETHER_SURFACE_PACKAGE` 和 `AETHER_RIPPLE_PACKAGE` 指向本次产出的 `.aether-plugin`，`AETHER_PLUGIN_HOST` 指向本次 helper，再执行：

```sh
cargo test --locked -p aether-plugin-host --test surface -- --ignored --nocapture
cargo test --locked -p aether-gpui --lib wasm_surface_matches_reference_and_runs_the_full_pipeline -- --ignored --nocapture
cargo test --locked -p aether-gpui --lib third_party_surface_changes_the_full_pipeline_without_changing_the_host -- --ignored --nocapture
```

通过 `CARGO_TARGET_DIR` 复用自己的构建目录。macOS 的真实透明度、桌面可见性和 Windows 原生桌面验收独立于这些数值测试。

</spec-entry>
