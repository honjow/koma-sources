# Le blog de Laurel

Le blog de Laurel 是法国漫画家 Laurel 自 2003 年起撰写的个人博客。她的漫画《Comme convenu》描写一家电子游戏工作室的创办过程，《Californid》描写一个法国家庭在加利福尼亚州的生活。

## 移植前的源码对照

固定的 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 和 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c` 均无本源。Keiyoushi 的 SandraAndWoo 以固定作品和原站归档为入口。本站的权威章页顺序来自两部作品各自的 `openReader` 调用及相同的官方阅读器脚本。 [参考源码](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/all/sandraandwoo/src/eu/kanade/tachiyomi/extension/all/sandraandwoo/SandraAndWoo.kt) · [作者简介](https://bloglaurel.com/qui-suis-je) · [阅读器脚本](https://commeconvenu.com/theme/gallery.js)

| 行为 | 官网与 Koma 调用 | 本源实现 |
| --- | --- | --- |
| 浏览、搜索、详情 | `BrowseViewModel` 通过栏目或查询进入，详情传入 `args.mangaId`。 | 固定两部作品，按标题做 Unicode 大小写及重音归一化。封面为对应作品首卷的官网 `couverture.jpg`。作品集单页，无筛选、独立首页或设置。 |
| 章节 | 作品页 DOM 中的 `openReader(bookN)` 绑定对应对象。宿主 `SourceChapterListResolver` 读取 SDK 章表。 | `volumes` 只消费实际绑定的对象，以固定作品 slug 与对象 `title` 固定卷身份。每作单批输出，卷 1、卷 2 顺序依据网站按钮。 |
| 阅读 | `SourceChapterPageHydrator` 传入稳定的 `chapterId`。官网 `filepaths` 是阅读器页序。 | `run_get_pages` 一次返回当前卷的完整页表，为路径加上对应作品站点的 HTTPS 基址，沿用官网默认 `.jpg`。Comme convenu 两卷为 001–250、251–500，Californid 一卷为 001–124。 |
| 图片与会话 | 官网静态图片可匿名 GET，由 Cloudflare CDN 提供。 | 封面和正文统一使用已实测的普通浏览器 UA、图片 Accept 与本站 Referer。原站书签 Cookie 对匿名读取无影响。 |

首版统一使用标准 JPEG。官网 Retina 是同一页的 `srcset` 候选；后续若提供质量选项，必须保留页身份、原序及标准路径作为回退。 [Comme convenu](https://commeconvenu.com/comme-convenu) · [Californid](https://californid.com/)
