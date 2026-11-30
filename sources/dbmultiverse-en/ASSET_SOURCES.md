# 官方品牌图标制作与验收

- 官网声明原件：https://www.dragonball-multiverse.com/imgs/favicon.png，来自/en/read.html的<link rel="icon">；本次物理en0独立下载HTTP200。
- 原件 assets/icon-original.png：144×144 PNG；SHA-256 `38b0d6e309df604ae45cf2780f7b3f1e455cd2ef25c5548d2c985c32561a1342`。
- 成品icon.png：144×144 RGBA PNG；SHA-256 `f442353293ed3116ccf035bce0a8c342686fc18070e0037addbd2da85a41f98c`。
- 保留原件全部像素、边界、品牌填色；仅无损转存RGBA，不放大、不裁图、不自绘、不增加背景/阴影/圆角。没有使用漫画封面替代图标。
- 核查官网原件、处理稿、最终.koma包解出的实物，浅色#F4F4F5/深色#18181B审图记录于wave42_pkg_icons_review.png；原生尺寸≥96px。
- 品牌为Dragon Ball Multiverse创作者项目标识；图案权利归原权利人，不包含在代码Apache授权内。本轮不操作设备，App书源列表呈现留待真机QA。

## Icon Clarity Remediation (2026-12-01)
- Before: `144x144`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 144x144 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
