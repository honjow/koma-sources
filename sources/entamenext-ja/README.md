# ENTAME next

德间书店的偶像媒体，从坂道系成员的写真访谈到漫展角色扮演，镜头也跟着艺人走出舞台，记录她们拍摄与创作时的另一面。 [原站资料](https://entamenext.com/) [原站资料1](https://prtimes.jp/main/html/rd/p/000000298.000016935.html)

站方包含泳装写真，分级为 `suggestive`。正文以报道图集为单位。

## 移植前的源码对照

固定查重基线 `d8e136126b969adff1b60b15ee48aced5ee9e3d0`。协议对照 [官网导航](https://entamenext.com/)、原站目录、报道和图片查看器。

| 操作 | 原站入口和消费位置 |
| --- | --- |
| `get_home` | `protocol.rs::home` 读取官网精选轮播、热门、新闻、专栏四块，由原站选题和排序决定。 |
| `get_listings` / `get_manga_list` | 最近更新、独立热门排行、专题采访、新闻、专栏、漫画。更新与排行是 10 篇的 offset，分类是 8 篇。原生下一页链接决定游标，保留各频道的真实顺序。 |
| `get_filters` / `search` | 原站搜索表单需要浏览器会话，本源仅在首页精选与最新前五个公开页内查找标题。空词回到新着，筛选漏斗关闭。 |
| `get_manga` / `get_chapters` | `/articles/detail/{id}` 提供正文标题和封面。每篇报道作为一个图集章节。 |
| `get_pages` / `get_image_request` | 已公布图库时沿同篇文章的 `/articles/gallery/{id}/1` 取得顺序列表和媒体 ID，以站方 `ORG` 对应文件为正文。单图报道保留该报道的真实主图。 |

刊物索引与人物名录属于资料导航。源的顶层栏目为正文卡片目录，不投放资料索引或订阅入口。
