# islieb

[官方站点](https://islieb.de/)

## 书源简介

德国创作者 Eylou 绘制的德语简洁火柴人漫画博客《islieb》，以大头火柴人主角与常驻动物角色（羊驼、猫咪与饼干）讲述恋爱、社交与生活中的荒诞趣事。
- **zh-Hant**　Eylou 用代針筆畫出大頭火柴人，談戀愛、人際關係，還有日常生活裡那些有點荒唐的小事。羊駝、貓和餅乾也常來串場。
- **en**　Eylou draws big-headed stick figures in fineliner for short German comics about love and everyday absurdities. Alpacas, cats and cookies make regular appearances.
- **ja**　エイルーが細いペンで描く、大きな頭の棒人間たちのドイツ語短編。恋や日常の妙な出来事を描き、アルパカや猫、クッキーもたびたび登場する。
- **ko**　에일루가 가는 펜으로 그린 머리 큰 막대인간들이 사랑과 일상의 엉뚱한 순간을 이야기한다. 독일어 단편마다 알파카와 고양이, 쿠키가 종종 얼굴을 내민다.

## 移植前的源码对照

参考上游为 2026-12-03 核对的作者 WordPress 主页、栏目及单篇正文。仓库参照固定在 `f10ab96dce2d77ad2c2359536a62dc69f55e7a4e`，对照 `mamekichimameko-ja` 的原帖独立作品映射与 `beetlebum-de` 对漫画、活动及公告混排的筛选。`humorme-fr` 供对照正文图和有序章节边界。

| 原站行为 | Koma 调用与源内处理 |
| --- | --- |
| 首页与 Comics、Comics 2、Storys 均为站方栏目 | `BrowseViewModel.ets` 请求 `get_filters` 后把选择和 `args.page.cursor` 交给 `get_manga_list`。默认首页最新，下一页按原站导航与当前路径匹配。最后一页无后续游标。 [首页](https://islieb.de/) · [Storys](https://islieb.de/zeige/storys/) |
| 搜索走 WordPress `/?s=`，会混入非漫画页面 | `search` 只保留漫画正文内能找到画页的文章。分页沿同一个原站关键词。 [Kaffee](https://islieb.de/?s=Kaffee) · [Alpaka](https://islieb.de/?s=Alpaka) |
| 每个永久链接是一篇短漫，可有多张图 | `get_manga` 和 `get_chapters` 使用同一原帖及首张漫画图，保留单篇 ID。`SourceChapterListResolver.ets` 得到一个章节，`SourceChapterPageHydrator.ets` 通过 `get_pages` 得到该篇完整画页。 [Guten Morgen](https://islieb.de/guten-morgen-comics/) |
| 漫画用同域 `/comics/` 或 `/blog/wp-content/uploads/`，个别漫画图本身可链接商店 | 优先从正文内 `.comic-post` 取图，早期或 Storys 正文兼容无容器的结构。结合媒体路径、文件名、尺寸及推广链接排除商品、订阅与按钮图。保持真实画稿及 DOM 顺序。 [Kaffeekannencomic](https://islieb.de/kaffeekannencomic/) · [Mann vs Alpaka](https://islieb.de/mann-vs-alpaka/) |

实现在 [runtime.rs](src/runtime.rs) 和 [provider.rs](src/provider.rs)。所有站点请求显式传桌面 UA、Accept 及 islieb Referer。旧宿主继续调用零参 `source_info`，包内展示数据保留五语。带语言参数的调用可使用 `koma_source_info_localized`。源通过公开文章访问，漫画著作权及适用许可见作者说明。 [漫画规则](https://islieb.de/comic-regeln/)
