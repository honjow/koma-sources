# The Tea Dragon Society

K. O’Neill 创作的儿童奇幻绘本。收录官网公开的初代完整故事。出版方将同名故事标为 8–12 岁。 [作者档案](https://teadragonsociety.com/archive/) [出版方分级](https://www.penguinrandomhouse.com/books/808748/the-tea-dragon-society-by-k-oneill/)

## 移植前的源码对照

对照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的完整 Git 树，未发现独立扩展。以官网 WordPress 漫画归档和公开帖子为上游，参考仓内 `harpygee-en` 的单作与 `#koma-page` 协议。

| 操作 | 原站与 Koma 映射 |
| --- | --- |
| 目录、筛选、搜索、详情 | 单作。第一部已完结，旧搜索请求仍可指定状态。目录共一页。 |
| 章节 | 按 `/archive/` 正文永久链接和 Chapter 1–4 的开篇帖切段。 |
| 正文 | 页表从归档提取永久链接。宿主按需请求 `#koma-page`，从文章 `#comic img` 取实际页面图。 |
| 封面、图片请求 | 首页作者主视觉作为直接封面，图片 URL 为官网 HTTPS 上传目录。 |
| 设置 | 可切换章节显示顺序，原阅读顺序不变。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

建议验证 `Greta` 搜索，Chapter 1 开篇与 Chapter 4 末页。阅读范围对应作者官网漫画，不会引入其他出版卷或商店预览。
