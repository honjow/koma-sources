# 游民星空 Cosplay

游民星空公开的游戏与动漫 Cosplay 图集，包括角色扮演棚拍和漫展现场照片。原站的服装及写真呈现尺度不一，本源标记为 suggestive。

## 移植前的源码对照

Keiyoushi 固定提交 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 无该域名的 Kotlin 或 Gradle 实现。对照[原站 Cosplay 标签](https://www.gamersky.com/ent/73/)、[资讯搜索](https://so.gamersky.com/all/news?s=%E5%9B%BE%E5%9B%BE%E5%A6%88&type=hot&sort=des&post=0)及[代表图集](https://www.gamersky.com/news/202611/2250125.shtml)。

| 原站 | Koma 检查点 |
|---|---|
| 标签 cosplay 和 COS 对应 73 和 156 | get_listings 提供两栏。browse 读取各栏原生分页链接。空词筛选切换标签。 |
| 资讯搜索 | search_news 使用原站 all/news 的 s、type、sort、post、p 参数，保留标题或摘要提示 Cosplay 的结果。关键词筛选按结果文本匹配，资讯结果页未给缩略图。 |
| 文章原图 | photos 优先选取正文放大链接的原图，其次使用同链接内的图像。顺序按正文和各原站分页链接。 |
| 阅读 | 文章是一章，页 ID 由文章页号及该页内位置构成，保留站方发布顺序。 |
| 图像请求 | image_request 仅验证已知的原站 HTTPS CDN 和常见图像格式。无账号或付费回调。 |

真机核对可搜索「图图妈」，打开「演员张萌cos图图妈！紫发造型 经典表情神还原」，检查 6 张图的首末页与文章详情封面。
