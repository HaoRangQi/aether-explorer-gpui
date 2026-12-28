# API 0.7：批量改名建议

选中 `旅行.jpg`、`清单.csv` 和 `sorted-合同.pdf`，运行[批量添加前缀](../../examples/plugin-batch-rename/src/lib.rs)。插件跳过已有前缀的第三项，只返回前两项的建议。用户可以把第一项改成 `封面.jpg`，取消勾选第二项，再确认。最终只有第一项改名。

## 在仓库外构建并安装

这是开发分支的独立示例，不在官方目录中。按[开发指南](README.md)准备好工具链和 `cargo-component`。以下命令在仓库根目录运行，假定使用默认 Cargo 输出目录。离线运行需要已缓存依赖。

```sh
cargo build --locked --offline -j 4 -p aether-plugin-cli
kit=$(mktemp -d)
mkdir -p "$kit/sdk" "$kit/examples" "$kit/bundle"
cp -R sdk/aether-plugin-sdk "$kit/sdk/"
cp -R examples/plugin-batch-rename "$kit/examples/"
(
  set -e
  cd "$kit/examples/plugin-batch-rename"
  cargo test --locked --offline -j 4
  cargo component build --release --locked --offline -j 4
  cp -R aether-plugin.json assets README.md LICENSE "$kit/bundle/"
  cp target/wasm32-wasip1/release/aether_plugin_batch_rename.wasm "$kit/bundle/plugin.wasm"
)
pkg="$kit/rename.aether-plugin"
target/debug/aether-plugin pack "$kit/bundle" --output "$pkg"
target/debug/aether-plugin validate "$pkg"
```

预期：`valid example.batch-rename 0.1.1 0.7.0`。在“设置 → 插件 → 我的插件 → 安装插件…”选择该文件，核对 `rename.propose` 后启用。选中文件，从“插件工作台”运行命令并点击“审阅”。

要检查哪些文件已有前缀，在工具栏选择“排序和分组 → 按整理进度分组”。这项[名称前缀规则](README.md#按名称前缀分组开发分支)由宿主执行，独立于改名命令。上例中，改成 `封面.jpg` 后仍属“待整理”；保留建议的 `sorted-旅行.jpg` 才会进入“已整理”。

## 组件能做什么

- [清单](../../examples/plugin-batch-rename/aether-plugin.json)使用 `manifestVersion: 2`、`apiVersion: "0.7.0"`，仅声明 `commands` 和 `rename.propose`。不能混入表格预览、归档、AI、行为组件或文件读取权限。SDK crate 仍为 `0.1.0`，开启 `rename` feature。
- 实现 [WIT](../../sdk/aether-plugin-sdk/wit-v07/plugin.wit) 对应的 `v07::Guest::propose`，用 `export_rename_plugin!` 导出。输入是命令 handler 和 `SelectedName { token, display_name }` 列表。没有目录路径、文件内容、文件大小、网络或写盘接口。切勿把 token 当作文件名或跨调用缓存。
- 每次选择 1–500 个可改名的本地普通文件，名称必须可无损表示为 UTF-8。选区规则可以收窄范围。每个有变更的文件返回一个 `Candidate { token, new_name }`，允许省略部分文件；没有建议时返回错误，不返回空列表。一次只提交一组候选，不能用普通表格模拟计划。
- 新名称为单个叶名，含扩展名，最多 255 个 UTF-8 字节。宿主拒绝空白、分隔符、控制字符、双向覆盖或隔离符、重复来源、相同目标、原名和已存在的目标。为避免大小写不敏感卷上的冲突，同一目录下转小写后相同的候选也拒绝。交换、循环和覆盖改名不在此接口内。

## 确认前后，谁负责什么

建议绑定本次选区的文件身份、父目录、请求入口、实际提供方、包版本以及插件注册表和工作台版本。编辑后仍复用原身份。工作台发现方案或授权已变化时，旧建议失效，需重新运行命令。未确认的建议不在重启后恢复。

确认后，宿主先核对文件与目标，再逐项执行。整批不是一个原子事务。冲突、失败或停止会中断后续步骤，已成功的改名仍可在“操作历史”逐项撤销。历史来源是用户确认的手动操作，另外标注实际提供建议的插件 ID、版本和贡献 ID。撤权不妨碍查询与撤销。

## 用同一份包复验

```sh
AETHER_RENAME_PACKAGE="$pkg" AETHER_VIEW_PACKAGE="$pkg" cargo test --locked --offline -j 4 -p aether-plugin-host --test rename_external --test file_view_external -- --ignored
python3 -B scripts/check_plugin_ui.py --rename-package "$pkg"
python3 -B scripts/check_plugin_ui.py --view-package "$pkg"
```

第一条验证真实组件的改名、历史和撤销，也验证缺少 helper 时能从已安装包读取分组、撤权后分组消失、损坏的包被拒绝。

后两条仅适用于有独立可用内屏的 macOS，使用临时目录和隐藏窗口。`--rename-package` 检查审阅时撤权、取消、编辑与勾选、确认执行、历史来源和撤权后撤销。`--view-package` 检查三种布局跨组勾选、组内排序、同目录双栏隔离、停用回退和确认改名后的自动换组。
