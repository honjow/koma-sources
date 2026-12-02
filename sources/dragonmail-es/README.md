# Dragon Mail

## 原站与宿主对照

作品入口是 [Fadri 西语原站](https://fadri.org/dragonmail/)，章节来自[西语归档](https://fadri.org/dragonmail/archivo.php?lg=es)。浏览和搜索返回同一作品卡，搜索可匹配作品或原站分组标题。原站归档在同一容器中交错列出分组标题和页链接，`archive` 按文档顺序建立章节，保留两个 Intermezzo，并排除 `sec=ext` 附录。稳定章节 ID 使用组内首个 `pg`；单页 ID 使用其自身的 `pg`。

Koma 的 `get_pages` 每章只读取一次归档，返回逐页定位。ReaderPageSourceAdapter 用该定位调用 `get_image_request`，源只读取该页的西语正篇 HTML 并返回 `/dragonmail/comic/` 下的原图。
