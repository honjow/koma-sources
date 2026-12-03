# Dinosaur Comics

《Dinosaur Comics》是加拿大漫画家 Ryan North 自 2003 年起发表的英语条漫，反复使用同一组恐龙分镜，通过改变对白讨论语言、流行文化及其他话题。

## 移植前的源码对照

固定的 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 与 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c` 源码目录未收录该站。以作者站的公开档案、作品说明和阅读页确定目录。 [归档](https://www.qwantz.com/archive.php) · [作者说明](https://www.qwantz.com/about.php)

| 行为 | 官网与 Koma 入口 | 本源实现 |
| --- | --- | --- |
| 浏览、搜索与详情 | Koma `BrowseViewModel` 传 `listingId` 或 `query`，详情由 `SourceMangaDetailRequest` 传作品 ID。官网全文搜索按条漫索引检索。 | 首屏提供一张作品卡，标题和 Qwantz 别名本地匹配。详情引用作者说明。封面采用第 1 条原图。 |
| 章节 | `/archive.php` 在月档案的 `ul.archive` 中按日期从新至旧列出条目，真实编号可能断开或局部逆序。Koma `SourceChapterListResolver` 发 `args.page.cursor`、`args.page.limit` 并消费 `nextCursor`。 | 首次解析档案后，按原站顺序分批输出。ID 为 `chapter:qwantz:NNNN`，使用原条目的数字编号。已消费行从游标中移除，以剩余条目到档案尾部的距离计算稳定阅读位置。 |
| 阅读 | 官网移动版把原图显示为分格背景，整图版用 `img.comic[src]`。Koma `SourceChapterPageHydrator` 传 `chapterId`。 | 正常请求整图版 HTML，从正文 image 元素取源图。按章号请求 HTML，不从编号推算图片文件名。封面与正文取图沿移动 UA、Accept 和官网 Referer。 |
| 其他能力 | 档案与条漫匿名可读。 | 无筛选、登录、设置与独立首页。 |

宿主每批重新创建 WASM 实例。游标以 URL-safe Base64 携带解析后的目录后缀，单条缓存占四字节，包含条目编号与日期。每批最多 100 条，完成时 SDK 关闭分页。游标可以跨实例恢复，同一轮目录只需要一次档案 HTTP GET，刷新会重新取档案。目录标题显示原编号和发布日期。 [首条原图](https://www.qwantz.com/index.php?comic=1)
