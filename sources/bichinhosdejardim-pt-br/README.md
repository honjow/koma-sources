# Bichinhos de Jardim

《Bichinhos de Jardim》是巴西漫画家 Clara Gomes 创作的葡萄牙语条漫，以花园里的小动物为主要角色。该作曾在《Tribuna de Petrópolis》和《Diário do Vale》刊载，自 2010 年起在《O Globo》发表。

## 移植前的源码对照

固定的 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 和 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c` 均无本源。对照 Keiyoushi SandraAndWoo 的单作品与原站正文定位，以及本仓 Sarah Burrini 的上游页号和页内偏移游标。实际边界由作者站公开的 WordPress 分类、作者简介及正文确定。 [参考源码](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/all/sandraandwoo/src/eu/kanade/tachiyomi/extension/all/sandraandwoo/SandraAndWoo.kt) · [Sarah Burrini 对照](../sarahburrini-de/README.md) · [官方分类](https://bichinhosdejardim.com/category/uncategorized/)

| 行为 | 官网与 Koma 调用 | 本源实现 |
| --- | --- | --- |
| 浏览、搜索、详情 | `BrowseViewModel` 通过栏目或查询进入，详情传入 `args.mangaId`。 | 固定一部作品。标题和 Clara Gomes 可做 Unicode 大小写与重音归一搜索。详情从 `/about/` 提取作者介绍首段，封面为近期官方正文画稿。无筛选、独立首页、登录或设置。 |
| 章节 | `SourceChapterListResolver` 调用 `get_chapters`，传 `args.page.cursor`、`limit`，消费 SDK `nextCursor`。 | `work_category` 固定使用分类 1（Quadrinhos），官方链接仍为 `uncategorized`。`archive_page` 用日期升序读取，每页 100 条。游标记录站点当地时间冻结的上界、上游页码与页内偏移，短页结束，整页末尾允许通过 `rest_post_invalid_page_number` 确认终止。站务分类 Papo de Jardim 不进入目录。 |
| 阅读 | `SourceChapterPageHydrator` 传章 ID。WordPress `?p=<id>` 对应原文章。 | `run_get_pages` 确认文章身份及分类，仅取 `article .entry img[src]`，保留正文 DOM 原序。页脚 Instagram 和侧栏不会进入页表。章 ID 固定为 `chapter:bichinhos-de-jardim:<post-id>`。 |
| 网络与图片 | 作者站以通用脚本 UA 请求 HTML、REST 和同域图片时实测 HTTP 406。 | 所有同域内容使用同一普通 Chrome UA。兼容封面 `get_image_request` 与已协商的封面内嵌请求头。同域历史 HTTP 转 HTTPS，Flickr 两个历史域名保持独立直连。 |

[作者简介](https://bichinhosdejardim.com/about/) · [早期 Flickr 页](https://bichinhosdejardim.com/o-inicio/) · [15 图正文](https://bichinhosdejardim.com/maria-joana-planejadora-segundo-semestre/)
