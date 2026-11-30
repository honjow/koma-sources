# Cucumber Quest

Gigi D.G. 的童话冒险长篇。兔子兄妹与伙伴在 Dreamside 展开旅程。官网主线与插话仍可公开阅读，连载自 2019 年起暂停。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 未见独立扩展。参考 Hiveworks 的单篇读图入口，以作者官网 WordPress Webcomic 和 Archive 为协议依据。目录由实际链接组成，包含无单独粗体标题的 Interlude 3 和 4。

| 行为 | Koma 路径及边界 |
| --- | --- |
| 单作品目录 | `get_manga_list` 提供作品目录，作品详情使用官方章封原图。搜索匹配作品名称及简介，状态筛选消费 `args.filters.status`，空词筛选经宿主能力门控 |
| 章节与顺序 | `get_chapters` 按 Archive 段落取序章、章节和插话，以各段的首个真实 slug 保持身份稳定。`settings.chapterOrder_cq` 只调整显示顺序 |
| 页表 | `get_pages` 单次读取归档，保留作者发布顺序和独立章封，既不补造缺号也不预读各页 HTML |
| 阅读 | `get_image_request` 按需读取一个 `#koma-page`，从 `.webcomic-image` 返回同站 HTTPS 正文。无需账户或图片解密 |

覆盖范围为官方归档列出的图像章节。原件与成品见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
