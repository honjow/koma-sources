# 图标来源与加工

《El Sistema D13》作者页的 Joan Tretze 自画像，Stage A 选定为该站身份图，保留原画内容及边界。 成品只用于标识连接的原站。原图归权利人，官网公开提供原件不等于对标识授予通用再分发许可。

- 原件为 `assets/BioRedux.png`，400 × 397，SHA-256 `0f95d3f0691cd42d2cf83e4a46303f11e7b8ed42f6d43a46a2001c5a3a9d9b15`。[原始文件](https://www.elsistemad13.com/wp-content/uploads/2012/04/BioRedux.png)
- 成品为 `icon.png`，424 × 424，SHA-256 `87a3008b759e501b3363c1def23736788f496fe320a5f604a0a81a89535d1321`。不缩放，居中透明留边至 424 × 424。无新增底板、阴影或圆角蒙版。

在书源目录执行以下命令可重建。

```sh
mkdir -p assets
curl -fL 'https://www.elsistemad13.com/wp-content/uploads/2012/04/BioRedux.png' -o 'assets/BioRedux.png'
python3 - <<'PYTHON'
from PIL import Image
im = Image.open("assets/BioRedux.png")
out = Image.new("RGBA", (424, 424))
out.alpha_composite(im.convert("RGBA"), ((424-im.width)//2, (424-im.height)//2))
out.save("icon.png", optimize=True)
PYTHON
shasum -a 256 'assets/BioRedux.png' icon.png
```
