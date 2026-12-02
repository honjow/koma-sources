# 素材来源与制作

- `assets/official.ico` 是官网原件，含 16×16、32×32、48×48 三帧。SHA-256 `9a28181e70d33c55e13330c7748fbf6089021908b594389843082e285b314e21`。 [官网 favicon](https://www.gunnerkrigg.com/favicon.ico)
- `assets/official-site-title.jpg` 是官网页眉标题，240×90，SHA-256 `5af0b8fcec034062bc7086836e066b5d785a4c09a2775a282bc8202e8bad4e00`。用于核对站点标识，恢复的单字母 G 以 ICO 原件为准。另核对指定交接目录里的 `scratch/icon_refs/gunnerkrigg-en_ref.png`，该 256×256 参考图仍可见低清阶梯边缘。 [官网页眉原件](https://www.gunnerkrigg.com/images/title2.jpg)
- 旧稿为 48×48 的 ICO 最大帧转存，SHA-256 `79f48f8d2bb63fde567464a7de1408103dba02c587f9d276db42dd4e7357e1a9`。未找到更大的官方单字母文件。成品沿 ICO 原有的衬线、横笔和内外曲线以贝塞尔曲线重建轮廓，抗锯齿采样。紫金渐变从原帧采样，先用邻近实色像素补齐边缘颜色，再双三次插值，以免透明区域的黑色混入。
- [成品](icon.png) 为 256×256 RGBA 的恢复稿，主体置于透明正方形中。SHA-256 `94003168dd8dce969d30db953907f0b09bcee511e2480ee708666ee64282d2bb`。已打开原件和成品，对照白底及深底的 160、64、32 px 实图。安装包与 App 书源列表待验。原图权利归原作者及权利人。
