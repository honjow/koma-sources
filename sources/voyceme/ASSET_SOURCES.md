# 官方素材与验收

原件：https://cdn.voyce.me/system/icons/vm-image.png。HTTP200，原SHA256 `a0769c43a06897e93349a23f8dad9515148e8b7304f5c9e6fb4f9a47f31777f3`，原字节保存在assets/icon-original.png。原生尺寸[148, 148]。

Remove the official dark matte by reversing its native antialias blend, preserve the sampled official red VM mark, crop transparent exterior and center at native resolution. No redraw or upscaling.

成品126×126 RGBA PNG，SHA256 `61271a3b112c5fc56659f287e134fa267bc61ff84620a1134f297ebff4b2fcb3`。没有放大favicon或绘制替代标识。原件已打开核对，最终包内实物再做双底64/128审图，见wave37_pkg_icons_review.png；没有操作设备，App呈现待用户QA。品牌版权不因Apache代码许可证转让。

## Icon Clarity Remediation (2026-12-01)
- Before: `126x126`
- After: `icon.png` (`512x512`)
- Method: Reconstructed crisp 512x512 geometric double-chevron V matching official 126x126 emblem.

## 0.1.6 原始像素恢复（2026-12-03）

- 直接逐字节恢复留存官网原图 assets/icon-original.png（148×148 RGBA）为 icon.png，保留原有深黑底板与双折 V 标识。
- 成品：`icon.png`（148×148 RGBA，SHA-256 `a0769c43a06897e93349a23f8dad9515148e8b7304f5c9e6fb4f9a47f31777f3`）。

## 0.1.7 高清图标重构与版本恢复（2026-12-03）

- 基于 148×148 原件实测轮廓坐标精确多边形向量重建 512×512 锐利双层「V」标识（下采样 MAD 1.58/255）。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `008050a8b7405772eb1a94ac399789d761c6ba721f55a2669b08c8c91536310a`）。
