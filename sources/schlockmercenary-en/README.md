# Schlock Mercenary

Howard Tayler 的科幻喜剧《Schlock Mercenary》讲述 Tagon 雇佣兵团在星际冒险中的荒诞日常。本源按官网二十卷书目整理 2000–2020 年的每日连载，不收录完结后的商品公告。

版本0.1.0，language=en，nsfw=false / contentRating=safe，minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，实际读取build.gradle.kts、对应Kotlin与ExtensionPlugin计算规则；原件与SHA保存在dist/wave-43/evidence/upstream。本源代码位于src/protocol.rs；复用既有port_support只读，不修改任何已发布源。第一方HTML是当前请求/权限边界的最终依据。

| 行为 | 参考/原站真实规则 | Koma消费与停止条件 |
| --- | --- | --- |
| 固定参考 | src/en/schlockmercenary/Schlockmercenary.kt，name=Schlock Mercenary / en / versionId=1，SAFE | 标准name.lowercase()/lang/1的MD5前8字节大端&Long.MAX_VALUE得到Mihon ID：4705692208637300585；work /YYYY-MM-DD → schlock:YYYY-MM-DD |
| 书目/详情 | /archives/ div.archive-book / h4 a / .book-cover / p | books 只收Book 1–20主线，排除之后的商品通知；保留实际描述、Howard Tayler、completed；可选封面缺失为none |
| 搜索/排序 | 上游search为空，supportsLatest=false | 增加有限官方书目内的关键词+site/title排序交集，分页前过滤；browse每页5项；不伪造latest或热门 |
| 章节适配 | 上游叙事章节由两个日期边界定义，然后进入reader前逐日GET整章 | 新源独立以官方日刊单元为chapter，按书卷起点到下卷起点(不含)列日期；最后卷止于官网下一条非书目2020-07-25之前；日刊无断更，日历正确处理闰年 |
| 页表/按需 | 上游div#strip-DATE > img；每天可能一张或多张 | get_pages仅核实一次目录+当前日HTML，共2次固定请求，取当天所有实际直系img；不会把多图只留首张，不预扫数百天；广告/预载图片排除 |
| 导入边界 | 上游chapter是叙事日期段，本源chapter是日刊 | 只声明Mihon作品映射，不声明chapter/samePageOrder，避免把旧章内页进度错误映射到每日单图；这是全新Koma源，无已有Koma用户ID被改写 |
| 设置/安全 | chapterOrder_schlockmercenary / 输入settings | 独立schlock:BOOK_START / schlockday:BOOK_START/DATE；日期与书目边界校验，越界chapter_locked；显示逆序不改变chronological position |

## 宿主调用链与强契约

SOURCE_INFO/metadata → get_listings/get_filters/get_settings → get_manga_list(args.listingId,args.page.cursor) / search(args.query,args.filters,args.page.cursor) → get_manga → get_chapters → get_pages → get_image_request。全部菜单、设置、错误及安装描述由同份metadata投影zh-Hans/zh-Hant/en/ja/ko；正文与章名保持原站语言。

runtime.rs中的list_out在items为空时强制next=None。无词筛选仅在feature(source_filter_search_without_query_v1)协商后useSearchForFilters=true，scope=search，listings supportsFilters=false（有实际筛选者）。所有设置只读输入JSON；没有get_setting、响应headers、认证/JS旁路依赖。HTTP network_error至多重试一次，403/权限错误不绕过。稳定身份必需，可选封面/作者/标签缺失不令整页失败。

真实普通漫画图无需wasm_image_v1，不新增拼图或图片处理器。get_image_request只给同站HTTPS公开图片附Referer与非AVIF Accept。不依赖代理/特殊UA；本地主机物理en0无代理验证不代表所有运营商或真实设备网络已验收。

素材URL、原生尺寸、原件/输出SHA、处理与实物审图见ASSET_SOURCES.md及wave43_pkg_icons_review.png；本轮不操作设备，App列表呈现交后续真机QA。最终ZIP内WASM全接口/全目录与空结果/缺封面边界、原图解码证据见dist/wave-43/verification.json及wave43_sol_report.md。
