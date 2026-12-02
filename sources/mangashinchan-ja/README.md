# まんがクレヨンしんちゃん.com

双叶社的蜡笔小新漫画官站，野原家的吵闹日常之外，还有广志认真琢磨上班族午饭的故事。大人小孩都有自己的笑点。 [原站资料](https://manga-shinchan.com/hiroshi-hirumeshi/all_episodes)

收录范围沿用出版社提供的可读漫画话；购买链接和宣传附页不作为漫画正文。

## 移植前的源码对照

固定查阅 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的源目录与现有 Koma 源后，未发现该独立站点的对应 Kotlin 扩展。本源依据官网一方 HTML 独立实现，不能冒认无对应的 Mihon sourceId；不声明 `identity.mihon`。网络对照的官网 HTML 保留在 `dist/wave-40/evidence/shinchan-*`。

| 行为 | 原站证据 | Koma 消费 |
|---|---|---|
| 作品目录 | 首页 `.header__modal-logo` 对应八种连载 | `browse` 去重为稳定系列 slug；目录栏目不是虚构人气榜，无分页 |
| 最近更新 | 同一卡片 `.update-date` 的月日 | 完整八种系列按最新日期排序；使用白名单只读 `unix_time_ms` 按日本时间处理跨日/跨年，未改变原站日期 |
| 搜索/组合筛选 | 完整八种系列标题及实际配信形式 | 仅作品标题搜索；系列家族×连载形式×完整目录排序在单次首页请求内求交集。不是正文全文检索 |
| 详情 | `/{slug}` 的主作品图、`.-about span`、`h4 a[href*=/author/]`、章节人物标签 | 标题/封面/简介/作者/标签；原站无出版状态字段，保留 unknown，不把配信计划伪作原作连载状态 |
| 目录 | 作品页最新话与常设首话的真实 `/episode/` 链接 | `chapters` 只收有免费 reader URL 的条目；无 URL 的单行本购买档案不伪造章节，不为几百个不可读存档扫全站分页 |
| 阅读 | 章节 HTML `/book_data/article_data/` 图片 | `reader` 先复核作品页仍公开该章节；已到期返回 chapter_locked；新版仅取 `/book_data/article_data`，旧版按官网 data-ptbinb → bibGetCntntInfo(匿名 cid/k) → 原站返回的非会员试读 content.js 取页表；不请求会员版目录。严格排除宣传/推荐/购买链接 |
| 目录顺逆序 | 原站日期与公开首/末话顺序 | `chapterOrder_shinchan` 只改变显示顺序，readingOrder 恒为日期升序的位置 |

免费范围会按站方时限轮换；首话短篇可能仅四页，这是完整漫画正文而非自动截断试读。每部样本跨公开章节核验六张不同正文图片。

## Koma 调用链与宿主边界

`get_listings → get_manga_list(args.listingId,args.page.cursor)` 与 `get_filters → search(args.query,args.filters,args.page.cursor)` 分离；榜单 `supportsFilters=false`，筛选项 `scope=search`，返回 `useSearchForFilters=false`，供关键词搜索使用。请求在 `src/runtime.rs` 验证并分派至 `src/protocol.rs`。空结果统一在本源 `port_support::items` 终止游标，禁止宿主连续空页翻页。

设置只读取请求 `v["settings"]`。HTTP 仅消费状态码及 bodyText，不读取响应 headers，不使用任何未公开宿主导入。`get_pages` 一次读取章节接口/正文 HTML 中已经给出的整话 URL 数组，不逐页预扫；`get_image_request` 验证精确 HTTPS 图片主机与路径并添加 Referer，不扩大权限。新话为原站直出 JPEG；旧话为公开 SpeedBinb F 型瓦片 JPEG。随包 `koma_shinchan_speedbinb_processor` 仅支持已核实的 8×8、padding=4 格式，在 `image-processors/shinchan-speedbinb/` 独立实现，不修改旧处理器。`speedbinb.rs` 按固定上游 Crypto.kt 的公开共享随机串、表解码和文件名键选择规则处理匿名页表；严格遵从返回的 ContentServer，不提升非会员试读权限。`get_image_request` 协商 `source_required_image_decode_wasm_v1` 并返回 requiredImageDecode；图片是 JPEG/PNG，正式阅读必须执行随包还原。

章节位置使用 SDK `GroupedChapters` 的 `main` 组：最早可读章节 readingOrder=0，显示逆序不会反转阅读顺序。作品、章节 ID 不依赖展示标题。`src/port_support.rs` 从现有已验入口适配为本源私有副本，未改共享代码或已发布源。

## 素材与验收

官网原件、尺寸、SHA-256 与无放大的处理流程见 `ASSET_SOURCES.md`。最终包图标和真实样页拼图为根目录 `wave40_pkg_icons_review.png` 与 `wave40_sample_images_review.png`。详细网络输出与包内 WASM 实证在 `dist/wave-40/verification.json` 及 `evidence/`。当前验证为开发机及物理网络直连，不等同真机 QA。

## 旧版阅读协议与像素验收

额外固定对照 `lib/speedbinb/{SpeedBinbReader,Crypto,Models}.kt` 与 `descrambler/PtBinbDescrambler.kt`，8d597e1 提交；原件保存在本波 evidence/upstream。`src/speedbinb.rs` 的 `legacy_pages` 接收匿名接口的 public guest range；不替换 server URL 中的 non_member_trial、不使用 ShopURL、不使用登录数据。source WASM 导入只增加生产白名单的 random_bytes/unix_time_ms。还原处理器 F 型坐标与固定 Kotlin 逐项对照；提取最终包自定义节中的处理器，用 Pillow 独立实现作逐字节 RGBA 与像素比较。此处原站先前需要 k 参数的 403 不作为最终无法访问结论，补齐公开协议后的真实请求全部重验。

## 有界瞬断恢复

`port_support::request` 对负值宿主传输失败和 HTTP 信封中的正文读取 network_error 均最多重试一次（总计最多两次）。这是匿名只读调用；HTTP 4xx/429/5xx、取消和站内解析失败不重试。不提高权限，不从响应头取认证或分页信息，也不通过循环翻空结果页补救。
