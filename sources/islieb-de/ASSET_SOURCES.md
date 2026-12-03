# 图标来源与加工

作者在官网链接页使用的 islieb 身份头像，原画自带白角与圆形色彩，保持方形画面和原像素。 成品只用于标识连接的原站。原图归权利人，官网公开提供原件不等于对标识授予通用再分发许可。

- 原件为 `assets/islieb-comics.jpg`，300 × 300，SHA-256 `bcf747096e878a14088abef5d75a8117e51692da409e543241ea662f35ed340e`。[原始文件](https://islieb.de/blog/wp-content/uploads/2022/10/islieb-comics.jpg)
- 成品为 `icon.png`，300 × 300，SHA-256 `03c0ff7049da9e19373e8bd4588ad354f7dcfca68ebc1b27062949f684e1a185`。原尺寸转 RGBA PNG。无新增底板、阴影或圆角蒙版。

在书源目录执行以下命令可重建。

```sh
mkdir -p assets
curl -fL 'https://islieb.de/blog/wp-content/uploads/2022/10/islieb-comics.jpg' -o 'assets/islieb-comics.jpg'
python3 - <<'PYTHON'
from PIL import Image
im = Image.open("assets/islieb-comics.jpg")
im.convert("RGBA").save("icon.png", optimize=True)
PYTHON
shasum -a 256 'assets/islieb-comics.jpg' icon.png
```
