# Skin Deep

依靠魔法伪装成普通人躲进现代都市，神话与民间传说里的生物如何在人前守住秘密而不露馅？以“万物往往并非表面那样”为起点，Kory Bing 自 2006 年底连载的都市奇幻长篇围绕这一群体展开多线叙事（2013 年 Stumptown 漫画奖最佳色彩与新人奖作品），收录《Orientations》《Obverse & Reverse》等 14 个篇章。 [作品资料](https://www.skindeepcomic.com/about/)

`com.skindeepcomic.en` · 英语 · 0.1.0 · Koma 1.5.5+

## 归档与正文

[官方章节表](https://www.skindeepcomic.com/chapters/)用 `.chapters__chapter[data-id]` 区分 14 个故事。分组和页沿用原站归档顺序，章节 ID 为 `data-id`，页 ID 为官方相对路径。

官网目前把 `obverse-reverse-ch3-page-11` 列在 Dogpatch 第 51 页之后。[第 10 页](https://www.skindeepcomic.com/archive/obverse-reverse-ch3-page-10/)的下一页和[第 12 页](https://www.skindeepcomic.com/archive/obverse-reverse-ch3-page-12/)的上一页都指向[第 11 页](https://www.skindeepcomic.com/archive/obverse-reverse-ch3-page-11/)。仅把这一项移回 Obverse & Reverse 的第 10、12 页之间。校正后 Dogpatch 51 页，Obverse & Reverse 197 页，总计 831 条。公告与间页按官网目录保留。

正文读取 `.webcomic-image img.attachment-full[data-src]`，缺值或数据占位符时读取 `noscript` 中图片的 `src`。图像格式由实际响应字节决定，原名为 `.jpg` 的资源可能返回 WebP。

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
