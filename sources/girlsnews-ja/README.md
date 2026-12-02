# GirlsNews

从秋叶原小剧场的偶像演出到声优写真拍摄，照片留住新团体初次登台的紧张，也让人看到唱跳之外的个人表达。 [原站资料](https://girlsnews.tv/unit/169172) [原站资料1](https://girlsnews.tv/voice/430033)

目录包含泳装写真，分级为 `suggestive`。

## 移植前的源码对照

固定查重基线 `d8e136126b969adff1b60b15ee48aced5ee9e3d0`。协议按 [官网首页](https://www.girlsnews.tv/) 的导航、分类归档、搜索表单与报道图库实测。没有沿用第三方浏览模板。

| 操作 | 原站入口和消费位置 |
| --- | --- |
| `get_home` | `protocol.rs::home` 读取原首页分别编排的新着、偶像、写真、声优、女演员版块。每区只返回实际卡片及对应栏目 ID。 |
| `get_listings` / `get_manga_list` | `CHANNELS` 对应官网五个主导航分类。用 `args.page.cursor` 选择 `/category/{slug}/page/{n}`，从原站加载更多链接判断是否继续。 |
| `get_filters` / `search` | 关键词通过 WordPress `s`，联合检索使用真实的 `category_name`。空关键词回到新着，分类筛选不会覆盖浏览栏目。支持作用域的宿主只收到 `scope: "search"`，默认值为空字符串，旧宿主保留关键词搜索。 |
| `get_manga` / `get_chapters` | 根据固定同站报道路径读取标题及公开图片，一篇是一章。 |
| `get_pages` / `get_image_request` | 正文只取 `a.single_image` 自带的大图地址，去除重复项，保留站方顺序。站点同时输出根域和 WWW 别名，统一到经验证的官网 WWW 路由。 |

公开阅读不需要账户。附带的评论、视频和外站商店入口不作为正文图片。
