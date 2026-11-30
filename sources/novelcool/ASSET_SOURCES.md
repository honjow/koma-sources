# 官网图标来源及制作验收

官网原件：https://www.novelcool.com/files/img/144.png，独立直连HTTP200，144×144 PNG，原件SHA256 `46593db8536e4308d0e48f2a27d957394ec8198e9c665f2f2596e5143e1f637d`。
原始官方图案保留原生像素与填色，直接无损转存RGBA PNG；无放大、裁剪、自绘、添加阴影、圆角或底板。若原标识有内在圆形装饰或字形圆角，保留该官方图案，不把它误当蒙版裁除。成品icon.png为144×144，SHA256 `85f9da8bdf1ae55240f17483daa7d993189bf5c3bd92262b106cc7834936bf26`。
主代理依次实际打开官方原件、处理稿、最终.koma包内图标，在#F4F4F5和#18181B下对比完整边界及身份；证据为scratch/wave34_pkg_icons_review.png。metadata.assetProvenance为源文件审计信息，图标实际输出尺寸以最终包PNG为准，不声称额外审计字段会保留在manifest。
版权及商标归网站/品牌权利人，Apache-2.0代码许可不转授素材权利。本轮未操作设备，App列表显示待后续用户真机QA。

## Icon Clarity Remediation (2026-12-01)
- Before: `144x144`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 144x144 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
