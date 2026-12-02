# Harpy Gee

不会魔法的精灵少女带着爱吃馅饼的猫，在小镇帮魔药店找材料。打怪和交朋友一样重要，旅程有股明亮又顽皮的味道。 [原站资料](https://www.harpygee.com/cast)

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。未找到独立 Harpy Gee 扩展。参考同一 ComicControl 平台的 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)，再用[原站归档](https://www.harpygee.com/comic/archive)确认具体章界和正文选择器。

| 行为 | Koma 与上游对应 |
| --- | --- |
| 目录和封面 | `get_manga_list` 提供一部独立连载，封面是原刊第一页的 HTTPS 图片。没有首页逐条取图请求 |
| 搜索和筛选 | `search` 按作品名、作者、简介检索，单作品不显示状态筛选，旧请求中的 `args.filters.status` 仍可读取，每条搜索结果都在第 1 页结束 |
| 章节与章序 | 参考扩展逐页列章。本源依官网编号章和节日特辑标题分组。主下拉菜单保留穿插的客座漫画，跳过两条独立年末更新公告。以开始页 slug 作为章 ID，`settings.chapterOrder_hg` 改变目录显示方向，阅读顺序保持正序 |
| 页表和正文 | `get_pages` 一次读取归档并返回原刊地址。单页 `get_image_request` 解析 `#cc-comicbody img#cc-comic`，与参考扩展的正文范围一致。无需账户、付费或图片解密 |

官网图标原件与处理依据见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
