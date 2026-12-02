# 4Gamers Cosplay

從 WirForce Cosplay 大賽的決賽走秀到 Coser 見面會，跟著台灣 4Gamers 的現場照片，看選手怎麼用盔甲、道具和動作還原角色。部分報導限成人閱讀。

## 移植前的源码对照

[Keiyoushi 固定版本](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 未发现此站。对照官网标签页、搜索客户端和 [NewsService 模块](https://puku-dist.4gamers.com.tw/site/bundle/NewsService-ChVO2Act.js)。

| 原站行为 | Koma 适配 |
| --- | --- |
| [Cosplay 标签](https://www.4gamers.com.tw/news/tag/Cosplay) 调用 `GET /site/api/news/by-tag` | `browse` 传 `tag`、`nextStart`、`pageSize`，按响应 pager 推进 |
| 可从 [比赛标签](https://www.4gamers.com.tw/news/tag/Cosplay%E5%A4%A7%E8%B3%BD) 限定结果，关键词接口为 `POST /site/api/news/search` | 空词走标签目录，有词沿官网请求 `term` 及 20 条上限，对结果做标签交集，无虚构搜索游标 |
| `find-section?sub=<id>` 返回已发布文章、作者、摘要与官方按序内容段 | `details` 保留作者、标签和简介。`chapters` 以每篇报道为一章 |
| 图组与 HTML 段落按站方顺序提供原始 JPEG 版链接 | `reader` 按内容段取图，排除广告和视频，保留官网水印。对无图报道返回不可读状态 |

目录保留官网公开的成人标签文章，整包标为 `explicit` 且 `nsfw=true`。作品项沿原站 `adultContent` 或 18 禁标签分级。阅读实现只访问正常网站 API，不发出登录、成人偏好写入或付费请求。

## v0.1.2 站点依据与浏览入口

[Cosplay 專題](https://www.4gamers.com.tw/news/tag/Cosplay) 可核對見面會與 [WirForce 決賽走秀照片](https://www.4gamers.com.tw/news/detail/82289/wirforce2026-cosplay-results)。最新與大賽欄目直接瀏覽，原搜尋介面的大賽單選已由大賽欄目承接，來源回傳空篩選。
