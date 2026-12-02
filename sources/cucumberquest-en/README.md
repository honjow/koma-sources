# Cucumber Quest

胆怯的兔子少年和跃跃欲试的妹妹踏上旅程，在色彩明亮的梦境王国结交伙伴，也把勇者讨伐魔王的套路翻了个面。 [原站资料](https://cucumber.gigidigi.com/)

连载自 2019 年起暂停。

当前筛选面板为空。搜索仍接受旧请求传入的单项参数，以兼容既有预设。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 未见独立扩展。参考 Hiveworks 的单篇读图入口，以作者官网 WordPress Webcomic 和 Archive 为协议依据。目录由实际链接组成，包含无单独粗体标题的 Interlude 3 和 4。

| 行为 | Koma 路径及边界 |
| --- | --- |
| 单作品目录 | `get_manga_list` 提供作品目录，作品详情使用官方章封原图。搜索匹配作品名称及简介，状态筛选消费 `args.filters.status`，保留旧状态筛选请求 |
| 章节与顺序 | `get_chapters` 按 Archive 段落取序章、章节和插话，以各段的首个真实 slug 保持身份稳定。`settings.chapterOrder_cq` 只调整显示顺序 |
| 页表 | `get_pages` 单次读取归档，保留作者发布顺序和独立章封，既不补造缺号也不预读各页 HTML |
| 阅读 | `get_image_request` 按需读取一个 `#koma-page`，从 `.webcomic-image` 返回同站 HTTPS 正文。无需账户或图片解密 |

覆盖范围为官方归档列出的图像章节。原件与成品见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
