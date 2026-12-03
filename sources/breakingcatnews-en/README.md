# Breaking Cat News

`com.breakingcatnews.en.koma` · `en` · 0.1.0 · Koma 1.5.5+

[作者问答](https://www.breakingcatnews.com/about-breaking-cat-news-2/f-a-q/) · [Past Reports](https://www.breakingcatnews.com/past-reports/)

## 移植前的源码对照

Stage A 在 Kotatsu 与 Keiyoushi 的固定提交树核对作品名、域名和目录名，未找到该作者站的独立扩展。实现以作者站 ComicPress/Easel 的归档、主题容器、报告 permalink 和正文图元素为上游依据。

| 行为 | Koma 调用 | 源内实现 |
| --- | --- | --- |
| 浏览与详情 | [BrowseViewModel] 的栏目、搜索及详情 | 作品栏目固定一项，空搜索和标题或 Past Reports 的关键词返回作品。详情封面用首篇漫画图。 |
| 章表与顺序 | [SourceChapterListResolver] 从空游标请求 | `runtime.rs` 将原站十个新闻主题投影为十章，一批结束。主题章沿原站顺序显示，各主题为平行栏目，章际手动选择。归档之外的欢迎页不进入页表。 |
| 页表与单页 | [SourceChapterPageHydrator] 传入章节 ID，[ReaderPageSourceAdapter] 传入单页 URL | 每章从 `.comic-archive-title a` 取有序 permalink，以规范化路径去重，合计 249 条。阅读时只请求当前报告的 HTML，以 `#comic img[src]` 取原图，保留 PNG 长图与旧篇 JPEG。 |
| 登录与设置 | 标准匿名 HTTP 调用 | 无登录、筛选或专属设置。HTTP 失败沿 SDK 错误合同返回。 |

通用入口见 [single_work_source.rs](../single_work_source.rs)，站点解析见 [runtime.rs](src/runtime.rs)，图标原件见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

[BrowseViewModel]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/viewmodel/BrowseViewModel.ets
[SourceChapterListResolver]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterListResolver.ets
[SourceChapterPageHydrator]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterPageHydrator.ets
[ReaderPageSourceAdapter]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/ReaderPageSourceAdapter.ets

## 五语简介

### zh-Hans

猫把床头柜上的东西扫落，客厅电视台马上插播，食碗见底或虫子闯进屋也能上头条，由 Elvis、Puck 和 Lupin 三只真猫各自出镜报道。Georgia Dunn 用铅笔起稿、针管笔勾线、水彩上色，站内十个新闻栏目留有 2014 至 2017 年的 249 篇早期报道和特辑。

### zh-Hant

三位貓主播 Elvis、Puck 和 Lupin 都有真貓原型，餐碗見底、床頭櫃上的東西被掃落，或客廳裡冒出一隻蟲，都有牠們各自的現場連線。Georgia Dunn 以鉛筆打稿、針管筆描線，再用水彩上色，站內十個新聞節目收錄 2014 至 2017 年共 249 則早期報導與特輯。

### en

Live from the living room, three real cats named Elvis, Puck and Lupin give their own takes on an empty bowl, a bug in the house or everything getting swept off the nightstand. Georgia Dunn pencils, inks and watercolors the broadcasts, and the ten news desks in the site archive hold 249 early reports and specials from 2014 to 2017.

### ja

水彩のニュース画面で、実在の猫エルヴィス、パック、ルーピンが生中継するのは、空になったごはん皿や、居間に入った虫、ベッド脇の台から落とされた小物の一件だ。ジョージア・ダンが鉛筆で下描きし、ペンで線を引いて水彩で仕上げた2014年から2017年までの初期報道と特別編が、サイトの10番組に計249本残っている。

### ko

밥그릇이 비는 순간 속보가 뜨고, 거실에 벌레가 들어오거나 침대 옆 탁자에서 물건이 쓸려 내려가면 실존 고양이 엘비스, 퍽, 루핀이 저마다의 시선으로 생중계한다. 조지아 던이 연필로 밑그림을 그리고 펜으로 선을 따 수채로 채색한 2014~2017년 초기 보도와 특집 249편이 사이트의 뉴스 코너 10곳에 실려 있다.
