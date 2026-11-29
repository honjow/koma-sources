# Buttersafe

Alex Culang 与 Raynato Castro 的《Buttersafe》以荒诞想象和出人意料的收尾见长，收录《Turkey and Friends》《Sleeping Alone》等作者官网漫画及原文附记，排除新闻栏目。

0.1.0 / en / nsfw=false / contentRating=safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。完整树与实际读取的 Kotlin / build.gradle.kts / ExtensionPlugin 原件及SHA保留于 `dist/wave-44/evidence/upstream/`。该快照没有本站的独立扩展目录；不编造独立Mihon sourceId。第一方公开HTML与API是本源实际访问和权限的依据。

| 行为 | 上游参照/第一方证据 | Koma位置与消费边界 |
| --- | --- | --- |
| 参考实现 | 固定SandraAndWoo.kt以ComicPress的#comic img读取原图；仓内已验FoxTrot展示WordPress独立短篇契约 | 本源独立实现本站公开REST/HTML，不改旧源，也不冒用其他来源Mihon别名 |
| 目录范围 | /wp-json/wp/v2/categories确认3=Comic，其他分类为新闻/博客等 | safe_post()强制Comic并排除News（4）；详情与章节直入也检查分类，纯文章不进入漫画目录 |
| 目录分页 | /wp-json/wp/v2/posts公开body JSON | browse()用per_page=21 + offset=(page-1)*20，额外1项证明next；不用x-wp-total等响应headers。单条缺图、作者、标签、日期不让整页失败；空列表强制终止 |
| 最新/归档 | WordPress的date/order | get_listings列真实latest(desc)/archive(asc)，browse(false)忽略默认搜索筛选；没有按日期伪造人气榜 |
| 搜索/筛选 | REST search + after/before + order + categories | 有词和空词都消费相同的年份/排序服务端交集；年份来自公开首/尾发布日期，边界包含当年1月1日。feature(source_filter_search_without_query_v1)、scope=search、supportsFilters=false |
| 详情 | 真实title/content/excerpt和公开作者/标签 | project()容错缺展示字段，title退回稳定post ID、缺封面kind:none；原文作者附记保留，包括-Alex等署名；未知署名不硬猜；单篇status=completed不是宣告全站完结 |
| 章节/页表 | 一篇公开post就是一则完整短篇 | get_chapters单条，不虚构多章；get_pages只请求指定post+该篇HTML，取#comic img，请求数不会随图数增长，无整章逐页预扫 |
| 图片/封面 | API不含ComicPress绘图地址，实际HTML的#comic img是唯一原图依据 | 列表和详情封面为原篇URL#koma-cover，逻辑封面必须省略headers，让宿主经get_image_request懒解析当前篇HTML一次；解析后的第一方CDN请求才附image_headers()。若逻辑封面携带headers，宿主公开封面快速路径会跳过WASM并误将HTML当图片。缺link则kind:none。正文用同一来源原图 |
| 身份/设置 | 作品bs:POST_ID、章节bs-ch:POST_ID | 数字ID稳定；每篇通常一页，无无意义章节排序设置，get_settings=[]；读者UI保持五语 |

### 第一方CDN与匿名边界

正文官网原地址的首次en0请求出现15秒部分下载；官网自身标识资源使用的`buttersafe.wpenginepowered.com`经验证可提供相同/comics文件路径，4图×双Referer均200并真实解码。源只将已验证的/comics图片路径映射到这个第一方CDN，保留原文件路径与Referer，不是第三方热链、验证页UA、账号材料或挑战绕过。API、文章和右上角官网入口仍是www.buttersafe.com。两域请求限速共同声明。最终包需在相同CDN映射下重新验证，原域失败不抹去。首页与公开REST的最新条目可能不同，latest以匿名HTML确能打开的REST发布日期为依据。


## 宿主调用链、素材与验收

SOURCE_INFO/metadata → get_listings/get_filters/get_settings → get_manga_list(args.listingId,args.page.cursor) / search(args.query,args.filters,args.page.cursor) → get_manga(args.mangaId) → get_chapters → get_pages → get_image_request。源的设置只从v["settings"]读取；最终WASM严格检查生产koma_host白名单，无get_setting。HTTP只用bodyText/状态码，模拟信封不构造响应headers。

固定英文基准description与五语source.description/presentation来自同一目录。原件、工艺和像素证据见ASSET_SOURCES.md；官网原件、处理稿、最终包实图均实物审图，不把低清favicon放大，也不虚构素材。这些原图无需拼块/DRM处理器。

本轮只在本地主机en0无代理与最终包WASM验证，不能外推其他运营商或冒充真机QA。完整数据、可选字段夹具、分页终态、图像字节和解码、包/WASM SHA见dist/wave-44/verification.json与wave44_sol_report.md。无设备操作，无commit/push。
