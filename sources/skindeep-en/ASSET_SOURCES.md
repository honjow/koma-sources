# Skin Deep 图标来源

- [官网原始 PNG](https://www.skindeepcomic.com/apple-touch-icon.png)，声明页面为[官网首页](https://www.skindeepcomic.com/)。
- 官网以 apple-touch-icon 公开使用该 PNG。关于页列出漫画与标识的版权、创作署名，未见针对该图标的单独开放授权。 [官网作品资料](https://www.skindeepcomic.com/about/)
- 原件保留在 `assets/apple-touch-icon.png`，与源目录 `icon.png` 逐字节相同。沿用官网自身的橄榄绿方底与完整边角。
- 本地重新抓取为 HTTP 200，Pillow `Image.load()` 识别为 180×180 RGBA PNG。原件和 `icon.png` 的 SHA-256 均为 `0412b5136d68170a2f61f5d7530ded5f9c5d1bfcc80eb8f83c224958a8b46ce5`。

- 已打开本地原件、源图和包内图，并核对浅白、中灰、深黑底上的 40、48、56 px 渲染。包内图与前两者逐字节一致。审核文件为 `skindeep-en-review.png` 与 `original-source-package.png`，本次检查在桌面完成。
