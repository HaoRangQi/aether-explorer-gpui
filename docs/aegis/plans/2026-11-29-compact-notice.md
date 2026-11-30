# 紧凑提示与三秒波浪倒计时

## 目标与边界

用户要求普通提示不再占满一行，3秒自动消失，X外围使用参考图中的Wave·4dp动态圆形进度。采用内容区右下角360dp悬浮提示，16dp圆角、小勾、单行省略消息、48dp环和中心关闭按钮；正文和状态栏不挤动。全部普通notice使用同一生命周期；错误继续显式关闭。新提示（含相同文本）重新计时，旧计时器不能误删新提示。不新增设置、数据库字段或依赖。

## 基线与 owner

现有 `Explorer.notice: Option<String>` 分散赋值，`views/mod.rs` 在正文后添加 `chrome::render_message`，所以横向拉满并占布局高度；没有截止时间。真实Material库已有 `CircularProgress::wavy()`，默认4dp且处理系统Reduce Motion。由新 `views/chrome/notice.rs` 唯一拥有普通提示状态、取消计时器和渲染；所有生产者机械迁移至 `Explorer::show_notice`。原error渲染留在chrome，不保留旧success banner路径。

## 实施与验收

1. 添加原生notices runner，先在旧banner上测量宽度与文件视口，得到宽度/重排RED。
2. 实现NoticeState、3秒可取消Task和同源剩余时间；迁移所有notice赋值。关闭/替换取消旧Task，窗口销毁由Task所有权取消。toast绝对定位在正文容器内、错误与状态栏之上；使用真实Wave·4dp环。
3. 单元测试截止边界；原生回归检查紧凑尺寸、正文不位移、X位于环中心、进度减少、3秒移除、同文替换重新计时、手动关闭、窄屏长文及Reduce Motion仍按时关闭。检查实际起点/中段/窄屏截图。
4. fmt、相关及workspace测试、Clippy；保存旧正常包后，构建无visual-test正常包、签名、正常退出旧GPUI并启动新包，沿用原profile。旧Tauri与终端会话不操作。

TDD Route: strict。ArchitectureReviewRequired: yes。PatchShape: 新增瞬态反馈生命周期在唯一chrome owner，生产者不各建timer。Pre-edit complexity: app.rs仅替换状态字段与默认值；状态/渲染不继续扩入大文件，生产者只改调用。Retirement: 删除原普通消息行与通用render_message的success分支；error原语义保持。风险：Material进度本身有值过渡，倒计时以单调时钟为准；隐藏和Reduce Motion时到期由Task保证，不依赖动画帧。

## 完成记录（2026-11-29）

四步均已完成。旧横幅RED宽952.5dp；新提示360×64dp，不改变文件视口或抢焦点。实际绘制进度从94.6%降至42.3%，中段截图可见真实Wave·4dp波浪环。6组提示专项、15组标准交互、19组界面回归通过；workspace170通过/0失败/1忽略，fmt与全特性Clippy通过。已有toast库只复用语义根，单条替换式提示不引入堆叠管理器。

正常无visual-test产品已打包为0.1.0（build2），ZIP解包后的签名校验通过。旧应用及默认SQLite快照已保留，原revision57、Otty路径和60/70/70缩放读回一致。新版PID87954、窗口114727可见，实际原生截图已检查。包与启动证据见`docs/evidence/compact-notice-product-package.json`；任务范围不包含Apple公证和其它既有未完成事项。
