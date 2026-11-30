# Atomic Robo

Brian Clevinger 与 Scott Wegener 的科幻冒险漫画。官网免费正传按原站卷期阅读。IDW 版《The Temple of Od》和《The Spectre of Tomorrow》的设计方公开资料标为 Teen，包含科幻动作与战斗。 [作者官网](https://www.atomic-robo.com/about) [IDW 设计方分级](https://www.erictrautmann.us/comics-design-work/collected-editions/atomic-robo/)

## 移植前的源码对照

Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无 Atomic Robo 独立扩展。对照同提交 Hiveworks 扩展的站点发现入口，内容读取依据作者站真实 ComicControl HTML，宿主调用参考仓内 `harpygee-en` 的 `GroupedChapters` 与按需正文图片解析。

| 操作 | 原站与 Koma 映射 |
| --- | --- |
| 列表 | 官方 `/comic/archive` 下带编号的正传卷。最新卷与正传归档分别倒序和正序，每页 9 卷。直接返回站方卷期缩略图，无每卡 HTML 请求。 |
| 搜索与筛选 | 卷名、系列名、作者匹配，可叠加状态与新旧卷排序。最晚更新卷视为连载，其他已有后续卷为完结。空页结束游标。 |
| 详情 | 保持原站卷名、作者与原期阅读入口。缺失封面时保留作品条目。 |
| 章节 | 原站卷标题关联的同期及前传条目，保持作者顺序；独立 B-Sides、zine 与 LAST SENTINEL 不列入正传。 |
| 正文 | 以原站 chronological 漫画下拉表和期节分界拼出页表。宿主对每个 `#koma-page` 按需请求，从 `#cc-comicbody img#cc-comic` 取图。 |
| 设置 | 倒序只改变目录展示，保留 `readingOrder`。 |

可搜索 `The Temple of Od` 或 `Neo Genetic Evolution`。正传归档第二页、卷 10 前传、卷 14 目录标题链接和最新期是边界检查点。
