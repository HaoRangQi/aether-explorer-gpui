# Windows 平台开发

Goal：共享现有 GPUI／Material UI，在当前 Windows 分支实现 Windows 平台服务和构建路径。
Architecture：`aether-gpui` → `aether-platform` → 目标平台 crate；业务、任务、历史和 Store 仍由 `aether-core` 持有。core 内不可移出的底层文件系统读操作按目标系统选择独立实现。
Tech Stack：Rust、GPUI Kit 0.11、Windows Shell／Win32、SQLite。
Baseline/Authority Refs：用户的平台隔离要求、`DESIGN.md`、`docs/STATUS.md`、`aether-core::platform::AtomicFs`、现有 macOS 原子操作／剪贴板／watcher，以及 rustyfiles 的 rf-win（clipboard、dialogs、sta）实现。
Compatibility Boundary：不修改 macOS 平台 crate 的实现；不重做界面；保留 macOS 路径序列化、文件身份、原子不覆盖、任务／撤销安全规则。
Verification：macOS 原有 core 和 UI 测试；Windows 目标构建；Windows 原生 CI 单元／文件操作测试；平台依赖和 UI 边界检查。Windows GUI 实机验收需单独给出实际证据，不能用交叉编译代替。

## Plan Basis

<spec-entry category="arch" keywords="windows,platform,isolation" date="2026-12-05" source="用户本轮要求；crates/aether-gpui/Cargo.toml">
UI 仅依赖统一平台门面；Windows 服务集中在独立 crate，macOS 继续调用原有实现。共享核心仅加入必要的目标系统选择，避免把 Win32 实现写入 UI。
</spec-entry>

## Files / Compatibility

- 新增 `crates/aether-platform`：编译期平台选择和通用类型名称。
- 新增 `crates/aether-platform-windows`：Windows 文件系统、Shell、剪贴板、对话框、凭据、卷、终端、预览和窗口服务。
- `crates/aether-core`：无损 Windows 路径、Windows 文件身份、平台文件系统实现，Unix 行为保留。
- `crates/aether-gpui`：仅机械迁移平台引用和集中式原生句柄接入；共享布局和业务状态不分叉。
- Windows 构建脚本、清单和 CI 独立新增，不替换 macOS 打包。

## Plan Pressure Test / Complexity Check

- core 持有操作确认和撤销；平台层只实现系统原语，不新增第二个任务系统。
- UI 的大文件只调整调用目标；Windows 实现拆成职责清晰的模块。
- 原子操作必须使用系统不覆盖提交，链接／重解析点不得扩大已确认的操作范围。
- 旧 macOS owner 保留；统一门面替代 UI 对它的直接依赖，不保留双重路由。
- ArchitectureReviewRequired：yes。TDD Route：strict（核心规则和平台边界），原生系统接入以目标编译和 Windows 集成测试补充。

## Tasks

1. 建立路径、平台隔离及 Windows 文件操作回归，确认当前缺失行为。
2. 实现统一门面、Windows 原生文件操作与 core 平台选择；回归 macOS core。
3. 实现 Windows 系统服务，接入共享 UI 并交叉检查 Windows 目标。
4. 添加原生 Windows CI、打包和验收说明，检查差异与兼容边界。

## Risks / Retirement

- Windows 系统集成必须由 Windows runner 验证，macOS 本机仅能验证共享逻辑和交叉构建。
- macOS 专属机制（AppKit、Quick Look、Sparkle）不能伪装为 Windows 可用；使用 Windows 等价能力或明确状态。
- 仅提交本轮文件；起始工作树干净，分支 `HaoRangQi/Windows`。
