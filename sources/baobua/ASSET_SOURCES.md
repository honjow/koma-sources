# Icon provenance

- Official source URL https://baobua.net/privid2/logo2.png
- Archived original `assets/official.png`, 148 × 29, SHA-256 `6f622ae9ef7de9079b07f02dfa68841e79e799d24c1818f167024d180579804f`.
- Package icon `icon.png`, 512 × 512, SHA-256 `ced76cb30617346dd2f662f6d8f4b6f36a3e1e322b13a5b615a44ffe85ac8788`.

Official header brand PNG. The original artist’s palette occupies the leftmost approximately 27 × 29 pixels. The package icon is a faithful 512 × 512 vector reconstruction of the orange outline and six holes sampled from that original. The orange is #DE6C26. The logotype is omitted from the icon. The vector is rendered directly onto a transparent square. ImageIO was used to decode the official PNG for review because its ancillary color profile could not be opened by Pillow.
No extra rounded mask, shadow, border or background was applied. The packaged icon is reviewed against the official asset on light and dark backgrounds.

## 0.1.4 原始像素恢复（2026-12-03）

- 从官网 original 148×29 解码后裁取左端完整 27×29 调色板像素块，水平居中置于 29×29 RGBA 透明正方形（保留完整渐变与原始像素，停止使用歪斜矢量重绘）。
- 成品：`icon.png`（29×29 RGBA，SHA-256 `d9467efa0ae254ff7cb4602b075b62de10fc6bb57d5b3c5febe0ca356165bd69`）。

## 0.1.5 高清图标重构与版本恢复（2026-12-03）

- 基于留存原件 assets/official.png（实际图案区 27×29 居中至 32×32）按 16× 整数倍最近邻无损放大重建 512×512 高清像素版本，完整保留右渐淡半透明像素。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `b222bf90efd4f09aba57a649bef115324914377975a3457acdf90f5a1b4fb1e7`）。
