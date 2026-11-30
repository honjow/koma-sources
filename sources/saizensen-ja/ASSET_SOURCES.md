# 官方标识素材与验收

- 官方原件：https://sai-zen-sen.jp/webclip.png；本次物理 en0 无代理独立 GET，HTTP 200。
- 归属：星海社 / SEIKAISHA。仅用于识别来源，图像不属于代码 Apache-2.0 授权。
- 原件保留 `assets/icon-original.png`；原生 144×144 RGB PNG；SHA-256 `627062b18bf232e977c26d6f4f109452e294742d06f44d096894ce03d4cd42aa`。
- 成品 `icon.png`：144×144 RGBA PNG；SHA-256 `3bc43d7eeafd360c5425c056e5707bf915b130146c0192297d575e8f90a5a3f9`。
- 工艺：仅将原生144×144 RGB原件无损转存为RGBA；保留官网白色底和红色字标，像素尺寸与完整方形边界不变，不误抠白色。不放大、不裁切、不重绘，不添加阴影、圆角或底板。
- 核查链：官方原件已实际打开；处理稿和最终 `.koma` 解出的真实 icon 已在浅色 #F4F4F5 / 深色 #18181B 实物拼图 `wave43_pkg_icons_review.png` 复核。不使用封面、上游扩展图标或 AI 重绘。
- 本轮不操作设备，App 列表最终呈现留待用户真机 QA。

## Icon Clarity Remediation (2026-12-01)
- Before: `144x144`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 144x144 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
