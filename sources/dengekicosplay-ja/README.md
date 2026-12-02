# 電撃ホビーウェブ コスプレ

电击的编辑镜头按展会场次记录日本角色扮演现场，从夏冬漫展的人群到模型展上的角色造型，能看到服装和武器道具。 [原站资料](https://hobby.dengeki.com/cosplay/)

分级为 `suggestive`。

## 移植前的源码对照

排查基线 `82dc04d4b2f2683de45a2792ea8b07954fd27db0`。以 [官网摄影专题](https://hobby.dengeki.com/cosplay/) 和 [公开图集报道](https://hobby.dengeki.com/event/3118584/) 对照。

| 操作 | 原站实现和 Koma 映射 |
| --- | --- |
| `get_home` | 按官网的编辑摄影索引和近期摄影报道组织两个独立分区。 |
| `get_listings` / `get_manga_list` | 近期报道沿原站分页，编辑摄影索引按其原顺序以 12 条一页展示。排除仅商品、资讯等非摄影卡。 |
| `search` / `get_filters` | 官网全文搜索混入商品内容，适配器在专题索引和前三页照片报道内查找标题。无普通浏览筛选。 |
| `get_manga` / `get_chapters` | 站内 event 报道使用固定路径，一条报道作为一个章节。 |
| `get_pages` / `get_image_request` | 只读取正文摄影灯箱原图链接。无缩略图的索引卡通过无 headers 的逻辑封面解析详情，保留近况卡实际缩略图。 |

不采集商品广告图或正文之外的相册。
