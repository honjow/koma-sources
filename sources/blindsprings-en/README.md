# Blindsprings

Kadi Fedoruk 的全彩奇幻网漫，讲述 Tamaura 与精灵立下契约、重返三百年后的世界。作者将正篇标为全年龄。收录原站公开编号正篇及 Book Two 的 Prologue。 [作者介绍与分级](https://www.blindsprings.com/about) [原站归档](https://www.blindsprings.com/comic/archive)

## 移植前的源码对照

Keiyoushi 固定树 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无本作独立扩展。参考 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt) 的 ComicControl 访问路径，本作章界以原站为准。

| 操作 | 原站与 Koma 映射 |
| --- | --- |
| 目录、详情、搜索 | 单部作品，第一册题图直链。按标题、作者、简介本地搜索，可叠加暂停更新筛选。第二页结束。 |
| 章节 | `get_chapters` 取归档中的编号章和第二部 Prologue。章位遵循作者顺序，设置 `chapterOrder_bs` 可反转展示。 |
| 页表 | `get_pages` 按相邻章界切分官网跳页菜单，一次得到该章的页定位。收录书首及正篇编号图页。 |
| 取图 | `get_image_request` 按需访问一页，用 `#cc-comicbody img#cc-comic` 解析实际第一方正文。 |

可搜 Kadi Fedoruk 或 Tamaura。检查 Chapter 5 的末页、Prologue 的起止及 Chapter 6 的首图，以及 Chapter 8 的编号 402 终点。注解、节庆番外、绘图客稿和复更公告不属于编号正篇。
