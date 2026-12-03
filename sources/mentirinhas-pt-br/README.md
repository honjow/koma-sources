# Mentirinhas

[作者官网](https://mentirinhas.com.br/)

## 书源简介

- **zh-Hans**　《Mentirinhas》汇集巴西漫画家 Fábio Coala 的日常动物四格短漫（已编号逾 2360 期），并有《IO》《O Monstro》等剧情向系列，均为巴西葡萄牙语原版。
- **zh-Hant**　《Mentirinhas》收錄巴西漫畫家 Fábio Coala 的日常動物四格短漫（已編號逾 2360 期），並有《IO》《O Monstro》等劇情向系列，均為巴西葡萄牙語原版。
- **en**　Brazilian comic site by Fábio Coala, featuring over 2,360 numbered everyday animal gag strips alongside ongoing story serials like IO and O Monstro in Brazilian Portuguese.
- **ja**　ブラジルの漫画家ファビオ・コアラによるサイト。2,360回を超える日常の動物4コマに加え、『IO』『O Monstro』などのストーリー連載をブラジル・ポルトガル語で公開。
- **ko**　브라질 만화가 파비우 코알라의 개인 사이트. 2,360편이 넘는 일상 동물 네 컷 만화와 《IO》《O Monstro》 같은 장편 시리즈를 브라질 포르투갈어로 볼 수 있다.

## 移植前的源码对照

上游为 2026-12-03 的作者官网 WordPress 分类、搜索和正文 HTML，以及公开的文章索引。仓内参照 WillTirando 的 `pt-BR` 和 islieb 的 WordPress 分类分页与正文定位。

| 原站行为 | Koma 调用与源内实现 |
| --- | --- |
| 分类页每页 6 张文章卡片，含短漫、连载及出版宣传 | `BrowseViewModel.ets` 调用 `get_listings`、`get_filters` 与 `get_manga_list`。默认进入短漫分类，筛选可进 HQ 或 IO。保留 WordPress 下一页游标，正文确认失败的推广卡片不计入结果。 [短漫分类](https://mentirinhas.com.br/c/mentirinhas/) · [HQ 分类](https://mentirinhas.com.br/c/hq/) |
| 站内搜索使用 `?s=`，结果与分类共用卡片和分页组件 | `search` 使用相同卡片验读。空白查询返回空。纯印刷与筹款帖的标题、正文和促销图均参与判断。 [IO-01 搜索](https://mentirinhas.com.br/?s=IO-01) · [混排搜索](https://mentirinhas.com.br/?s=O+Monstro) |
| `io` 标签遗漏部分编号文章，公开文章索引包含完整编号连载 | `get_manga` 和 `SourceChapterListResolver.ets` 调用的 `get_chapters` 按永久链接区分单话与 IO 合集。完整 IO 取自公开文章搜索，按原站发布时间保留阅读顺序。 [标签页](https://mentirinhas.com.br/tag/io/) · [文章索引](https://mentirinhas.com.br/wp-json/wp/v2/posts?search=IO-&per_page=100&_fields=link,title,date_gmt) |
| 部分文章正文用 WordPress `srcset`，首图和社交图可能是裁切预告 | `SourceChapterPageHydrator.ets` 调用 `get_pages`。提取正文图，选择可信站点图片的最大宽度，排除同帖预告图、站点分享图和促销图。 `get_image_request` 返回桌面 UA、图片 Accept 和本站 Referer。归档、搜索、详情和索引显式发送 UA、Accept 和 Referer。 [IO-01 原帖](https://mentirinhas.com.br/io-01/) |

漫画阅读使用匿名请求。目录和阅读入口见 [runtime.rs](src/runtime.rs)，原图选择和宣传识别见 [provider.rs](src/provider.rs)。
