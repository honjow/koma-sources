# The Property of Hate

Sarah Jolley 的原创幻想故事。Hero 和电视脑袋 RGB 在情绪与观念会变成实物的世界里旅行。书源仅收录作者公开的英语正篇，出版合作方将纸本列入适读目录，并提醒故事含少量惊悚情节。 [作者站](https://jolleycomics.com/TPoH/) [授权出版项目](https://www.kickstarter.com/projects/topatoco/the-property-of-hate-volume-4/description) [适读目录](https://topatoco.com/collections/all-ages-reading)

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。 [ThePropertyOfHate.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/thepropertyofhate/src/eu/kanade/tachiyomi/extension/en/thepropertyofhate/ThePropertyOfHate.kt) [上游分级声明](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/thepropertyofhate/build.gradle.kts)

| 行为 | 原站与上游 | Koma 调用和实现 |
| --- | --- | --- |
| 目录、详情、搜索 | 上游一部作品，无最新栏目与独立搜索。 | `get_listings` 登记一个作品目录。列表、详情返回第一话标题页直链。以作品名、作者和简介做本地搜索，兼容旧请求的连载状态。仅第一页返回本作。 |
| 章节 | `/TPoH/` 打开当前话。跳转框中的普通选项提供章节，激活章在 `optgroup` 中列出页号。 | `get_chapters` 以章节路径去重，保留普通与激活章的位置。默认从头，设置可反序展示。 |
| 页表 | 章地址返回当前章的连续数字页选项。 | `get_pages` 仅取该章一个文档，按原顺序保留当前章内的真实选项。 |
| 阅读 | 上游请求单页文档并取 `.comic_comic > img`。 | `get_image_request` 按当前页访问相同文档。正文仅采用本站的 TPoH 图片路径。 |
| 认证及翻译 | 作者的翻译与其他漫画在单独页面，纸本在出版合作方页面。 | 范围限定原作公开英文章页。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

列表与搜索读取 `args.page.cursor`，第 2 页起结束。章节顺序只读请求设置 `chapterOrder_tpoh`。上游以裸域为作品地址，当前通用 Mihon 路径规则需要非空路径标识，源入口暂不声明裸域导入映射。

真机可搜 Sarah Jolley、Hero 或 RGB。测试 The Hook 与 Script 的首末页，切换倒序后核对续读方向。
