# Lackadaisy

Tracy J. Butler 的禁酒令时期犯罪喜剧。作者将原作描述为约 PG-13，包含酒精、枪战及轻度语言，说明没有性内容。此处收录官网 Archive 的三卷公开正篇。 [原站分级](https://lackadaisy.com/faq.php) [原站归档](https://lackadaisy.com/archive.php)

## 移植前的源码对照

对照 Keiyoushi 固定树 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，未见 Lackadaisy 的独立扩展。上游以作者的 PHP 归档与阅读器为准。

| 操作 | 原站与 Koma 映射 |
| --- | --- |
| 目录、详情与搜索 | 单部作品。列表与详情直接提供官网第一幅图。标题、作者、简介参与搜索，状态可交集，第二页结束。 |
| 章节 | `get_chapters` 读取 `#archive-list .group` 中的 Volume，按官网卷序建立读序。设置 `chapterOrder_ld` 可反转展示顺序。 |
| 页表 | `get_pages` 只请求归档，保留每卷实际 `comicid` 链接，顺序由原著归档决定。 |
| 取图 | `get_image_request` 访问指定的 `comic.php?comicid=`，从 #exhibit 的正片图片读取同站 www 媒体直链。 |

可搜 Tracy J. Butler 或 Prohibition，检查暂停更新筛选。第一卷跨过原站缺失的 comicid=32 时应连续阅读，卷一末 62、卷二首 63 与卷三末 175 为真机检查点。动画、画廊和站外内容未收录。
