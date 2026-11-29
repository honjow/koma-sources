# Bad Machinery 图标来源

官网原件：https://badmachinery.com/wp-content/uploads/2024/06/cropped-bm_siteicon512_2.png

原生尺寸：512×512；SHA-256 `166fca42500f1def4dac4cb2f115f45e5429b44e565129becedcb0f73fb144d8`。本地原件：`assets/icon-original.png`。

官网当前head明确引用的512px站点图标原件；不是外站图片代理。

工艺：保持原生像素与填色，居中置于透明正方形画布；不放大、不重绘、不添加圆角/阴影。 成品 `512×512` RGBA PNG，SHA-256 `581e38cdef8f1f68a87c7d70d7cd9c40e25ce49cdf87bab4a6ec02aa72e83303`。保留原件画面自带的白色填色，不误擦为透明。

核查：已依次实际打开官网原件、处理稿和最终.koma解包图标，并在浅色#F4F4F5/深色#18181B对照原形、填色、边界与留白。证据为根目录wave45_pkg_icons_review.png，包含原件/工作PNG/包内PNG及128/64像素槽位。图标未涉及重绘或低清放大；不把来源/哈希检查替代实图验收。App呈现留待用户指定的真机QA，本轮不操作设备。
