# 图标来源与加工

原站的正式 Citytoon 字标，透明原件完整保留字形和站方自带的色彩。 成品只用于标识连接的原站。原图归权利人，官网公开提供原件不等于对标识授予通用再分发许可。

- 原件为 `assets/citytoonLogo-1.png`，819 × 861，SHA-256 `dc06c80f5c89faf64777b7307f18d8e46a47f12dbd04d0367b1aff2a395cfb33`。[原始文件](https://citytoon.org/wp-content/uploads/2022/03/citytoonLogo-1.png)
- 成品为 `icon.png`，900 × 900，SHA-256 `603cc1b2e361d557bdbf2b5d426b2f6a618be15f2d9662bd0c9a6a160417e6b3`。不缩放，居中透明留边至 900 × 900。无新增底板、阴影或圆角蒙版。

在书源目录执行以下命令可重建。

```sh
mkdir -p assets
curl -fL 'https://citytoon.org/wp-content/uploads/2022/03/citytoonLogo-1.png' -o 'assets/citytoonLogo-1.png'
python3 - <<'PYTHON'
from PIL import Image
im = Image.open("assets/citytoonLogo-1.png")
out = Image.new("RGBA", (900, 900))
out.alpha_composite(im.convert("RGBA"), ((900-im.width)//2, (900-im.height)//2))
out.save("icon.png", optimize=True)
PYTHON
shasum -a 256 'assets/citytoonLogo-1.png' icon.png
```
