# 正式发行剩余项检查点

## 当前状态：工具完成，正式环境待提供

- 最新追加真实 Sparkle 工具回归：官方 generate_appcast 产出的 ZIP／签名 feed 经原生产 verify_feed 验证，篡改 feed／归档和错误密钥均被官方 sign_update 拒绝。仅使用临时 App 和一次性测试密钥，不访问用户 Keychain；所属 cache／编译夹具已清理。
- 新发布入口、配置生产者、CI、指南和原第 36／37 项已同步；发布专项累计 16 项通过，全 Python 回归 44 通过／9 项 Windows 原生跳过。生产源码未变，此前行覆盖 82.6% 证据继续有效。
- 真实 build 55 预检按预期拒绝 ad-hoc；用户 App／PID 70703 保持运行，没有新 App 构建、公开上传或用户数据修改。
- 正式公证、公共候选源、N→N+1 和 TCC/FDA 连续性保持开放，所需身份和配置见[验收](90-evidence.md)。拼音暂停。
- 最终源码提交、远端读回及完整源码 bundle 在本轮恢复记录中记载；原 build 55 应用恢复集继续有效。
- Next：发行 owner 提供实际身份与本项目配置后执行现有入口并做目标机升级验收。
- DriftCheckDraft：aligned；同一构建／安装 owner，无新增产品 fallback；本地工具完成，外部发行证据未完成。

## 历史起点

2026-12-11，基线 `plugins@befd01f`。用户 build 55／PID 70703 保持；拼音独立 WIP 不动。

- 已读原发布合同、构建脚本、Sparkle owner 和三个既有脚本／回归模式。
- 实测有效代码签名身份为 0；签名／feed／公钥／公证 profile 未配置。
- 官方工具接口已核对，不使用私钥导出或自制签名。
- 当前 slice：按[执行计划](../../plans/2026-12-11-macos-release-completion.md)先 RED，后实现发布链路与受影响 CI／文档。
- 继续条件：正式公证及 N→N+1 需要发行 owner 提供 Developer ID、notarytool Keychain profile、独立更新签名 Keychain account 和真实 HTTPS 候选源。
- DriftCheckDraft：原非拼音范围保持；不改变安装 owner，不接管用户进程，无新增 fallback；continue。
