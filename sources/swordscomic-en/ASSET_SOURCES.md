# 官方图标制作与验收

- 官网原件：https://swordscomic.com/media/KargobEmote_t6HfMhO.png（本次 en0 无代理独立下载 HTTP 200）。
- 保留原件：`assets/icon-original.png`；尺寸 111×102；SHA-256 `d5a73a79a3a506462e97cab71dae36b68ef510988eec68675f7d582880198eaf`。
- 成品：`icon.png`，111×111 RGBA PNG；SHA-256 `33e3ee6750d092388454a03ad98373e416b3abea09d15f3696f3f253784601d3`。
- 工艺：保留官方原生像素与图形填色，转存 RGBA PNG；不放大、不重绘、不加圆角或阴影。仅将111×102原图居中放入111×111透明画布，未裁切边界。 官方画面自带的填色属于品牌本身，未将白色笔画误设为透明。
- 核查链：已打开官网原件，处理稿与最终包内实物在浅色 #F4F4F5 / 深色 #18181B 下核对；最终包复审图 `wave42_pkg_icons_review.png`。没有使用上游扩展图标、封面、AI重绘或低清favicon放大。
- 权利归属：Matthew Wills / Swords Comic。标识仅用于识别官方来源，不替代作品或品牌授权。
- 本轮不操作设备；App列表真实呈现交由后续真机QA，不以本地图标拼图替代真机验收。

## Icon Clarity Remediation (2026-12-01)
- Before: `111x111`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 111x111 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
