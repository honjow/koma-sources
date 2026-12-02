# Loading Artist

格雷戈尔把画画时的拖延、办公室的尴尬和猫的捣乱画成彩色短漫，前几格越像真实日常，最后一格的转折就越出人意料。 [原站资料](https://loadingartist.com/faq/) [原站资料1](https://loadingartist.com/plucked-up/)

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 LoadingArtist.kt 与 SAFE 源声明。上游将 `/archives` 表示为单作品，再通过 `search.json` 枚举漫画、游戏和美术。Koma 每个公开短篇对应一个作品和一章，ID 从官网 slug 产生，章节粒度不同，未声明 Mihon 迁移。

| 行为 | Koma 路径及边界 |
| --- | --- |
| 浏览与筛选 | `get_manga_list` 读取官网 `.comic-thumb` 的实际新旧顺序，`search` 消费 `args.query` 与 `args.filters.order`。筛选面板用于关键词搜索，`args.page.cursor` 每页 18 条 |
| 封面 | 目录同次请求直接提供第一方缩略图及公开请求头。无需章节 HTML，脱离漫画目录的广告、插画区、游戏及会员篇均不枚举 |
| 详情与阅读 | `get_manga` 和 `get_chapters` 读取该篇标题，`get_pages` 跟随上游 `.main-image-container` 提取正文。首方 HTTPS 图片通过 `get_image_request` 提供，没有登录与付费处理 |

原件与成品见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
