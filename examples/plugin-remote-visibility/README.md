# 远程目录筛选

这是使用公开 SDK 的 API 0.6 `replace` 组件。启用后，SFTP、FTP 和 WebDAV 目录会隐藏点文件和名称恰好为 `Thumbs.db`、`desktop.ini` 的项（忽略 ASCII 大小写）。打开“显示隐藏项”时宿主跳过整条链。插件不能删除或改写文件。

仅申请 `remote.names.filter`。输入为同一目录的一批叶名和等长的可见位；组件保留上游已隐藏的项。输出长度必须不变。组件不接收父路径、连接、凭据或文件内容。

在此目录执行 `cargo test --locked` 和 `cargo component build --release --locked`，将生成的 `aether_plugin_remote_visibility.wasm` 作为 `plugin.wasm` 与 `aether-plugin.json` 一起交给 `aether-plugin pack`。
