# マンガ図書館Z

由赤松健创办的 J-Comi 演进而来的日语合法漫画复刻站点（现由 J Comic Terrace 运营），提供获作者授权再发行的绝版及早期漫画，支持还原防拆拼图。此源仅收公开免费、正式发行的少年・男性和少女・女性作品。

## 移植前的源码对照

[Keiyoushi MangaToshokanZ 固定版本](https://github.com/keiyoushi/extensions-source/tree/3d10cf18f29fa561364c51a82e153362402faee8/src/ja/mangatoshokanz)使用人气榜和 AJAX 目录，并从 `series/detail` 读取分卷。其 Android 图片拦截器按 viewer 的像素矩形复原原书页。

| 宿主入口 | 原站与书源行为 |
| --- | --- |
| `get_listings`、`get_manga_list` | 两个公开分类各有人气与最新，另有总榜。分页根据 `args.page.cursor` 映射到原站 XHR 页和页内偏移，每次限制阅读器权限核验次数。 |
| `search` | 首批来自 `title/index` 的真实关键词结果，其后使用 `title/addpage_renewal`。目录和搜索都核对候选的正式卷、分级及免费声明。 |
| `get_manga`、`get_chapters` | 读取 `series/detail` 的多卷或单卷重定向。每卷重新核验，只保留原站明确向游客开放的完整卷。 |
| `get_pages`、`get_image_request` | `virgo/view` 提供完整有序页表，直接携带原站图片地址。逐页解析绑定卷、系列和页序，并协商 `source_required_image_decode_wasm_v1` 后向宿主返回图片和该页拼块配置。封面沿普通请求。 |

访问准入要求 `open`、`official`、`r18=0`、`is_paid=0`、`premium=0`、访客完整页表和指定分类。原站《海底軍艦》明确标为「無料で読む」，其 `Book.reading` 为 0，因此使用免费及试读声明和完整页数核验权限。上游的成人域、TL、BL、账户逻辑及访问拦截器不适用于此公开子集。像素实现参照 [随包处理器说明](../../image-processors/mangaz-tiles/README.md)。 [官方问答](https://www.mangaz.com/company/faq)
