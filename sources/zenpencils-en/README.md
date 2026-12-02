# Zen Pencils

澳大利亚漫画家 Gavin Aung Than 把 Helen Keller、Carl Sagan、Mary Shelley 等人的话画成独立短篇。这里收录[官网编号原刊](https://www.zenpencils.com/archives/)，包含多图短篇。

## 移植前的源码对照

在 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 完整树中未找到独立扩展。以官网 [Comic Easel 归档](https://www.zenpencils.com/archives/)、[单图原刊](https://www.zenpencils.com/comic/1-ralph-waldo-emerson-make-them-cry/)和[多图原刊](https://www.zenpencils.com/comic/missing/)为协议依据。官网裸域会返回降级跳转，使用所有实测请求均走 HTTPS 的 www 入口。

| 行为 | Koma 与上游对应 |
| --- | --- |
| 单作品目录 | `get_manga_list` 将原刊作为一部合集，封面是首篇的第一方原图。列表和翻页无需逐条解析封面 |
| 搜索与筛选 | `search` 消费 `args.query` 与 `args.filters.status`，旧请求的休刊状态仍由搜索处理。不存在下一页的请求以空结果结束 |
| 分章 | `get_chapters` 取归档的编号条目，以文章 slug 为稳定 ID，接受点号和冒号两种编号。以站方 `EXPLICIT` 标记为筛选依据，排除对应篇目和未编号欢迎帖。设置 `settings.chapterOrder_zp` 控制列表方向，`readingOrder` 保留归档顺序 |
| 阅读 | `get_pages` 按 DOM 顺序提取 `#comic img`，完整保留多张正文图。 `get_image_request` 校验同站 HTTPS 图片路径。无需账户、付费或解密 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

官网图标原件与处理依据见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
