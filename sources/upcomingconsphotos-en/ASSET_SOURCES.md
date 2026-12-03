# 图标素材

- [官网原始标识](https://i.ani.me/0106/4910/favicon.png)，`assets/official.png`，32×32。SHA-256 `bcebc791c279cff833eb64ac1e64e5946ecf58d7ce21176d7b14f714cc071b21`。
- `icon.png`，32×32，SHA-256 `478edfb2811f0dfc78f14f3de0acd23b3b872b43b0797ce52b888d5ebab7b2ee`。原图以等比缩小限制在 512 px 内，较短一边补透明像素。保留完整图案、原有填色和透明边缘。
- 对照官网原件、工作图、最终包内图标，在浅色和深色背景检查标识、四边和小尺寸清晰度。宿主机已做解码及视觉复核，App 书源列表验收待执行。

## Icon Clarity Remediation (2026-12-01)
- Before: `32x32`
- After: `icon.png` (`512x512`)
- Method: Reconstructed crisp 512x512 SVG vector diagonal gradient + italic serif UC matching official 32x32 icon.

## 0.1.6 原始像素恢复（2026-12-03）

- 直接逐字节恢复官网 32×32 原图 assets/official.png 为 icon.png，保留原斜连笔花体 UC 像素与斜对角渐变底。
- 成品：`icon.png`（32×32 RGB，SHA-256 `bcebc791c279cff833eb64ac1e64e5946ecf58d7ce21176d7b14f714cc071b21`）。

## 0.1.7 高清图标重构与版本恢复（2026-12-03）

- 基于 32×32 原图精确斜线分区与蓝调双色渐变重建 512×512 锐利花体「UC」矢量图标。
- 成品：`icon.png`（512×512 RGB，SHA-256 `df983827327f5cd781965ff97ca6b171c51222592c0e3d40d07a1e9bc6eba06c`）。
