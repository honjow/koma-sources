# Sleepless Domain

Mary Cagle 创作的魔法少女长篇。Undine 与伙伴们守护一座夜间被怪物包围的城市。官方介绍注明前两章由 Oskar Vega 绘制。目录限官网公开的主线、插话与归档标为 `Chapter ???` 的故事页。

## 移植前的源码对照

固定参照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 Hiveworks 通用归档与 `#cc-comicbody` 页图分支。该提交没有本站独立扩展，聚合源身份不能用于本站。原站导航的真正目录路径是 `/comic/archive`，`/archive` 只会显示普通站内页面。

| 操作 | Koma 入口与适配 |
| --- | --- |
| 浏览、搜索和筛选 | 单作品目录。关键词从作品名及简介匹配，旧搜索请求的 `args.filters.status` 仍由搜索处理，空结果无下一页 |
| 详情 | `sd:main` 对应作者官网故事。作者与职责依据 `/about`，缩略图来自真实第一章封面 |
| 章节 | `select[name=comic] option` 为正式发布顺序。保留连续同章段落，遇有插话切分段落以保持连续阅读。排除站务公告、众筹、投票和客图。章节 ID 使用各段首个真实 slug |
| 页图 | `get_pages` 只读归档定位该段，保留实际路径（例如标题 Page 10 对应 slug `chapter-23-page-08`）。`get_image_request` 读取单页 `img#cc-comic`，仅接受同站正文图 |
| 排序 | `settings.chapterOrder_sd` 只改变显示顺序，阅读顺序稳定 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

无登录、响应头能力或未公开宿主 ABI。故事含怪物战斗及较紧张情节。图标原件与核对依据见 ASSET_SOURCES.md。
