# Freefall

《Freefall》是 Mark Stanley 自 1998 年起发表的英语科幻条漫。作品描绘飞船船员的生活，主要角色包括狼工程师 Florence、外星人 Sam 和机器人 Helix。

## 移植前的源码对照

Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 与 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c` 没有收录该站。跨实例分页参考本地 [Dinosaur Comics](../dinosaurcomics-en/README.md) 的余量游标。归档与图片身份取自作者官网。

| 行为 | 官网与 Koma 调用 | 本源实现 |
| --- | --- | --- |
| 浏览、搜索与详情 | Koma `BrowseViewModel` 传栏目和文字查询，详情使用作品 ID。官网提供当前连载以及剧情索引。 | 一个作品，以本地标题匹配。封面使用第 1 条图片，详情附当前条和剧情索引入口。无筛选、独立首页、登录和设置。 |
| 章节 | `SourceChapterListResolver` 使用 `args.page.cursor` 与 `args.page.limit`，默认每批 100。 | 第一批读取彩色优先归档，按编号去除重复链接，并校验首页的标题和图片是否指向同一个未归档编号。SDK 游标编码快照上界与余下编号、目录和图版，单条 4 字节。续批可在新实例中完成。 |
| 阅读 | `SourceChapterPageHydrator` 传稳定章 ID。官方归档 #1–1252 采用 `fv`，#1253 起采用 `fc`，每一百条切换目录。 | 从 `chapter:freefall:NNNNN` 定位同编号正式页面，用实际章页 URL 解析相对图址。正式页面未就绪时，只有首页标题及图片双双匹配请求编号才使用首页。若首页推进，返回本条暂不可读的说明。 |
| 编码 | 归档、首页和早期正文声明 ISO-8859-1。 | 支持字节响应的宿主按原始 HTML 字节解析，容忍 UTF-8，ISO-8859-1 非 UTF-8 字节按原字符转换。Koma 1.5.5 提供文本响应，使用宿主已解码的内容。HTML 实体由 DOM 解析还原。 |

[彩色优先归档](https://freefall.purrsia.com/fcdex.htm) · [当前连载](https://freefall.purrsia.com/default.htm) · [剧情索引](https://freefall.purrsia.com/archives/newarc.htm) · [第一条正文](https://freefall.purrsia.com/ff100/fv00001.htm)
