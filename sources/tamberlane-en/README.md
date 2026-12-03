# Tamberlane

动物小镇 Treehollow 对“人类”讳莫如深，善良又冒失的蝙蝠 Belfry 却在暴风雨夜收养了一名只会喊自己名字的人类幼童。随孩子渐渐长大，镇外禁忌“境外”与她的身世秘密也一点点浮现。由 Caytlin Vilbrandt 编绘、Ari Noble 共同编剧，自 2016 年连载至今，收录五章正篇与间页。 [作品资料](https://www.tamberlanecomic.com/about/)

`com.tamberlanecomic.en` · 英语 · 0.1.0 · Koma 1.5.5+

## 归档与正文

[官方归档](https://www.tamberlanecomic.com/archive/)由五个章节标题和相邻的 `.archive-grid` 组成，分组按官网从旧到新。验收快照各章有 43、58、82、147、169 页。499 个页锚对应 475 个 HTML，归档中所列封面、问答和间页保留原位置。

章节 ID 取 `.archive-section[id]`。页 ID 取 UTF-8 编码的相对路径与锚点，空格序列化为 `%20`。正文请求移除锚点后发起 GET，并以相同锚点选择 `img.comic-image[id]`。四图和五图合刊里的每个页锚各指向一张图，同一 HTML 中的图不会互相替换。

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
