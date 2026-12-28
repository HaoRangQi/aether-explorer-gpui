# 社区版下载附件去重

基线：开发与发布分支 `e9b1f47`，[v1.0.1-beta](../../releases/1.0.1-beta.md) 源码 `a313ed9`。两个 macOS 归档各有一个无版本号副本。保留首次安装的 DMG、更新及手动解压的 ZIP、Windows 便携 ZIP、三个校验文件和原签名更新源。保留标签和版本化 URL，不重制安装包。

1. 在 `scripts/test_community_release.py` 断言完整文件清单，在 `scripts/test_install_community.py` 只提供版本化文件、同名摘要及更新源，先验证旧路径失败。
2. 删除 `packaging/macos/community-release.json` 与 `scripts/community_release.py` 的副本配置和生成步骤。在 `scripts/install-community.sh` 独立解析现有单条 appcast，限定仓库、标签和文件名。避免引入另一个版本查询服务。失败时不替换已安装的应用。
3. 运行 `python3 -B -m unittest discover -s scripts -p 'test_*community*.py'`，覆盖正常安装、拒绝错误来源与回退。以 `--dir` 和 `--no-open` 在独立临时目录验证线上包。同步双语 README、发行说明和[发布步骤](../../release.md)，运行 `python3 scripts/check-docs.py`。
4. 先同步新脚本，确认公开下载与更新源可用，保存原附件清单及英文说明。只删除已核实重复的两个无版本号归档和各自校验文件。读回七份附件的身份、英文说明和更新入口。若保留项发生变化则停止；需恢复时从本机原始发行目录补回已移除项与原显示标签。
