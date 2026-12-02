# skV-NET Cosplay

瑞士漫展摄影社群把角色走秀、比赛和人像都拍进相册，在伯尔尼英雄节与小型同好聚会之间留下不同规模的现场。 [原站资料](https://skv-net.ch/gallery/)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

收录 skV-NET 公开相册中标题标示 Cosplay 的真人漫展摄影，覆盖 HeroFest、Chibi-Con、MCM London 等。分级为 `suggestive`。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，无对应域名。对照[原站相册目录](https://skv-net.ch/mobilegallery/allgallery.php)、[HeroFest 相簿](https://skv-net.ch/mobilegallery/gallery.php?a=753)及[伦敦相簿](https://skv-net.ch/mobilegallery/gallery.php?a=738)。

| 原站 | Koma |
| --- | --- |
| `allgallery.php` 是完整相簿 HTML，视频等内容使用其他链接 | `browse` 以相簿链接为准，按标题限制为 Cosplay，相簿 ID 去重，每页 12 本 |
| 无专属 Cosplay 搜索界面 | `search` 匹配目录标题 |
| `gallery.php?a=…` 为相簿，原序列出可点击照片 | `get_manga` 与 `get_chapters` 对应一章，`get_pages` 只取内容区原图入口 |
| `getImage.php?p=…` 返回真实图片流，封面由直链缩略图承载 | `get_image_request` 验证同站路径及 40 位相片标识，交由宿主匿名下载 |
| 无需站点身份验证 | 无账号或外部设置 |

验收可对照 `Chibi-Con` 及 `MCM London` 搜索返回的多个相簿，打开正文首、末图并检查图片比例。
