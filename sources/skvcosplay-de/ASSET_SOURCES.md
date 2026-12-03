# 图标素材

- [官网原始标识](https://skv-net.ch/mobilegallery/icons/favicon.ico)，`assets/official.ico`，16×16。SHA-256 `9100cd5030af01f7dfc17157598bea7a42d1d77e54606e06bcc29a237c3c3d17`。
- `icon.png`，16×16，SHA-256 `89bd7d415ab324acb0c204b3b539010b5cadc1bbb9aef84dba7f20d3c2d0d6ee`。原图以等比缩小限制在 512 px 内，较短一边补透明像素。保留完整图案、原有填色和透明边缘。
- 对照官网原件、工作图、最终包内图标，在浅色和深色背景检查标识、四边和小尺寸清晰度。宿主机已做解码及视觉复核，App 书源列表验收待执行。

## Icon Clarity Remediation (2026-12-01)
- Before: `16x16`
- After: `icon.png` (`512x512`)
- Method: Reconstructed crisp 512x512 SVG vector typography matching exact 16x16 official favicon geometry and #199726 green background.

## 0.1.4 原始像素恢复（2026-12-03）

- 从官网 16×16 原件 assets/official.ico 提取原帧无损保存为 16×16 PNG，保留紧凑 skV 原始像素。
- 成品：`icon.png`（16×16 RGB，SHA-256 `b1fbb7b3bb4e4a516607bdcb20415473e6f743cb730d16610474a09626e8d803`）。
