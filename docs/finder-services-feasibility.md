# Finder 服务：已实现的入口与调研范围

macOS 用户在「设置 → 系统 → 访达服务」安装并启用官方插件，打开“加入访达服务”，即可在 Finder 中选择「服务 → 在 Aether 中显示」。这是从 Finder 向 Aether 传递选区；下文关于 Aether 枚举和调用其他应用服务的部分仍是调研建议。

## 2026-12-09 实施记录

已按本结论落地为官方插件 `official.finder-services`：宿主携带签名 `.service` 包，设置开关安装/移除到 `~/Library/Services` 并刷新 `pbs`；helper 读取 Finder 选区，把文件 URL 写入 `/tmp/aether-finder-inbox`，Aether 主线程消费并打开/复用标签页。验证覆盖 `pbs -dump` 中文标题、`NSPerformService` 调用和运行中应用消费。仍未接入 Finder Sync、第三方原生扩展或 Finder 全量菜单复制。

## 2026-12-04 调研：服务与其他扩展的区别

2026-12-04，只读可行性研究。建议先接入 macOS 原生 **Services（服务）**：由系统维护可用菜单，Aether 提供当前选区的文件 URL。这样安装、移除或启停服务后的内容交给系统更新，无需手工维护一份服务名单。

| Finder 中的内容 | 可行性 | 建议 |
| --- | --- | --- |
| 系统“服务” | AppKit 有公开消费接口，可按选区类型动态筛选 | 采用系统 Services 菜单，增加文件选区 responder |
| 发布为服务的工作流 | 可走同一 Services 机制；可见性取决于类型、应用限制及用户启用状态 | 跟随系统菜单，不解析工作流内部动作 |
| Finder Sync 扩展的右键项 | 官方接口面向 Finder／打开保存面板，没有供任意应用枚举并托管全部扩展菜单的公开合同 | 不承诺原样迁移；有独立 CLI／URL／Services 的扩展可单独接入 |
| Finder 专属快速操作或其他扩展 | 不能仅凭 Finder 中可见，就推断第三方应用能调用 | 按实际扩展公开的入口核验 |

## 为什么可以动态接入系统服务

Apple 的《Using Services》明确：程序创建的 `NSMenu` 可通过 `NSApplication.servicesMenu` 注册为系统服务菜单。AppKit 根据 `registerServicesMenuSendTypes:returnTypes:` 注册的类型与当前 responder 的 `validRequestorForSendType:returnType:`，决定可显示和可使用的服务。执行时调用 `writeSelectionToPasteboard:types:` 取得当前数据，必要时通过 `readSelectionFromPasteboard:` 接收返回结果。

对 Aether 而言，应把文件列表选区映射成文件 URL，复用现有平台层的原始路径处理。菜单打开时冻结选区，服务触发前复查文件身份；空白右键已保留选区，能沿用同一份数据。焦点位于文本域时交回文本 responder，不能误把输入框内容当文件选区。多窗口只使用当前活动窗口的选区。

首选让 AppKit 拥有原生动态菜单，GPUI 提供入口和选区桥接。`NSPerformService` 能调用已知服务名称，但名称会本地化，也不是完整的服务发现接口，因此不建议把服务名复制成静态 Material 菜单。当前 GPUI 文件菜单已有原生菜单桥接，平台层可承接 Services responder；仍需要在真正实施时验证 GPUI 的 responder chain 和菜单生命周期。

## 为什么不能直接复制 Finder 的全部菜单

Apple《Finder Sync》将其定义为扩展 Finder 本身的接口。`menuForMenuKind:` 的菜单由系统在 Finder 对象、目录背景、侧栏或扩展工具栏交互时请求；`targetedURL` 和 `selectedItemURLs` 只在相关回调上下文有效。它不是让另一个文件管理器任意加载已安装 Finder 扩展的菜单协议。

因此，推荐产品入口叫“系统服务”，按实际选区动态展示适用内容。系统服务接入可行；“Finder 有什么就全部搬过来”没有足够公开接口依据。抓取 Finder 界面文字或读取私人服务缓存会产生目标身份、本地化和系统版本耦合，不适合作为长期实现。

## 证据与本轮范围

已读取 Apple 原始官方文档，并核对本机 SDK：`NSApplication.h:538–539` 提供 `servicesMenu` 和类型注册；`NSResponder.h:29` 提供请求有效性方法。结论是接口与架构评估，未加入服务执行代码、未调用任何真实服务。动态菜单在 GPUI 中的实际可见内容尚需实现阶段验证。

- [Apple — Using Services](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/SysServices/Articles/using.html)
- [Apple — Finder Sync](https://developer.apple.com/library/archive/documentation/General/Conceptual/ExtensibilityPG/Finder.html)

Quick Actions 支持页本轮返回 HTTP 429，没有将未读取的页面作为结论依据。
