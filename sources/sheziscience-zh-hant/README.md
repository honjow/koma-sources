# 社子科學天地

台北社子文教基金会把浮力、日食和蝴蝶的成长画成繁体科普短漫，让孩子从日常疑问读到背后的自然原理。 [原站资料](https://shezi.org.tw/science/)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

- 官网 [科學天地](https://shezi.org.tw/science/)
- Koma ID `com.sheziscience.zh-hant.koma`，1.5.5 起使用，`nsfw=false` / `safe`
- 语言 `zh-Hant`。双语专题只读繁中图，未标语言的单语专题按繁中处理。

## 移植前的源码对照

Keiyoushi `extensions-source@8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无同域名扩展。以基金会的公开 HTML 为协议依据。Koma 通过本 crate 的 `runtime.rs` 解包请求，消费逻辑在 `protocol.rs`。

| 行为 | 官网 | 宿主与实现 |
| --- | --- | --- |
| 栏目与分页 | 科學天地的 `article.science-card` 是完整目录，没有独立最新、热门或首页接口 | `get_listings` 提供科普漫画，`browse` 按原序每页 8 个专题，读 `args.page.cursor`，空页结束 |
| 搜索与筛选 | 卡片上有标题和短简介，无搜索端点 | `search` 本地匹配标题和简介 |
| 详情 | 卡片与分格专题一一对应 | `details` 返回标题、专题简介和本站封面 |
| 章节与页表 | 专题是单篇漫画，`figure.panel-reader__item` 按顺序给出放大原图锚点 | `chapters` 返回唯一章节与页数，`reader` 只投影官网分格，排除双语专题的日语图 |
| 图片 | 官网同域 HTTPS PNG，目录直接给出刊头图 | `get_image_request` 校验域名和分格目录；不扫描单页或生成额外章节 |
| 登录与设置 | 公开专题无需认证 | 无登录、设置或 HTTP 响应头依赖 |
