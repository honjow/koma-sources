# 素材来源与制作

- 官方原件 [官网图像](https://www.wormworldsaga.com/images/Background_Main_2022.jpg)
- 原件 `assets/official.jpg`，1024 × 623，SHA-256 `f0b2bd3383525ca5393bef24c914da921b725ecf6fcfaa17789936807784922c`
- 处理方式。从作者官网页头分离品牌标题中的龙焰徽记，沿原画徽记外缘去掉页头背景。保留原有环形轮廓，方形透明画布不放大。
- 成品 `icon.png`，149 × 149 RGBA PNG，SHA-256 `d0eecc85ab0c0cec0d93da2ebf46e9f191253e3b31d365777bcb00b706bc18ec`

官网链接中的 192 px 和 180 px favicon 路径实测 HTTP 404，因此核对原生页头实图。
浅色与深色背景核对使用最终包内图标。原始作品与图形权利由各自权利人保留。

## Icon Clarity Remediation (2026-12-01)
- Before: `149x149`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 149x149 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
