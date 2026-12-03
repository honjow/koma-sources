# Amphibian.com

[作者官网](https://amphibian.com/)

## 书源简介

漫画家 Casey Leonard 自 2014 年起连载的英语短漫（逾 820 话），主角为经营科技创业公司的青蛙，围绕编程、服务器故障与职场会议展开；本源加载官方静态长图，网页版动态与交互内容须回原站查看。
- **zh-Hant**　2014 年開始的英語短漫（逾 820 話），作者為 Casey Leonard，主角是一群開科技公司的青蛙，內容圍繞寫程式、伺服器故障與職場會議展開。本源顯示官方匯出的完整靜態長圖，網頁版的動態與互動效果須回原站查看。
- **en**　English-language tech workplace comic started in 2014 by Casey Leonard, spanning over 820 strips about frogs running a software startup. This source loads official static strip exports; animations and interactive features remain web-only.
- **ja**　2014年から続くケイシー・レナードの英語ウェブコミック（820話以上）。IT企業を立ち上げたカエルたちが、コードやサーバー障害、会議に振り回される職場コメディ。本ソースでは公式書き出しの静止縦長画像を読み込み、Web版のアニメーションやインタラクティブ要素は公式サイト限定。
- **ko**　2014년부터 이어진 케이시 레너드의 영어 테크 코미디(820화 이상). 소프트웨어 스타트업을 세운 개구리들이 코딩, 서버 장애, 회사 회의와 씨름하는 이야기를 다룬다. 공식 정적 세로 이미지를 불러오며, 웹 원작의 애니메이션·인터랙션은 원사이트에서만 볼 수 있다.

## 移植前的源码对照

作者的服务端 [cwleonard/comic](https://github.com/cwleonard/comic/tree/9fb990a079e8ff8bcafd7d51fe909ef7ea231c71) 固定在 `9fb990a079e8ff8bcafd7d51fe909ef7ea231c71`。在线 HTML、跳转和图片格式采用 2026-12-03 的原站响应。仓内参照 El Sistema D13 的整部连载和 SDK 有序章节输出。

| 原站行为 | Koma 调用与源内实现 |
| --- | --- |
| `app.js` 的 `/archive` 排除未来漫画，`views/archive.jade` 按月输出日期、标题和链接 | `BrowseViewModel.ets` 调用 `get_listings`、`get_manga_list` 和 `get_filters`。连载入口提供一部完整作品，归档入口按真实年份筛选和分页，使用完整档案中的实际记录。 [原站归档](https://amphibian.com/archive) |
| 发给 `listComics` 的 `req.query.q` 用于搜索漫画内容 | `search` 依赖原站 `/archive?q=` 响应，搜索命中以单话入口打开，原站无匹配时返回空。 [原站搜索](https://amphibian.com/archive?q=drivers) |
| `/about` 介绍连载，归档明确标出先后与出版日期 | `get_manga` 读取介绍或对应章节元信息。 `SourceChapterListResolver.ets` 请求 `get_chapters` 时，连载返回完整归档，单话入口只返回命中章节。以裸域数字永久链接作为章节身份。 [官方介绍](https://amphibian.com/about) |
| `/pins/:n` 调用 `loadPinImage` 导出官方整篇，`/cell/:n` 对应另一种分享图 | `SourceChapterPageHydrator.ets` 调用 `get_pages`，核对分享链接里的 `media` 和当前话 ID，再使用同一 `/pins/` 路径。所有实际访问固定 `https://amphibian.com`，HTML 与 `get_image_request` 都带桌面 UA、Accept 和本站 Referer。 [首话](https://amphibian.com/23) · [整篇图](https://amphibian.com/pins/23) |

漫画阅读使用匿名请求。书源展示官方静态画格，原网页的动效及互动可从原站链接体验。实现见 [runtime.rs](src/runtime.rs) 和 [provider.rs](src/provider.rs)。
