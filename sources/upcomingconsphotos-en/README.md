# UpcomingCons Convention Photos

收录 UpcomingCons 公开漫展摄影首页，包含 Anime Midwest、Anime-zing! 与 Meta Con。展会现场服装及摄影边界对应 `suggestive`。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，无对应扩展。原站路径依照[摄影首页](https://upcomingcons.com/all-pictures)和 [Anime Midwest 2026 相册](https://upcomingcons.com/upcomingcons/42148-Anime-Midwest/pictures)。

| 原站 | Koma |
| --- | --- |
| `.conpix` 展会卡片含年度、名称和站方原生缩略图。测试的 `?page=2` 与原首页相同 | `get_manga_list` → `browse` 用所见首页索引，每页 4 本，`args.page.cursor` 递进到末页 |
| 首页没有有效的分页检索接口 | `search` 在首页按标题查询，继续接受旧请求的倒序参数 |
| `/upcomingcons/{event}/pictures` 含标题、活动简介和按序的单图页 | `get_manga`、`get_chapters` 与 `get_pages` 对照目录，章节映射到相册，页表稳定使用单图入口 |
| 单图页正文引用 Rails 原图入口，入口自动重定向到站方 S3 | `get_image_request` 按需解析单图页，将站方的原图入口交给下载器。书源不保存临时 S3 查询串 |
| 目录、相册、照片和缩略图可匿名访问 | 不使用账户或登录状态 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

本地验证可搜索 `Anime Midwest`，检查顺序翻转、2025／2026 相册页序以及脱离网站登录状态的图像下载。
