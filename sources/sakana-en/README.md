# Sakana

东京筑地鱼市的兄弟俩白天忙着卖鱼，下班又被同事和朋友卷进恋爱难题。几格一回的连载越读越有人情味。 [原站资料](https://www.sakana-comic.com/about)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

Mad Rupert 的鱼市职场爱情喜剧。作者说明适合青少年及以上，有粗话、含蓄性暗示和鱼内脏。此处收录原站的编号主线、卷首和章首。 [作者介绍与分级](https://www.sakana-comic.com/about) [原站归档](https://www.sakana-comic.com/comic/archive)

## 移植前的源码对照

Keiyoushi 固定树 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无本作独立扩展。参考同一 ComicControl 阅读协议的 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)，再以作者官方归档核实选项和导航。

| 操作 | 原站与 Koma 映射 |
| --- | --- |
| 目录、详情、搜索 | 单部作品，官网第一卷标题页直链。标题、作者、简介本地搜索。第二页终止。 |
| 章节 | `get_chapters` 从 `.cc-storyline-header` 取数字卷首和章首，按官网顺序组成连续目录，设置 `chapterOrder_sak` 可倒序显示。 |
| 页表 | `get_pages` 以选项中的相邻正文章界切分。保留数字条目、合页与源站为实际正文保留的临时后缀。 |
| 取图 | `get_image_request` 在所选文档取 `#cc-comicbody img#cc-comic`，保留第一方原图。 |

可搜 Mad Rupert 或 Tsukiji。检查 463 的临时后缀路径、Chapter 25 中 627 至 628 的连续性，以及 Chapter 26 的 647–648 合页。SUPER JOG、客作、推广与休刊附图分别属于官网插载内容，保持在主线之外。
