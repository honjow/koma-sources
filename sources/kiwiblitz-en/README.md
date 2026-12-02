# Kiwi Blitz

几个少年想在近未来当超级英雄，连奇异鸟造型的机甲也能开上街头。美式英雄漫画的劲头，碰上了日式机甲动画的想象力。 [原站资料](https://www.kiwiblitz.com/about) [原站资料1](https://www.kiwiblitz.com/cast)

作者在官网 About 说明漫画目前休刊。

## 移植前的源码对照

对照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)。未找到 Kiwi Blitz 独立扩展。参考其 ComicControl 阅读路径，目录身份以作者[官网归档](https://www.kiwiblitz.com/comic/archive)为准。

| 行为 | 上游与 Koma 路径 |
| --- | --- |
| 单作品目录 | `get_manga_list` 只列 Kiwi Blitz，使用官网首章真实缩略图。`search` 按名称、作者与简介匹配，单作品不显示状态筛选，仍识别旧状态参数。空结果或第 2 页终止分页 |
| 章节 | 参考扩展将 `select[name=comic] option` 逐条列为章。这里以 `.cc-storyline-header` 的编号 Track 为章边界，正文保留主下拉菜单顺序；Art inserts 等交错补页仍留在作者发布位置 |
| 章序 | `get_chapters` 以各 Track 首个 slug 标识，设置 `settings.chapterOrder_kb` 可从头或从尾展示，均保留正向阅读顺序 |
| 页表与正文 | `get_pages` 一次读归档，返回章内公开地址。需要某页时，`get_image_request` 打开该页并解析 `#cc-comicbody img#cc-comic`，沿用参考扩展的正文范围。HTTPS 第一方，无登录、付费或解密 |

官网品牌原件和处理记录见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
