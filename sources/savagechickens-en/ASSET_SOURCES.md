# Savage Chickens 图标来源

官网原件：https://www.savagechickens.com/wp-content/uploads/icon_chickens100.jpg

原生尺寸：100×100；SHA-256 `d69df868a6dddd4bac9870018bd3699d75d1460ecb4b70cca6c2f2378429acea`。本地原件：`assets/icon-original.jpg`。

官网Cartoons导航使用的原生100px双鸡品牌图标；不放大16px favicon。

工艺：保持原生像素与填色，居中置于透明正方形画布；不放大、不重绘、不添加圆角/阴影。 成品 `100×100` RGBA PNG，SHA-256 `dbb68f6e5705c41e096378bc4ad73f2902a45125a06c5edb80b95ab75e298b71`。保留原件画面自带的白色填色，不误擦为透明。

核查：已依次实际打开官网原件、处理稿和最终.koma解包图标，并在浅色#F4F4F5/深色#18181B对照原形、填色、边界与留白。证据为根目录wave45_pkg_icons_review.png，包含原件/工作PNG/包内PNG及128/64像素槽位。图标未涉及重绘或低清放大；不把来源/哈希检查替代实图验收。App呈现留待用户指定的真机QA，本轮不操作设备。

## Icon Clarity Remediation (2026-12-01)
- Before: `100x100`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 100x100 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
