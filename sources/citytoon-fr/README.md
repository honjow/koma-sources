# Citytoon

[官方站点](https://citytoon.org/)

## 书源简介

法国地方文化项目 Citytoon 刊载的法语纪实条漫库，以纵向滚动形式讲述新阿基坦大区的历史遗址故事（如沙鲁修道院、拉罗谢尔围城）及当地运动员与体育赛事报道。
- **zh-Hant**　從沙魯修道院到拉羅謝爾圍城，新亞奎丹的地方故事化成一篇篇直式漫畫，也記錄運動員與賽事的真實故事。
- **en**　French documentary webtoons tell the stories of Charroux Abbey, the siege of La Rochelle and other places in Nouvelle-Aquitaine. The collection also follows real athletes and sporting events.
- **ja**　シャルー修道院やラ・ロシェル包囲戦など、フランスのヌーヴェル＝アキテーヌ地方の史実を縦読み漫画で描く。実在のアスリートや競技を題材にした作品もある。
- **ko**　샤루 수도원과 라로셸 포위전 등 프랑스 누벨아키텐의 실제 이야기를 세로형 웹툰에 담았다. 실존 선수와 스포츠 경기를 다룬 작품도 있다.

## 移植前的源码对照

参考上游为 Stage A 核对的 Citytoon 官方页面，使用 2026-12-03 的原站 HTML。仓库参照固定在 `f10ab96dce2d77ad2c2359536a62dc69f55e7a4e`，以 `mamekichimameko-ja` 的单篇漫画映射、实图封面与真实目录游标为基准。多话作品继续使用 SDK 的有序章节接口。

| 原站行为 | Koma 调用与源内处理 |
| --- | --- |
| 「Les webtoons」随机选稿，正式档案按稳定次序翻页 | `BrowseViewModel.ets` 调用 `get_listings` 与 `get_manga_list`。「条漫选集」读取原站选稿页。「条漫目录」默认读取站点的漫画档案，按原站下一页接续 `args.page.cursor`，到无下一页链接停止。原档案的缩略图网格遗漏 `Webtoon BtoB`，在最后一页以公开地图和读页共同确认后补入。 [选集](https://citytoon.org/les-webtoons/) · [正式档案](https://citytoon.org/?post_type=comic) |
| 遗产、体育有不同的原站档案。查鲁、Sanxay、Argenteuil 有专门合集页 | `get_filters` 提供相应筛选。遗产遵循常规档案分页，体育遵循自身的 `comics_paged`，合集选项逐一核对原站章节入口。 [遗产](https://citytoon.org/collection/patrimoine/?post_type=comic) · [体育](https://citytoon.org/series/sport/) |
| WordPress 搜索混合单话、合集和无关页面 | `search` 调用 `/?s=` 和其后续页。单话经漫画站点地图核实。合集需具备明确的正文内分话链接及公开章节。 [搜索示例](https://citytoon.org/?s=Charroux) |
| 保护作品可能返回 HTTP 200，社交分享标题也可能没有密码提示前缀 | 列表与合集过滤保护标题、密码标记和公开地图未列出的条目。当前 89 个漫画永久链接中，85 个在匿名 GET 中有正文分段。四个没有分段的条目排除。新增永久链接在列出前实开确认。详情及页表始终再次检查原帖口令表单。 [公开地图](https://citytoon.org/comic-sitemap.xml) · [受保护样本](https://citytoon.org/comic/btp-en-webtoon/) |
| 官方合集用图文卡片链接各话。阅读页另含推荐缩略图 | `SourceChapterListResolver.ets` 调用 `get_chapters`。单话返回一个章节，合集保留原站分话排列。 `SourceChapterPageHydrator.ets` 调用 `get_pages`，从 `#spliced-comic` 按原顺序读取正文图并将 UTF-8 路径编码。 [多话样本](https://citytoon.org/labbaye-de-charroux-86-en-webtoon/) · [单话样本](https://citytoon.org/comic/histoire-du-cognac/) |

实现见 [runtime.rs](src/runtime.rs) 和 [provider.rs](src/provider.rs)。所有站点请求显式传桌面 UA、Accept 及原站 Referer。旧宿主按原 ABI 调用零参 `source_info`，展示文案由包内 `presentation.texts` 提供。带语言参数的调用可使用 `koma_source_info_localized`。源使用匿名请求。
