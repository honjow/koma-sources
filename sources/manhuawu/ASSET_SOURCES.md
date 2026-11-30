# 漫画屋图标

- `icon.png` 取自 [漫画屋官网首页](https://www.mhua5.com/) 的桌面页眉。浏览器实查 `.in-header__logo` 的 CSS 背景是 [pic_nav_logo.png](https://www.mhua5.com/template/pc/default/images/pic_nav_logo.png?v=0504b75)。
- 官方 PNG 为 457×180，2026-11-19 取得，SHA-256 为 `8d768fcd29d6ed0d5dc2ca12dd5a9e64ba079cc7095babcceaae9cb29a90e3e3`。
- 从原图按 `(left=0, top=6, right=168, bottom=174)` 裁出左侧四色叶片和原白底，保留原像素，获得 168×168 完整方形。无额外底板、阴影或圆角。Keiyoushi 的 `src/zh/manhuawu` 图标仅用于核对四色标志。
- 0.1.15 及之前使用官网另一份应用图标 `app_logo.png`（猫图）。0.1.16 换成官网实际可见的页眉标志。

## Icon Clarity Remediation (2026-12-01)
- Before: `168x168`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 168x168 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
