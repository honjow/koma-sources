# 茶文の漫画工房

茶文湯治的独立原创漫画站。站点明确免费公开阅读，并允许个人缓存。书源收录正式漫画目录，正文仍从作者站点获取。

## 移植前的源码对照

固定 Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 无此源。对照 [作者目录](https://chafumi.com/contents.html)、[官方阅读器](https://chafumi.com/viewer.html) 及 Koma 书源 ABI。

| 功能 | 原站 | Koma |
| --- | --- | --- |
| 顶层目录 | 漫画作品在 contents.html 分组展示，独立插图栏侧重绘画。 | get_listings 提供一个作品栏目，排除插图栏。get_manga_list 读取完整目录，没有后续分页。无独立漫画首页或浏览筛选。 |
| 检索 | 站点提供静态完整作品目录。 | search 在作品标题和作者名匹配，空查询返回全部，未匹配结束。 |
| 详情 | 各作品区块有标题、简介、正式章节及章节封面。 | get_manga 读取对应区块，用首章节封面作为作品封面。 |
| 目录 | 各篇 onclick 使用 window.open 将章 ID 作为 window.name 交给阅读器。 | get_chapters 依目录顺序枚举章，查看阅读器清单取得实际页数。 |
| 页表 | 阅读器以章 ID 选择 manga_url、manga_first_page 和 manga_last_page，使用三位数字的 JPG 文件名。 | get_pages 逐章解析同一清单，返回完整闭区间。get_image_request 只放行官方 HTTPS 图片。 |
| 访问与分级 | 原站明确免费，长篇包含中学生和高中生向的奇幻漫画。 | safe，nsfw=false。沿用普通 HTTPS 和匿名访问。 |

参考 [原站访问与个人缓存说明](https://chafumi.com/#terms_of_service)。
