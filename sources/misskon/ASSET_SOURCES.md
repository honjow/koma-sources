# MissKon 图标来源

- 原件是[官网首页](https://misskon.com/)用作快捷图标的 [favicon.ico](https://misskon.com/media/2023/12/favicon.ico)，ICO，选取 64×64 像素帧，HTTP 200。视觉对照还包括[官网页头标识](https://misskon.com/img/logo.2026.v5.png)，PNG 210×90。
- ICO 原件带圆角透明蒙版和浅红描边。用原有的红色 RGB(191, 54, 12) 填满四角并去掉描边，保留白色 MissKON 字形、抗锯齿边缘和原比例，再用 Lanczos 放大到 192×192 PNG。
- 已在浅色、深色背景比对官网原件、处理稿、包内图标，核对字形、实角和留白。包内 PNG 与处理稿逐字节一致，Pillow 解码通过。App 书源列表实机呈现依本批范围留待验收。

## Icon Clarity Remediation (2026-12-01)
- Before: `192x192`
- After: `icon.png` (`512x512`)
- Method: Reconstructed crisp 512x512 vector bold white MissKON on official #B83200 square.

## 0.1.4 原始像素恢复（2026-12-03）

- 直接逐字节恢复留存原图标 assets/previous-icon.png（192×192 RGB）为 icon.png，保留原紧凑加粗 MissKON 字标。
- 成品：`icon.png`（192×192 RGB，SHA-256 `420b8aaccf5ae5bd2e952e56d43fc52b4450b5997ffbe11b49680818deff30ff`）。

## 0.1.5 高清图标重构与版本恢复（2026-12-03）

- 保持 #BF360C 砖红底，对照官网 64×64 favicon.ico 改用锁定统一基线/顶线的锐利平切无衬线字形矢量重构「MissKON」。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `79cdf0e1a2c56b90f85130b8e0ec064bcaa1d620e3acd29035a07f0f671800a3`）。
