# 17173 Cosplay

17173 游戏资讯的公开 Cosplay 专栏，收录《原神》与《五等分的花嫁》等游戏和动漫的角色摄影。

## 移植前的源码对照

在固定 [Keiyoushi 上游](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的 Kotlin 和 Gradle 文件中未找到 `17173.com` 实现，直接对照官网浏览流程和搜索脚本。对象使用文章原生日期及数字路径，包里不声明 Mihon 映射。

| 官站行为 | Koma 调用与适配 |
| --- | --- |
| [COS 栏目](https://news.17173.com/list/cos/index.shtml) 的 `.tit` 和 `.pic` 直接给出作品及缩略图。第 2 页为 `index_1.shtml` | `get_listings` 只声明最新目录。`browse` 按 `args.page.cursor` 翻页，以 `li.next` 及非空结果判定继续。只收有实际封面且带 Cosplay 线索或摄影投稿标签的卡片 |
| 列表卡片有 `data-gamecodes` | `get_filters` 在宿主能力开启时提供空词检索，按栏目卡片的游戏关联字段筛选 |
| [官网搜索脚本](https://ue.17173cdn.com/a/search/index/2021/js/index.js?v1.2) 请求 `queryNews`，传 `keyword`、`pageNo`、`pageSize` | `search` 读取实际 JSON、去掉原站高亮标记，匹配字面关键词与 Cosplay 线索，按 `gameIds` 筛选。搜索 JSON 无图链接，进入详情后提取封面 |
| [文章](https://news.17173.com/content/06152026/101030040.shtml) 含标题、作者、导语和图像段落 | `details` 读取其公开字段，`chapters` 将站内的一篇图文展开为一章。使用图片段落实际计数 |
| 文章直接给出 `.article-content .p-image img`，可从图片 CDN 匿名下载 | `reader` 保持站内图片顺序并去重。`image_request` 接收该 CDN 的 HTTPS 图片地址，不读取广告和播放器 |

只访问这个栏目和搜索中明确的 Cosplay 图文。站点另有账号、视频和社区功能，本源无登录及付费操作。
