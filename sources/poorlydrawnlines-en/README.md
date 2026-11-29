# Poorly Drawn Lines

Reza Farazmand 的《Poorly Drawn Lines》用简洁画风描绘动物与人类的荒诞日常，收录《On the Road》《Through it All》等官网漫画短篇；博客、图书宣传、新闻及动画宣传帖不在收录范围内。

0.1.0 / en / nsfw=false / contentRating=safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。完整树与实际读取的 Kotlin / build.gradle.kts / ExtensionPlugin 原件及SHA保留于 `dist/wave-44/evidence/upstream/`。该快照没有本站的独立扩展目录；不编造独立Mihon sourceId。第一方公开HTML与API是本源实际访问和权限的依据。

| 行为 | 上游参照/第一方证据 | Koma位置与消费边界 |
| --- | --- | --- |
| 参考实现 | 固定SandraAndWoo.kt以ComicPress的#comic img读取原图；仓内已验FoxTrot展示WordPress独立短篇契约 | 本源独立实现本站公开REST/HTML，不改旧源，也不冒用其他来源Mihon别名 |
| 目录范围 | /wp-json/wp/v2/categories确认3=Comic，其他分类为新闻/博客等 | safe_post()强制Comic并排除Blog/Books/News/Playlists（4/23/13/12）；详情与章节直入也检查分类，纯文章不进入漫画目录 |
| 目录分页 | /wp-json/wp/v2/posts公开body JSON | browse()用per_page=21 + offset=(page-1)*20，额外1项证明next；不用x-wp-total等响应headers。单条缺图、作者、标签、日期不让整页失败；空列表强制终止 |
| 最新/归档 | WordPress的date/order | get_listings列真实latest(desc)/archive(asc)，browse(false)忽略默认搜索筛选；没有按日期伪造人气榜 |
| 搜索/筛选 | REST search + after/before + order + categories | 有词和空词都消费相同的年份/排序服务端交集；年份来自公开首/尾发布日期，边界包含当年1月1日。feature(source_filter_search_without_query_v1)、scope=search、supportsFilters=false |
| 详情 | 真实title/content/excerpt和公开作者/标签 | project()容错缺展示字段，title退回稳定post ID、缺封面kind:none；短篇没有剧情简介时保留真实原文caption或标题，不生成虚构梗概；单篇status=completed不是宣告全站完结 |
| 章节/页表 | 一篇公开post就是一则完整短篇 | get_chapters单条，不虚构多章；get_pages只请求指定post的content实际图片，请求数不会随图数增长，无整章逐页预扫 |
| 图片/封面 | 正文content中的实际/wp-content/uploads图片 | 以真实正文图/srcset作预览，无图则kind:none，不猜测文件名 |
| 身份/设置 | 作品pdl:POST_ID、章节pdl-ch:POST_ID | 数字ID稳定；每篇通常一页，无无意义章节排序设置，get_settings=[]；读者UI保持五语 |


## 宿主调用链、素材与验收

SOURCE_INFO/metadata → get_listings/get_filters/get_settings → get_manga_list(args.listingId,args.page.cursor) / search(args.query,args.filters,args.page.cursor) → get_manga(args.mangaId) → get_chapters → get_pages → get_image_request。源的设置只从v["settings"]读取；最终WASM严格检查生产koma_host白名单，无get_setting。HTTP只用bodyText/状态码，模拟信封不构造响应headers。

固定英文基准description与五语source.description/presentation来自同一目录。原件、工艺和像素证据见ASSET_SOURCES.md；官网原件、处理稿、最终包实图均实物审图，不把低清favicon放大，也不虚构素材。这些原图无需拼块/DRM处理器。

本轮只在本地主机en0无代理与最终包WASM验证，不能外推其他运营商或冒充真机QA。完整数据、可选字段夹具、分页终态、图像字节和解码、包/WASM SHA见dist/wave-44/verification.json与wave44_sol_report.md。无设备操作，无commit/push。

### 全量分页发现的动画宣传

原站Comic分类1676项中，8213/8285为纯video宣传，8236为FXX/Hulu的动画宣传GIF，而非漫画。源对/posts所有目录/搜索/筛选请求统一追加exclude=8213,8285,8236，直入也拒绝；未来明确纯video/iframe且没有图片的内容不投影为漫画。真实缺cover/content/author/tags的条目仍保留，返回kind:none，不将缺图当视频判据。旧稿证据保存在evidence/pdl-video-promotion-evidence.json，最终包需重跑全84页。
