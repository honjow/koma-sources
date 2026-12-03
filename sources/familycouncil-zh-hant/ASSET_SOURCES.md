# 图标素材

- [官网原始标识](https://www.familycouncil.gov.hk/favicon.ico)，`assets/official.ico`，32×32。SHA-256 `4a07a62f077ea81aeaa4bade68285b33ca20d755913b1e4400a55ae74fbf3a4f`。
- `icon.png`，32×32，SHA-256 `eeb171e208ac7ed855e80af7329481a730b5e90be242663646645ee2a80f364f`。将官网已验证的 32×32 ICO 原生帧转存为 PNG，保留原像素大小。另查官網分享圖連結，回傳 HTTP 404。保留完整图案、原有填色和透明边缘。
- 对照官网原件、工作图、最终包内图标，在浅色和深色背景检查标识、四边和小尺寸清晰度。宿主机已做解码及视觉复核，App 书源列表验收待执行。

## Icon Clarity Remediation (2026-12-01)
- Before: `32x32`
- After: `icon.png` (`512x512`)
- Method: Redrew official 32x32 favicon faithfully at HD (512x512) preserving exact orange (#F7931C) calligraphic 「愛」 with centered heart on pure white square.

## 0.1.6 原始像素恢复（2026-12-03）

- 从官网 32×32 原件 assets/official.ico 提取原帧无损保存为 32×32 RGBA PNG，保留原书法体「愛」原始像素。
- 成品：`icon.png`（32×32 RGBA，SHA-256 `8b15e159a6d61d5373b285ce805149c7f1e89dcf105882a1370897d047d21b59`）。
