# lgp 原始成果归档

<spec-entry category="arch" keywords="liquid-glass,archive,port,research" date="2026-12-05" source="用户要求完整吸收研究成果；HaoRangQi/lgp@28126b5353dff009323a13d9f3ddee985d37c136">

这里保存液态玻璃源分支的完整增量与提交历史，作为当前 Windows 分支选择性移植之外的原始档案。以后即使删除 `HaoRangQi/lgp` 分支和工作区，也能从本仓库恢复源版本。

## 从哪里开始读

- [源码研究与取舍](../../2026-12-05-liquid-glass.md)：rustyfiles、Web glass、当前 GPUI、AppKit API 和光学反例。
- [原施工方案](../../../aegis/plans/2026-12-05-liquid-glass.md)：T00–T11 的合同、预算、验收与停止条件。
- [参考算法](../optics_reference.rs)、[验证图生成器](../render_probe.rs)、[光学验证图](../optics-probe.png)、[研究审核](../review.md)、[完整阅读版](../reading.html)。
- [源实施证据](../../../evidence/liquid-glass.md)与[原工作记录](../../../aegis/work/2026-12-05-liquid-glass-implementation/20-checkpoint.md)：保留原结论、失败、反证和待办。
- [当前分支移植方案](../../../aegis/plans/2026-12-05-windows-liquid-glass.md)与[当前验证](../../../evidence/windows-liquid-glass.md)。
- [逐文件去向](inventory.json)：源增量的全部 108 个文件；[原始 Git bundle](lgp-28126b5.bundle)：全部 7 个提交和对应源码、二进制资产。

## 保全范围

冻结源为 `28126b5353dff009323a13d9f3ddee985d37c136`，共同基线为 `f3848ef63ce851fc2173251bc954604ac7bcd837`；目标起点为 `69390c7b0a7f18ce38fa7d0b41bb58b179668166`。

| 去向 | 文件数 | 处理 |
| --- | ---: | --- |
| integrated-adapted | 25 | 吸收共享光学、背景、调度、账本、纹理和导航表面接线，按平台门面与当前代码改造；原版本同时在 bundle 中 |
| preserved-verbatim | 63 | 研究正文、参考程序、实验 JSON、图片、计划与工作记录，逐字节按原路径保留 |
| merged-index | 2 | Aegis 索引与 evidence manifest 合并条目，保留 Windows 已有内容；源原件在 bundle 中 |
| archive-only | 18 | 源专用验收 runner、相邻 runner 改动、AppKit owner 重写和 GPU 测量 API，完整封存在 bundle 中 |

未直接启用的 AppKit owner 和原始测试不是废弃成果。当前分支保留其已有原生 owner，仅补充系统高对比度读取；窗口恢复、通知监听、GPU 测量及源原生故障注入的研究与实现均可按下面命令取出。当前产品验收由新的 `liquid-glass-port` 场景负责。

原始历史文档中的工作区、`/tmp` 日志路径、当时的“待宿主解锁”等状态均属于源实验时点。63 个版本化附件已经迁入；未纳入源 Git 的临时输出不在这个 bundle 中。原报告对默认 GPUI 后端的早期判断，已在源实施证据 T00 中更正为 Fast 0.1.19；阅读研究时应一并查看该更正。

## 恢复，不依赖源分支

在包含当前 Windows 分支历史的仓库执行：

```sh
git bundle verify docs/research/liquid-glass/archive/lgp-28126b5.bundle
git fetch docs/research/liquid-glass/archive/lgp-28126b5.bundle \
  refs/heads/HaoRangQi/lgp:refs/heads/archive/liquid-glass-28126b5
git show archive/liquid-glass-28126b5:crates/aether-platform-macos/src/appearance.rs
git log --oneline f3848ef..archive/liquid-glass-28126b5
```

bundle 是增量包，需要共同基线 `f3848ef`，该基线已在当前 Windows 分支的祖先中长期保留。恢复到单独目录可使用：

```sh
git worktree add --detach /tmp/aether-lgp-recovered archive/liquid-glass-28126b5
```

以上恢复命令仅供需要时使用；本轮没有创建恢复分支、合并源提交或删除源分支。

## 验证保全完整性

```sh
python3 -B scripts/check_liquid_glass_archive.py
rustc --edition 2024 --test docs/research/liquid-glass/optics_reference.rs \
  -o /tmp/aether-glass-reference-tests
/tmp/aether-glass-reference-tests
```

归档检查在临时 bare 仓库中只取得共同基线，再从 bundle 恢复源版本，核对 7 个提交、108 项完整差异、每项去向和 63 个研究附件的原始字节。源文件可恢复的结论以该检查的实际结果为准。源 T07–T11 的待验项继续保留；历史截图和通过记录不替代当前分支或 Windows 桌面的验收。

</spec-entry>
