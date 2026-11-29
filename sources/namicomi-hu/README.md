# NamiComi 匈牙利语

NamiComi 的匈牙利语安全分级漫画分区，代表作 The Daughter of Time (HUN)、A Cickány és a Sonka。只提供站方标记 safe 的漫画以及匿名 gating/check 允许的章节；不收小说与登录/付费章节。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 `src/all/namicomi/build.gradle.kts`、`NamiComi.kt`、`Filters.kt`、DTO 和 `ExtensionPlugin.kt`；hu 在真实语言清单中。名称 NamiComi，语言 hu，versionId=1，计算键 `namicomi/hu/1`，Mihon sourceId **7787558791584052317**。本源以已验 `namicomi-bg` 的私有文件副本适配，既有源逐字节未修改。

| 行为 | 上游/原站 | Koma 适配 |
|---|---|---|
| 热门/最新 | `/title/search` 的 views / publishedAt 降序 | `browse` 固定 `availableTranslatedLanguages[]=hu`、`contentRatings[]=safe`、hasAvailableChapters=true 与漫画类型；offset=cursor×20 |
| 搜索/筛选 | title、publicationStatuses[]、order[...] | 关键词与状态/排序/方向在同一个 API 请求求交；不把默认筛选套进 latest |
| 标题简介 | 目标语言 / en / 首个值 | `localized` hu→en→站方首个值 |
| 详情 | `/title/{id}` includes 关系 | 作者 organization、标签与状态为原始公开字段 |
| 章节 | `/chapter` translatedLanguages[]=hu、volume/chapter 降序与 offset | 聚合仅章节元数据（200/批，最多 8000），gating/check 每批核验匿名访问；默认隐藏锁定话 |
| 阅读 | `/chapter/{id}`、`/gating/check`、`/images/chapter/{id}?newQualities=true` | 同时校验父作品 safe 类型、章节语言 hu、父 ID 和匿名权限；一次响应即完整页表，不逐页扫描 |
| 图像设置 | newQualities 的 medium/high/source/low | `imageQuality_hu`；仅名称不虚报固定像素；`showLockedChapters_hu` 不授予额外权限；`chapterOrder_hu` 仅改变显示顺序，readingOrder 恒为最早章起的位置 |
| 身份 | 上游 work 裸 titleId，chapter 裸 chapterId | work=`namicomi:hu:{title}`；chapter=`namicomich:hu:{title}:{chapter}`；Mihon chapter.targetIdSegment=3 从目录提取真实 chapterId 对齐，保留父作品安全验证 |

当前实测仅四部安全分级且有 hu 章节的作品；不把全平台其他语言首页推荐混入该分区。页图只允许 uploads.namicomi.com 的 HTTPS；图片质量按 API 实际响应尺寸验收。

## Koma 调用链与宿主边界

`get_listings → get_manga_list(args.listingId,args.page.cursor)` 与 `get_filters → search(args.query,args.filters,args.page.cursor)` 分离；榜单 `supportsFilters=false`，筛选项 `scope=search`，仅协商 `source_filter_search_without_query_v1` 后返回 `useSearchForFilters=true`。请求在 `src/runtime.rs` 验证并分派至 `src/protocol.rs`。空结果统一在本源 `port_support::items` 终止游标，禁止宿主连续空页翻页。

设置只读取请求 `v["settings"]`。HTTP 仅消费状态码及 bodyText，不读取响应 headers，不使用任何未公开宿主导入。`get_pages` 一次读取章节接口/正文 HTML 中已经给出的整话 URL 数组，不逐页预扫；`get_image_request` 验证精确 HTTPS 图片主机与路径并添加 Referer，不扩大权限。所有图像为原站直出的 JPEG/PNG/WebP，不需要图片还原处理器。

章节位置使用 SDK `GroupedChapters` 的 `main` 组：最早可读章节 readingOrder=0，显示逆序不会反转阅读顺序。作品、章节 ID 不依赖展示标题。`src/port_support.rs` 从现有已验入口适配为本源私有副本，未改共享代码或已发布源。

## 素材与验收

官网原件、尺寸、SHA-256 与无放大的处理流程见 `ASSET_SOURCES.md`。最终包图标和真实样页拼图为根目录 `wave40_pkg_icons_review.png` 与 `wave40_sample_images_review.png`。详细网络输出与包内 WASM 实证在 `dist/wave-40/verification.json` 及 `evidence/`。当前验证为开发机及物理网络直连，不等同真机 QA。

## 有界瞬断恢复

`port_support::request` 对负值宿主传输失败和 HTTP 信封中的正文读取 network_error 均最多重试一次（总计最多两次）。这是匿名只读调用；HTTP 4xx/429/5xx、取消和站内解析失败不重试。不提高权限，不从响应头取认证或分页信息，也不通过循环翻空结果页补救。
