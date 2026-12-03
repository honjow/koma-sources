# Sofia e Otto

`com.sofiaeotto.pt-br.koma` · `pt-BR` · 0.1.0 · Koma 1.5.5+

[系列介绍](https://www.sofiaeotto.com.br/sobre) · [官网漫画入口](https://www.sofiaeotto.com.br/quadrinhos) · [作者归档](https://sofiaeotto2.blogspot.com/)

## 移植前的源码对照

Stage A 在 Kotatsu 与 Keiyoushi 的固定提交树核对作品名、域名和目录名，未找到该官网的独立扩展。实现以官网链接的 Blogger 归档、公开 JSON feed 和文章正文为上游依据。

| 行为 | Koma 调用 | 源内实现 |
| --- | --- | --- |
| 浏览与详情 | [BrowseViewModel] 的栏目、搜索及详情 | 一个作品条目。空搜索返回作品，非空匹配作品名或 Banco de Tiras，不提供筛选。详情从第 1 则的 Blogger 正文取封面。 |
| 章节分页 | [SourceChapterListResolver] 从空游标开始并跟随下一游标 | `feed.rs` 读取 `alt=json&max-results=50&start-index=N`。以 Blogger Atom ID 的帖子部分为章节身份，保留站内 permalink 作为章网页链接，展示编号可以重号。以归档总数和当前偏移计算续读位置、下一游标与终止条件。上游按新到旧返回，阅读位置从最旧的零开始。 |
| 页表与图片 | [SourceChapterPageHydrator] 传入章节 ID，[ReaderPageSourceAdapter] 传入单页 URL | `runtime.rs` 用 Atom 帖子 ID 请求 `/feeds/posts/default/{id}?alt=json`，从 `entry.content.$t` 取得作者正文 HTML，避免移动模板缩图。按正文顺序逐张优先取 `a[href] > img` 的链接，缺可用大图时用 `img[src]`。#78、CCXP 2017 分别保留两张。图片解析直接返回图链。 |
| 登录与设置 | 标准匿名 HTTP 调用 | 无登录、筛选或专属设置。HTTP 失败沿 SDK 错误合同返回。 |

通用入口见 [single_work_source.rs](../single_work_source.rs)，站点解析见 [runtime.rs](src/runtime.rs)，图标原件见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

[BrowseViewModel]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/viewmodel/BrowseViewModel.ets
[SourceChapterListResolver]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterListResolver.ets
[SourceChapterPageHydrator]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterPageHydrator.ets
[ReaderPageSourceAdapter]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/ReaderPageSourceAdapter.ets

## 五语简介

### zh-Hans

超市广告能逗起一场家庭辩论，连家里的猫都有戏。Pedro Leite 从 2017 年 7 月起用姐弟 Sofia、Otto 一家的日常调侃消费、阅读与上网，部分条漫入选巴西南里奥格兰德州中小学教材，作者归档收录 250 篇条漫、插画和漫展记录。

### zh-Hant

一本書、一次斷網，或超市貨架上的廣告，都能讓姊姊 Sofia 和弟弟 Otto 在家裡聊上幾句，連家中的貓也有戲。Pedro Leite 自 2017 年 7 月起透過一家人的日常打趣消費、閱讀與網路生活，部分條漫入選巴西南里奧格蘭德州中小學教材，作者彙整了 250 篇條漫、插畫與漫展紀錄。

### en

A trip to the supermarket gives siblings Sofia and Otto plenty to say about what people buy, just as a book or a lost internet connection gives their family and cat room for another joke. Pedro Leite began the series in July 2017, and some strips made it into textbooks in Brazil’s Rio Grande do Sul, with 250 posts in the archive spanning strips, illustrations and convention notes.

### ja

読書の話もネットがつながらない日も、姉のソフィアと弟のオットー、家族と猫がそろえば、買い物や広告まで笑いの種になる。ペドロ・レイテが2017年7月に始めた連載は一部がブラジルのリオグランデ・ド・スル州の学校教科書に採用され、作者のアーカイブには短編漫画やイラスト、コミックイベントの記録が計250件並ぶ。

### ko

브라질 히우그란지두술주의 학교 교과서에도 실린 만화에는 누나 소피아와 동생 오토, 그리고 가족과 고양이가 등장해 장보기와 독서, 인터넷 생활을 가볍게 비튼다. 페드루 레이치가 2017년 7월부터 그려 왔으며, 연재 만화와 삽화, 만화 행사 기록을 합쳐 250편이 모여 있다.
