# Identity asset

当前来源为[拷貝漫畫官方下载页](https://www.mangacopy.com/download)标注的 Android 3.1.0 客户端 `com.copymanga.app`。清单声明的图标文件为 `res/mipmap-xhdpi/ic_launcher.png`，120×120。包下载地址为 https://s3.mangafunb.fun/project/apk/copy/copymanga.release_20261028_3.1.0.apk ，仅解包取图。

以原图边缘最常见的实色 RGB(24, 144, 230) 补齐外圆角遮罩的半透明区域。保留全部 13526 个原不透明像素和原蓝白图案，由 App 统一裁圆角。新旧与官网原图的浅深对照及逐像素回执见 Koma 本地 `new-source-ports/copy-icon-size`。旧图来自官网 CSS 精灵矩形，68×67 画布中有效蓝色标识为 60×60，导致列表里额外缩小一圈。

官方图 SHA-256：`a58c055bca5a3c0fd0f51d84d4eace35beb21c74a306afc3043d356ffc81734d`。当前 `icon.png` SHA-256：`afd60cb428a420ab2b053645dba5d9044f962366bf74046613e1b490c3397255`。

## Icon Clarity Remediation (2026-12-01)
- Before: `120x120`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 120x120 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
