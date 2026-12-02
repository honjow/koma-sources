# Plus Ultra Event Photos

纽约动漫展派对、华盛顿漫展走秀与会场摄影棚尽收镜头，不同摄影师拍下的造型和舞台风格各有辨识度。 [原站资料](https://plusultraentertainment.com/photos/)

**v0.1.2 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，无对应扩展。依据[官网照片目录](https://plusultraentertainment.com/photos/)、[普通相册](https://plusultraentertainment.com/animenyc-2024-nate-b-photography/)及[分组相册](https://plusultraentertainment.com/awesome-con-2025-photos/)。

| 原站 | Koma |
| --- | --- |
| Essential Grid 卡片包含活动标题、封面和相册链接。同一入口还混有第三方图库、预览和视频 | `get_manga_list` → `entries` 仅收录同站指定展会摄影栏目，去掉跨站或预览链接，使用目录顺序每页 6 条 |
| 原站目录为单页 | `search` 按目录标题匹配，`get_filters` 受宿主能力门控并提供空词倒序 |
| 普通相册正文网格展示照片；Awesome Con 2025 目录按摄影师分相册 | `get_manga` 返回标题与实图封面，`get_chapters` 以相册为章。Awesome Con 2025 展开同站摄影子相册 |
| 正文图在活动网格的图片元素中 | `get_pages` 按表内顺序去重，`get_image_request` 仅接受第一方上传目录路径 |
| 官网相册可匿名读取 | 无账号及外部设置 |

本地验证可搜索 `Otakon` 或 `AnimeNYC`。Awesome Con 2025 建议对照同一作品下不同摄影师相册。
