# The Wormworld Saga

Daniel Lieske 的免费奇幻长篇。本站英语正篇与周年特辑直接使用作者官网的公开阅读内容。该故事的纸本书目归为儿童读物，原站未标明数字年龄分级或作品完结状态。 [作者说明](https://www.wormworldsaga.com/about.php) [儿童版书目](https://books.google.com/books/about/The_Wormworld_Saga_Vol_1.html?id=Yrg1swEACAAJ)

## 移植前的源码对照

对照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的完整 Git 树，未发现此作品的独立扩展。以原站首页和英语读章 HTML 为上游，宿主投影参考仓内 `harpygee-en` 的单作品目录、搜索范围与 `GroupedChapters`。

| 操作 | 原站与 Koma 映射 |
| --- | --- |
| 目录、筛选、搜索、详情 | 单作目录。匹配站名、作者与简介；连载状态未标明，旧搜索请求可传状态参数。空结果停页。 |
| 章节 | 首页章封 `img.cover` 中实际发布的编号与特辑。按原站正篇及特辑归档顺序编号，不收录预览稿、商品或语言切换链接。 |
| 正文 | 单次获取指定章节英语阅读 HTML。按文档顺序提取 `src` 或 `data-src` 正文图，使用原站重定向后的 `/panels/en/` 路径，保留原图边界和拼接顺序。 |
| 封面、图片请求 | 首图直接引用原站公开图，不从目录展开时请求各章节。图片限定第一方 HTTPS。 |
| 设置 | 可倒序显示目录，保持宿主 `readingOrder` 不变。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

回归搜索可使用 `Jonas` 和 `Daniel Lieske`，阅读从 Chapter 1 到 Chapter 12，并可验证 10th Anniversary Special Chapter。
