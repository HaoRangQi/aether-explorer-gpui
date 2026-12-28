# 为选中的文件添加 sorted- 前缀

版本 0.1.1 还提供[整理进度分组](assets/aether-file-view.json)。启用后可在“排序和分组”里选择“整理进度”，文件名以 `sorted-` 开头的归入“已整理”，其他文件归入“待整理”。分组由宿主计算，打开视图不会触发改名命令。

只接收本次选择的文件名和临时标识，不读取文件内容。支持 1–500 个本地普通文件，跳过已有前缀的名称。选中 `旅行.jpg` 和 `sorted-清单.txt` 后运行命令，只会建议把第一项改为 `sorted-旅行.jpg`。可修改建议、取消勾选或退出，确认后由宿主逐项执行，在操作历史逐项撤销。

使用实验 API 0.7.0。将本目录与 `sdk/aether-plugin-sdk` 按原相对位置放到仓库外，运行 `cargo test --locked` 和 `cargo component build --release --locked`。打包时把生成的 `aether_plugin_batch_rename.wasm` 改名为 `plugin.wasm`，与清单、assets、许可一起放入打包目录。
