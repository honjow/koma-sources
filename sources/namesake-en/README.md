# Namesake

艾玛误入奥兹国，被当成下一任桃乐丝，妹妹却能让笔下的故事成真。姐妹在童话之间穿行，试着改写早已安排好的结局。 [原站资料](https://www.namesakecomic.com/the-story)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

0.1.0 / en / nsfw=false / contentRating=safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。完整树与实际读取的 Kotlin / build.gradle.kts / ExtensionPlugin 原件及SHA保留于 `dist/wave-44/evidence/upstream/`。该快照没有本站的独立扩展目录；不编造独立Mihon sourceId。第一方公开HTML与API是本源实际访问和权限的依据。

| 行为 | 固定上游/第一方证据 | Koma位置与适配边界 |
| --- | --- | --- |
| 上游归属 | Hiveworks.kt的通用阅读器会对成员站请求/comic/archive，取select的option、当前#cc-comicbody img；build.gradle声明Hiveworks Comics/en/SAFE | 本源固定Namesake官方单站，不继承多域目录或其他成员站的权限/评级。没有冒用整个Hiveworks聚合来源的Mihon别名，避免抢占其他漫画的导入 |
| 发现/搜索 | 官网是一个连续漫画系列，主角为Emma与Elaine | catalog仅一个真实系列，不把页面假装独立作品；有限目录无下一页，不虚构热门/最新。search在系列资料及真实页标题中匹配，空结果next=null |
| 详情 | /the-story、/authors与首页明确童话世界、Isabelle Melançon / Megan Lavey-Heaton、每周更新 | archive()/details()，简介为核实后的固定概要；作者与主题来自第一方说明，status=ongoing。封面用官网Prologue实际缩略图；缺失为kind:none |
| 完整目录 | /comic/archive中select[name=comic] option含所有实际reader路径和日期/标题 | 按实际菜单顺序去重，每200项为一个SDK章节响应页；position在分页与反向显示时保持全局稳定，get_chapters从请求JSON读取chapterOrder_namesake |
| 重要取舍 | 归档的卷封面链接和章节边界存在错位，番外与主线交错 | 不猜测日期间隔、卷/章节页数或插图归属；沿原站阅读菜单逐条保留。这与Hiveworks逐reader条目的模式一致，不会漏掉夹在主线中的公开番外 |
| 进入阅读器 | 站方单个/comic/SLUG页面含实际img#cc-comic | get_pages仅GET指定页一次；不扫前面数千页。get_image_request仅限官网/comics、/comicsthumbs真实图片，不读headers、不依赖登录，不含商店/Patreon内容 |
| 身份 | 作品namesake:main；章节namesake-page:SLUG；图片ID按章节与原序 | 原始slug稳定；不为重新绘制封面改写其他页身份；顺序由官方菜单决定 |

本源只提供一个真实系列。`get_listings`不伪造popular/latest和分页，`get_filters`为空。章节显示顺序可选升/降序，阅读顺序仍沿原站。表情或旧番外可能使用原生GIF，保留宿主支持的原图，不转码为假PNG；抽检样本的真实格式记录于验证报告。

## 宿主调用链、素材与验收

SOURCE_INFO/metadata → get_listings/get_filters/get_settings → get_manga_list(args.listingId,args.page.cursor) / search(args.query,args.filters,args.page.cursor) → get_manga(args.mangaId) → get_chapters → get_pages → get_image_request。源的设置只从v["settings"]读取；最终WASM严格检查生产koma_host白名单，无get_setting。HTTP只用bodyText/状态码，模拟信封不构造响应headers。

固定英文基准description与五语source.description/presentation来自同一目录。原件、工艺和像素证据见ASSET_SOURCES.md；官网原件、处理稿、最终包实图均实物审图，不把低清favicon放大，也不虚构素材。这些原图无需拼块/DRM处理器。

本轮只在本地主机en0无代理与最终包WASM验证，不能外推其他运营商或冒充真机QA。完整数据、可选字段夹具、分页终态、图像字节和解码、包/WASM SHA见dist/wave-44/verification.json与wave44_sol_report.md。无设备操作，无commit/push。

### 原站公告与日期边界

原站菜单也包含Sketch Update和作者公告图。本源不擅自重排或删除这些站方阅读条目；验证会将公告单独标注为notice，不将其算作正文样张。2026-11-26的Oh no为作者健康公告，前一条2026-11-19的Bachelor pad另作最新真实剧情图抽检。标题中的原文日期保留，不把无时区的日期擅转为SDK时间戳；顺序依据站方菜单与稳定readingOrder，不宣称提供按时间戳的章节过滤。
