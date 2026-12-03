# Gcomics

Gcomics 是阿根廷的西班牙语漫画网站，刊载拉美创作者的连载和独立作品，也收录《Little Nemo》等经典漫画的西班牙语版本。

## 移植前的源码对照

对照 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 的匿名入口。Koma 源实现位于 `src/runtime.rs`，去重音和路径识别位于 `src/catalogue.rs`。 [Gcomics.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/es/gcomics/src/eu/kanade/tachiyomi/extension/es/gcomics/Gcomics.kt) · [Filters.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/es/gcomics/src/eu/kanade/tachiyomi/extension/es/gcomics/Filters.kt)

| 行为 | 原实现和 Koma 入口 | 本源实现 |
| --- | --- | --- |
| 浏览 | Keiyoushi 热门合并首页 Webtoons 与 `/comics/`。Koma `BrowseViewModel` 传入 `args.listingId`、`args.page`。 | 按 Wave 87 的约定，热门和最近更新都展示两栏完整作品，先 Webtoons 后 Comics，沿各自官网顺序。首屏结束分页。 |
| 搜索与筛选 | `TypeFilter` 默认 Todo。Keiyoushi 本地做 Unicode NFD 去重音匹配。Koma `BrowseViewModel` 依据 `get_filters` 的 `useSearchForFilters` 允许空词筛选。 | `search` 按标题或路径派生标题匹配，用 `args.filters.section` 限栏目。区分同名的连载和单册。 |
| 详情 | Keiyoushi 连载从 `main h2`、作者链接和介绍取值。Koma 通过 `SourceMangaDetailRequest` 传作品 ID。 | 保留作品路径、作者、正文介绍和官网列表的竖版封面。单册也接收官网列出的一级路径。 |
| 章节 | Keiyoushi 保留 `main a.ep-container` 的顺序，独立漫画一册一章。Koma `SourceChapterListResolver` 消费 `get_chapters`。 | 保留连载的新至旧目录和第 0 条，写入协商后的连续阅读位置。归档单页读作一章。 |
| 阅读 | Keiyoushi 连载取 `main img.webtoon-item`，单册取 `main img`。Koma `SourceChapterPageHydrator` 传入 `args.chapterId`。 | 保留两类图片的 DOM 顺序，历史站内 URL 转 HTTPS，`get_image_request` 为封面与正文提供同一套移动 UA、Accept 和官网 Referer。 |
| 登录、设置 | 两栏是匿名公开入口。 | 无登录、设置与独立首页。 |

Keiyoushi 将作品 URL 保留为带末尾斜杠的站内路径。本源的 Mihon 工作路径由同一规则投影到 `manga:/…/`。来源编号由固定版本的 `Gcomics`、`es` 和 Mihon 默认 `versionId=1` 得出。 [扩展声明](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/es/gcomics/build.gradle.kts)
