# 图标素材

- [官网原始标识](https://cospix.net/static/img/cpn-logo-200.png)，`assets/official.png`，200×200。SHA-256 `2d3f3ccbe5e38776b789fff122f4bfc0a353f0eb03cf89a44d6e94dd9b1a97ce`。
- `icon.png`，200×200，SHA-256 `3cd98588d19e867d3f61cd95c1c766cd34a8de36e2f580385b00f030c801febe`。原图以等比缩小限制在 512 px 内，较短一边补透明像素。保留完整图案、原有填色和透明边缘。
- 对照官网原件、工作图、最终包内图标，在浅色和深色背景检查标识、四边和小尺寸清晰度。宿主机已做解码及视觉复核，App 书源列表验收待执行。

## Icon Clarity Remediation (2026-12-01)
- Before: `200x200`
- After: `icon.png` (`512x512`)
- Method: Reconstructed crisp 512x512 vector COSPI + translucent overlapping X matching official #00C9E3 200x200 branding.

## 0.1.6 原始像素恢复（2026-12-03）

- 直接逐字节恢复官网 200×200 原图 assets/official.png 为 icon.png，保留原饱满 COSPI 与双色 X 字标。
- 成品：`icon.png`（200×200 RGB，SHA-256 `2d3f3ccbe5e38776b789fff122f4bfc0a353f0eb03cf89a44d6e94dd9b1a97ce`）。

## 0.1.7 高清图标重构与版本恢复（2026-12-03）

- 保持 #00C9E3 官方青底，按 200×200 原件精确重建「COSPI」纯白几何字标及半透明叠加双交叉「X」标志。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `0b20eb701dd7bcd90987c828d01f52a48a593818fa2657efe8ee50a633f4827a`）。
