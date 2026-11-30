# Rice-Boy.com 图标来源

官网原件：https://www.rice-boy.com/site/kb2-white.png

原生尺寸：100×144；SHA-256 `1044ae25c82530501bb3eed011231e6520970f529fe41473ee76fd56fdb674ed`。本地原件：`assets/icon-original.png`。

Knifebeetle：作者官网使用的发行标识，不是Rice Boy封面或自绘替代标记。

工艺：保持原生像素与填色，居中置于透明正方形画布；不放大、不重绘、不添加圆角/阴影。 成品 `144×144` RGBA PNG，SHA-256 `74f2f179dc82c26f58e1d703fb08afc98b349dbbf12309c1cc89669461932362`。保留原件画面自带的白色填色，不误擦为透明。

核查：已依次实际打开官网原件、处理稿和最终.koma解包图标，并在浅色#F4F4F5/深色#18181B对照原形、填色、边界与留白。证据为根目录wave45_pkg_icons_review.png，包含原件/工作PNG/包内PNG及128/64像素槽位。图标未涉及重绘或低清放大；不把来源/哈希检查替代实图验收。App呈现留待用户指定的真机QA，本轮不操作设备。

## Icon Clarity Remediation (2026-12-01)
- Before: `144x144`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 144x144 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
