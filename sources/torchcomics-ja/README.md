# トーチweb

リイド社的トーチweb给不常见的漫画表达留了位置。这里的日语连载和短篇既写普通人的生活，也有作者用画面和叙事做的大胆实验。

## 移植前的源码对照

参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 `src/ja/torchcomics`。上游等级为 SAFE，匿名阅读。[上游源码](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/ja/torchcomics)

| 行为 | 上游与 Koma 对照 |
|---|---|
| 目录 | `browse` 从 `/product` 读取实际更新顺序。现场首屏与 `product_paging?_page=1` 同为 10 条，第 2 页使用 `_page=2`，避免漏过这一页。筛除书店公告和由多部其他作品组成的编辑部特辑，空页终止。 |
| 搜索和筛选 | `get_manga_list → browse` 直接读取 `/product` 作品目录，这是唯一顶层栏目。`search` 保留原站作品搜索，`get_filters` 返回空数组。 |
| 详情和目录 | `details` 和 `chapters` 核对 `/product/<slug>`，读取真实作者、标题、简介、公开话列表并保留官网从旧到新顺序。无目录时，只读取封面实际指向的 `/story/` 短篇入口。 |
| 页图 | `get_pages` 读取官方阅读器内的 `.manga_page:not(.info_page) span[img-url]`，跳过 AD 推广图。全章图片由一次请求取得并保持顺序。 |
| 首页与设置 | 使用更新作品目录。SDK 的 `get_home` 返回 `unsupported`，没有账号或设置。 |

本次版本 0.1.1 的简介参考[站点资料](https://to-ti.in/about)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。
