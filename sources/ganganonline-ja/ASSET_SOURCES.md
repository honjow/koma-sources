# ガンガンONLINE 图标素材

- 官网声明的 `16_16.ico` 返回 HTTP 200，包含 16、32、48 和 256 像素正方形帧。采用最大 256×256 帧，它保留原有的青色底、白色吉祥物和完整四角。官网页头标识 PNG 为 2460×374 像素，用于辨认站点品牌。 [官网 ICO](https://www.ganganonline.com/16_16.ico) · [官网页头标识](https://www.ganganonline.com/assets/header_logo.png)
- 成品为 256×256 RGB PNG，直接转换官方方形 ICO 帧，保留每个像素和原站配色。已核对原件、处理稿及包内图在浅色和深色背景下的方形边界与图案，包内图与处理稿逐字节一致，并通过 Pillow 解码。
- 本批图标验收覆盖本地包内资源，App 书源列表实际呈现留待真机验收。

## Icon Clarity Remediation (2026-12-01)
- Before: `256x256`
- After: `icon.png` (`400x400`)
- Method: Replaced blurry 256x256 icon with official crisp 400x400 OGP mascot artwork (top.jpeg).
- Official High-Res Reference: `https://www.ganganonline.com/assets/ogp/top.jpeg` archived in `assets/official-ogp-400x400.jpeg`
