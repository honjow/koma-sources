# Wondermark

从十九世纪旧书刊与老报纸里剪出古典木刻与铜版画，让一身严谨打扮的维多利亚时代人物一本正经地聊起现代人的荒诞烦恼与社会调侃。David Malki 自 2003 年创作至今的拼贴讽刺条漫，按年归档二十余年共 1,600 余篇本篇及补刊。 [作品资料](https://wondermark.com/about/)

`com.wondermark.en` · 英语 · 0.1.0 · Koma 1.5.5+

## 归档与正文

[官方归档](https://wondermark.com/archive/)用单独一张 `table.comicarchive-table` 表示每个年份。网站按年份及年内条目倒排，代码反转两个层级得到最旧优先序列，再按 permalink 去重。验收快照包含 23 年、1,629 个唯一条目，原站缺少 2022 年分组。非数字 slug、补刊和重刊沿用官网 permalink。

年份即章节标识。请求正文时读取 `.webcomic-media img.attachment-full` 的完整 `src`。详情封面使用首篇的 `og:image`，保留正文与预览的原图区别。

## 移植前的源码对照

在 Kotatsu 与 Keiyoushi 的固定提交树中核对作品名、目录名和域名，未发现这个官网的独立实现。以下参考用于核对目录与阅读入口，实际选择器取自官网。

固定版本的 [SandraAndWoo] 用单作品入口及 `#column a` 归档。[Hiveworks] 同时有聚合站目录、状态筛选、本地关键词查询与 ComicControl 目录。`WebtoonsParser` 将搜索／栏目与正文解析分开。[WebtoonsParser]

| 行为 | Koma 调用 | 本源实现 |
| --- | --- | --- |
| 浏览与搜索 | [BrowseViewModel] 的栏目和关键词入口 | 作品栏目固定一项。空查询返回该作品，非空按标题匹配，匹配使用 Unicode 小写，直接结束分页。站点标签和聚合站分类不投射到书源筛选。 |
| 详情 | `get_manga` 按 `args.mangaId` 请求 | 固定作品 ID。详情封面读取官网首篇的分享图，简介由官网作品资料编写，经五语目录返回。 |
| 章表分页 | [SourceChapterListResolver] 从 `args.page.cursor = null`、`limit = 100` 开始，读 `data.page.nextCursor` | 按经核对的官方分组发一批，阅读顺序为旧到新，响应 `hasMore: false` 与 `nextCursor: null`。后续游标请求返回空批，不重复目录。 |
| 页表与正文 | [SourceChapterPageHydrator] 传入 `chapterId`，[ReaderPageSourceAdapter] 传入单页 `args.url` | 页表只读取一份归档。图片解析只请求输入的该页 HTML，取其正文原图 URL。直接封面可透传。 |
| 登录、设置与失败 | 普通章节及图片调用 | 走匿名 HTTPS。无登录、设置或额外请求头。HTTP 或结构错误通过错误信封返回。 |

通用调用分派见 [单作品归档运行时](../single_work_archive_runtime.rs)，源站选择器见 [provider.rs](src/provider.rs)，原图来源见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

[SandraAndWoo]: https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/all/sandraandwoo/src/eu/kanade/tachiyomi/extension/all/sandraandwoo/SandraAndWoo.kt
[Hiveworks]: https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt
[WebtoonsParser]: https://github.com/KotatsuApp/kotatsu-parsers/blob/4d1e521aef7e4d9f41c65adda5e274509e93807c/src/main/kotlin/org/koitharu/kotatsu/parsers/site/all/WebtoonsParser.kt
[BrowseViewModel]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/viewmodel/BrowseViewModel.ets
[SourceChapterListResolver]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterListResolver.ets
[SourceChapterPageHydrator]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterPageHydrator.ets
[ReaderPageSourceAdapter]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/ReaderPageSourceAdapter.ets
