# Gunnerkrigg Court

Tom Siddell 的官方科幻奇幻长篇。安蒂莫妮在寄宿学校遇见机器人与神话生物，追查附近森林的秘密。收录官方主线归档的公开章节，保留实际页码与顺序。

## 移植前的源码对照

固定参照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 `src/en/gunnerkriggcourt`。上游 `getPopularManga` 返回一部长篇，`supportsLatest=false`，目录读 `/archives/`，将每个 `div.chapters option` 当成一个阅读条目，正文读 `/?p=…` 的 `img.comic_image`。本源以官方 `chapter_button` 分组，选项仍是唯一页码依据。章内缺号由站点决定，不补造页面。两端章节粒度不同，不宣称可逐话迁移 Mihon 进度。

| 操作 | Koma 入口与适配 |
| --- | --- |
| 目录与搜索 | `get_listings` 提供单作品目录，`supportsFilters` 为 false。输入关键词后，`search` 以作品名和简介匹配，可叠加 `args.filters.status`。单作品没有热门榜或独立最新榜 |
| 详情 | `get_manga` 采用固定官方书目身份 `gkc:archives`、作者及作品简介，封面使用经官网首章阅读页验证的 600×800 原始章封，省去一次逻辑封面解析 |
| 章节 | `get_chapters` 解析 `a.chapter_button`，用首个已发布页号构成稳定 ID，`args.page.cursor` 每 100 章翻页，`settings.chapterOrder_gkc` 控制显示顺序，不改变原阅读顺序 |
| 页表 | `get_pages` 仅读一次归档，选取该章按钮之后的下拉选项，返回逻辑页地址 |
| 读图 | `get_image_request` 仅读指定 `?p=…` 页，从 `img.comic_image` 提取同站 `/comics/` 原图，无整章预加载 |

设置从请求 JSON 读取。公开 GET 不需登录、响应头能力或图片处理器。图标来源和原生尺寸见 ASSET_SOURCES.md。
