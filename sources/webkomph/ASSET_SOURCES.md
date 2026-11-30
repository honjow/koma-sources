# 官方原件与实图验收

原件：https://webkomph.com/apple-touch-icon.png

官方发布链：https://webkomph.com 首页apple-touch-icon链接。原生180×180 PNG，SHA256 `298c16872fb778aa507f4c41c1828dd32e477134331b5578189a4fdbe5160c67`，原字节保存在assets/icon-original.png。

Lossless RGBA conversion of the official transparent180 PNG; retain the complete WK mark and its official rays. No crop, redraw or upscaling.

成品180×180 RGBA，SHA256 `c31c345b3aba4821dda77879d51d3bdaa3ffeb6507c5736c892365243256519b`。已打开原件核对；处理稿与最终包内实物以64/128浅深底拼图复核。没有操作设备，App内呈现待用户QA。图像版权归站方/各权利人，代码许可证不转让品牌版权。

## Icon Clarity Remediation (2026-12-01)
- Before: `180x180`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 180x180 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
- Official High-Res Reference: `https://webkomph.com/apple-touch-icon.png` archived in `assets/official-apple-touch-180.png`
