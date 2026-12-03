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

## 0.1.5 高清图标重构与版本恢复（2026-12-03）

- 优先采用官网正版 android-chrome-256x256.png（#45B33B 绿底 + 22×9 官方像素方格字形，归档为 assets/official-256.png），零误差重建至 512×512 锐利方格图标。
- 官网原件归档：[`android-chrome-256x256.png`](https://skv-net.ch/images/style-8/android-chrome-256x256.png) 保存为 `assets/official-256.png`（256×256 PNG，SHA-256 `14488a16aff22a184d5aa8f0ab5c77bf50caae46c43987e9e9c32ab525d6e605`）。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `d612bf5788039e66043caa549107d9b1c63215aa60a549a45416f0a0ae5643b4`）。
