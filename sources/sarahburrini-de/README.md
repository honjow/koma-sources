# Sarah Burrini

这是德国漫画家 Sarah Burrini 发表网络漫画的个人网站。作品包括半自传条漫《Das Leben ist kein Ponyhof》及超级英雄漫画《Die nebenberuflichen Abenteuer von Nerd Girl》。

## 移植前的源码对照

固定上游 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 和 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c` 未收录该站。作品身份和刊载顺序以作者官网的三个 WordPress 分类为依据。

| 行为 | 官网与 Koma 调用 | 本源实现 |
| --- | --- | --- |
| 浏览、搜索和详情 | 官方 Webcomics 栏目列出三个德语作品。Koma `BrowseViewModel` 传栏目及查询，详情传作品 ID。 | 三张作品卡，按标题、作者或已知关键词本地匹配。Ponyhof、Nerd Girl 使用官方合集封面，Mini-Ponyhof 使用官网首条在分类中展示的特色图原件。 |
| 章节 | 分类页按旧至新排列 Elementor 文章，并通过 Next 链翻页。宿主 `SourceChapterListResolver` 消费 `args.page.cursor` 和 `limit`。 | `archive_page` 提取标题、原编码地址、`post-N` 与德语发布日期，核对 Next 是否指向同分类的下一页。游标包含作品、页码、页内位置和全局顺序，只会重读上一批停在中间的分类页。宿主默认 100 条。 |
| 阅读 | `SourceChapterPageHydrator` 传 `chapterId`。WordPress `?p=N` 跳转到文章原始地址。 | 章 ID 为 `chapter:<work>:<post-N 的数字>`。核对正文的 WordPress 分类标记与 shortlink，兼容省略分类目录的正式永久链接，按 DOM 顺序返回特色图片原件。已见 Mini 最后一条正文内的缩略图是同一张画稿，中段 Ponyhof 博文附图属于播客配图。 |
| 其他能力 | 三个分类和正文均公开。 | 无筛选、独立首页、登录与设置。归档和正文使用浏览器 UA。作品封面与正文图沿同一 UA 合同，部分上传文件以通用 UA 请求会返回 403。 |

[Ponyhof](https://sarahburrini.com/category/comic/das-leben-ist-kein-ponyhof/) · [Mini-Ponyhof](https://sarahburrini.com/category/comic/mini-ponyhof/) · [Nerd Girl](https://sarahburrini.com/category/comic/die-nebenberuflichen-abenteuer-von-nerd-girl/)
