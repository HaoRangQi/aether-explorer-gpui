# 主线程响应性与大目录分片 - Evidence

最终 release 使用同一批已有文件比较重新排队和固定等待，又在新建目录中测试真实监听通知。10 万项每次交付 1,563 片，4 次加载中输入都被路径框接收。较早 debug 的空选区整目录扫描和轮询尾段用来定位问题，最终数字来自 release 的实际绘制回调。[报告与原始数列](../../../evidence/directory-responsiveness.md)

旧应用在生成排序结果前就启动尾刷，原生断言报 `watcher refresh superseded the completed read before its projection could commit`。另一轮底层排序正确，网格重访却报 `Grid/10000: top of the sorted directory is outside the viewport`。对应修复分别由带真实写入的标签窗口场景和检查首项矩形的大目录场景覆盖。[21 项窗口回归](../../../evidence/directory-refresh-and-anchor.json) · [修复后的视口](../../../evidence/directory-grid-100k.png)
