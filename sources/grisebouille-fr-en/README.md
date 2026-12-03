# Grise Bouille

[作者官网](https://grisebouille.net/)

## 书源简介

- **zh-Hans**　法国创作者 Gee（Simon Giraudot）自 2015 年起更新的双语条漫站，包含法语与英语系列（如《Tu sais quoi ?》《Cases noisette》《Frying Panels》等），内容多涉及数学科普、逻辑趣题、希腊神话和时政随想，共 440 余篇 CC BY-SA 作品。
- **zh-Hant**　法國創作者 Gee（Simon Giraudot）自 2015 年起更新的雙語條漫站，包含法語與英語系列（如《Tu sais quoi ?》《Cases noisette》《Frying Panels》等），內容涵蓋數學科普、邏輯趣題、希臘神話與時政隨想，共 440 餘篇 CC BY-SA 作品。
- **en**　French-English webcomic blog updated by Simon "Gee" Giraudot since 2015, collecting over 440 CC BY-SA strips across French series and English editions (such as Tu sais quoi ?, Cases noisette, and Frying Panels) on math puzzles, science, Greek myths, and politics.
- **ja**　フランスの作者 Gee（Simon Giraudot）が2015年から更新している仏英バイリンガルのウェブコミック。数学や科学の小ネタ、論理パズル、ギリシャ神話、時事風刺など、CC BY-SA で公開された440本以上の作品（『Tu sais quoi ?』『Cases noisette』『Frying Panels』など）を収録。
- **ko**　프랑스 작가 Gee(Simon Giraudot)가 2015년부터 연재하는 프랑스어·영어 웹코믹 블로그. 수학·과학 상식, 논리 퍼즐, 그리스 신화, 시사 풍자를 다룬 《Tu sais quoi ?》《Cases noisette》《Frying Panels》 등 CC BY-SA 공개작 440여 편이 수록되어 있다.

## 移植前的源码对照

参考 2026-12-03 抓取的作者官网法英 HTML。公开的 [Framagit 内容仓库](https://framagit.org/Gee/GriseBouille/-/tree/8b436b8364a3c41af3b14d22bad09e7d6fc43154) 固定在 `8b436b8364a3c41af3b14d22bad09e7d6fc43154`。仓内用 Pepper&Carrot 的 `all` 多语代码和 Citytoon 的独立单话与合集入口作参考。

| 原站行为 | Koma 调用与源内实现 |
| --- | --- |
| 法英各有系列目录，漫画组与小说、公告、访谈并列 | `BrowseViewModel.ets` 调用 `get_listings`、`get_filters`、`get_manga_list`。系列目录读官方图标上的标题，按官网系列永久标识挑出漫画。默认同时展示法英，可按语言筛选。 [法文系列](https://grisebouille.net/series/) · [英文系列](https://grisebouille.net/en/series/) |
| 完整档案列出文章标题、日期和系列，首页的 `?s=` 不执行搜索 | `BrowseViewModel.ets` 通过 `get_manga_list` 或 `search` 传入 `args.page.cursor` 与语言筛选。`collect_archive` 每种所选语言只读取一次总索引，按日期合并，标题检索折叠重音和大小写。按 `episode-<code>` 选用所属语言的官方系列标志，静态排除已核实的非漫画条目，再按结果偏移分页。正文请求留在打开单篇详情、章节和阅读时。 [法文档案](https://grisebouille.net/tout/) · [英文档案](https://grisebouille.net/en/tout/) |
| 官方系列页按时间倒序列出分话，法英采用不同路径 | `get_manga` 读取系列说明，`SourceChapterListResolver.ets` 调用 `get_chapters`。系列保留原站分话次序，搜索结果作为可直接打开的单篇。作品和章节使用原站路径以区分两个语言版本。 [系列样本](https://grisebouille.net/serie/cases-noisette/) |
| 正文漫画使用 `.BD` 或 `.lcm-image`，早期单图漫画采用独立正文图 | `SourceChapterPageHydrator.ets` 调用 `get_pages`，按 DOM 顺序取同篇路径下的漫画图。保留旧版 Superflu 单图，另支持直接嵌在正文里的《When it’s ready》及公共路径下《Anti-AdBlock》的指定漫画图。图片请求由 `get_image_request` 显式返回桌面 UA、图片 Accept 和本站 Referer，HTML 使用相同 UA 与 Referer。 [法语样本](https://grisebouille.net/lenigme-de-la-porte/) · [英语样本](https://grisebouille.net/en/the-door-puzzle/) |

2026-12-03 核查了两个档案中属于漫画系列的 472 篇文章。排除 30 篇预告、制作札记和独立插画等非漫画文章后，档案保留 442 篇漫画，其中法语 328 篇、英语 114 篇。15 个系列的官网标志统一使用 `/content/img/logo-<系列 slug>.png`，法语 9 张、英语 6 张均已实际下载和解码。如果原站把新的非漫画文章归入漫画组，先核实正文，再更新静态表。

漫画阅读使用匿名请求。系列详情与页表实现在 [runtime.rs](src/runtime.rs)，系列标识、语言和搜索折叠在 [provider.rs](src/provider.rs)。
