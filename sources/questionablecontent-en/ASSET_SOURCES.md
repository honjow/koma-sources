# Questionable Content 图标来源

- 原件是[官网声明的 Android 图标](https://www.questionablecontent.net/favicon/android-icon-192x192.png)，PNG 192×192，HTTP 200。另下载[官网页头字标](https://www.questionablecontent.net/images/logo2026.png)，PNG 640×191，作为身份对照。
- 官方白色 QC 字形和蓝底已经是完整正方形。采用官网 192×192 PNG 原字节，保留图案和原色。
- 已在浅色、深色背景核对官网原件、处理稿、包内实物边界和字形。三者逐字节相同，Pillow 解码通过。App 书源列表实机呈现依本批范围留待验收。

## Icon Clarity Remediation (2026-12-01)
- Before: `192x192`
- After: `icon.png` (`512x512`)
- Method: Reconstructed crisp 512x512 SVG vector cerulean #1A91C3 + condensed white QC eliminating blurry bilinear upscale.

## 0.1.6 原始像素恢复（2026-12-03）

- 直接逐字节恢复留存原图标 assets/previous-icon.png（192×192 RGBA）为 icon.png，保留原粗厚圆角 QC 标识。
- 成品：`icon.png`（192×192 RGBA，SHA-256 `c9b026275564c5c3a5e72e7ee27193c7dd11479acff82df434205ce5d39f7e0c`）。

## 0.1.7 高清图标重构与版本恢复（2026-12-03）

- 保持 #1A91C3 官方蓝底，使用 G² 曲率连续超椭圆左半环与水平平直右臂重建「QC」矢量曲线，并内收 Q 尾根部平滑衔接。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `67fd05df09adfc062219b80dba680a2640da2b348b0a600314de7a1e38621395`）。
