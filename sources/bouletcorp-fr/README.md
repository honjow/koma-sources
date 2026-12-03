# Bouletcorp

Bouletcorp 是法国漫画家 Boulet 于 2004 年创办的法语漫画博客。站内收录图文漫画《Notes》和短篇条漫《Rogatons》。

## 移植前的源码对照

固定的 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 与 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c` 源码目录未收录该站。站方的法语档案与作者说明是目录和详情依据。 [官方档案](https://www.bouletcorp.com/archives) · [作者说明](https://www.bouletcorp.com/about)

| 行为 | 官网与 Koma 入口 | 本源实现 |
| --- | --- | --- |
| 浏览与搜索 | 档案分 Notes 和 Rogatons。Koma `BrowseViewModel` 传 `listingId`、`query` 和首屏游标。 | 两张作品卡采用对应栏目正文竖图。按栏目名或作者名本地匹配，首屏结束。 |
| 详情 | `/about` 区分两套作品，并含作者自述。Koma `SourceMangaDetailRequest` 传 `args.mangaId`。 | 选择对应的法语作品段落与作者说明。 |
| 章节 | `/archives` 的年、月 DOM 分组里混有正序和逆序。Koma `SourceChapterListResolver` 消费 `get_chapters`。 | 先从相应栏目的日期链接得到真实章身份，再按对应栏目内部 `YYYY/MM/DD` 排成新至旧。同日不同地址保留原站行序。SDK 按完整目录分配从旧至新的连续位置，每栏一次返回。 |
| 阅读 | 各章 `.img-container img[src]` 按图幅出现顺序排列。Koma `SourceChapterPageHydrator` 传 `args.chapterId`。 | 对主画幅按 URL 去重，保持首次出现的位置。封面和正文明示移动 UA、Accept 和 Bouletcorp Referer。 |
| 其他能力 | 官网档案和正文章节公开。 | 无筛选、登录、设置与独立首页。 |

Notes 封面取《Baby Blues》首图，765×1110。Rogatons 封面取 2024-11-01 章首图，765×1154。 [Notes 封面原章](https://www.bouletcorp.com/notes/2026/01/05) · [Rogatons 封面原章](https://www.bouletcorp.com/rogatons/2024/11/01)
