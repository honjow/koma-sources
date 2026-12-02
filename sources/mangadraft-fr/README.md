# MangaDraft

法国 MangaDraft SAS 运营的数字漫画平台，收录作者及出版社发布的法语漫画与竖屏漫画。此源只收录可匿名访问的法语全年龄作品及其中符合原站开放条件的免费章节。

## 移植前的源码对照

[Keiyoushi MangaDraft 固定版本](https://github.com/keiyoushi/extensions-source/tree/3d10cf18f29fa561364c51a82e153362402faee8/src/all/mangadraft)的目录按 `order=popular/news` 请求，旧搜索调用目录 API 却未发出关键词，章节解析依赖详情旧 HTML。现版官网采用自动补全和分组章节 API。

| 宿主入口 | 原站与书源行为 |
| --- | --- |
| `get_listings`、`get_manga_list` | 人气和最新以法语目录 API 及 `args.page.cursor` 翻页，原站 `links.next` 决定停止，详情复核地区可访问性。 |
| `search` | 官网 autocomplete 接收实际关键词，匹配到的作品详情逐条核对语言、年龄、地区与返回的作品 ID。 |
| `get_manga`、`get_chapters` | `window.project` 统一作品准入并保留简介与免费模式。章节 API 取分组的公开免费末级分类。原站仍会对 `price=0` 的章节收取点数，故 `price_credit` 也须为零。 |
| `get_pages`、`get_image_request` | 以用户打开的类别 ID 进入原站 reader，从 `window.firstPage` 定位同类别页表。复核章节权限及每张图片的匿名可读性，按原站页序输出无票据图片。 |

无账号、设置或筛选入口。访问边界见 [protocol.rs](src/protocol.rs)。 [原站目录](https://www.mangadraft.com/catalog)
