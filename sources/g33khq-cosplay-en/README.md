# G33K-HQ Cosplay Galleries

G33K-HQ 摄影分类首页中明确标为 Cosplay 或 Fanime 图集的报道。以 `suggestive` 收录公开漫展服装摄影，限定图集文章和正文图库节点。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。该版本 Kotlin 源及模块设置无此域名，参考[摄影分类](https://g33khq.org/category/photography)和[范例图集](https://g33khq.org/fanime-photo-gallery-2026)。

| 官网行为 | Koma 调用及对应实现 |
| --- | --- |
| 摄影分类首页混合不同编辑区块，多个区块有相同文章 | `get_manga_list` → `browse` 选取标题符合范围的图集，按文章 slug 去重并保持原站顺序，依 `args.page.cursor` 每页 2 篇 |
| 页面没有独立的 Cosplay 图集排序或搜索接口 | `get_filters` 在宿主支持时提供空词倒序；`search` 匹配已收录的标题，再套用排序 |
| WordPress 文章的 Open Graph 与正文图库公开 | `details` 取标题、封面及存在时的简介；`chapters` 将全文作为一章；`get_pages` 按 DOM 顺序取图库和轮播图，不取站内广告或相关文章 |
| WordPress 图片 CDN 本身包含原图路径 | 仅对含第一方路径的 CDN 地址还原为 `https://g33khq.org/wp-content/uploads/…` 并去重；`get_image_request` 校验第一方图片地址 |
| 已核对的文章、图集和原图可匿名读取 | 不登录，不使用外部账户数据 |

本地核对可搜索 `Fanime`，检查 2025、2026 相册的总数及最后一张，再打开 `GalaxyCon` 检查中间照片。
