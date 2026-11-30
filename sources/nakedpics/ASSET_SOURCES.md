# NakedPics 官网图标素材与验收

- 官网原件URL：https://hotnakedwomen.com/favicon/apple-touch-icon.png
- 本次独立直连下载HTTP200，180×180 RGBA PNG，原件SHA256 `19863b179ddbd970b4bde7980eb5212d7ffb687c61960bf909aeacb4d333905f`；官网link rel=apple-touch-icon与地址对应，固定上游身份和官网标题共同核准。原始字节在dist/wave-33/evidence/probe/nakedpics/official.icon。
- 制作：原件为透明背景红色H标识，逐像素保留原形及色彩，无裁切、缩放、底板、阴影或圆角蒙版；仅以PNG RGBA无损保存。
- 成品180×180 RGBA icon.png，SHA256 `32a6ed2a309835df1cae9c4e8dab8540650c2c3b996b148acd898c30f0f64cce`。保留原生分辨率，不用低清拉伸制造高清。
- 主代理先打开官方原件，再打开处理稿，最后从最终.koma解包并核对PNG字节，在浅底#F4F4F5、深底#18181B及64/32px实图检查身份、边界和留白；证据scratch/wave33_pkg_icons_review.png。最终图标与制作目录原件分别留证，不以哈希或解码替代实图检查。
- 品牌、商标及图标权利归原权利人；代码许可证不转授素材权利。未操作设备，App书源列表真实呈现尚待用户真机QA。

## Icon Clarity Remediation (2026-12-01)
- Before: `180x180`
- After: `icon.png` (`512x512`)
- Method: Rendered official safari-pinned-tab.svg cleanly at 512x512 in official coral-red on pure white.
- Official High-Res Reference: `https://hotnakedwomen.com/favicon/safari-pinned-tab.svg` archived in `assets/official-safari-pinned.svg`
