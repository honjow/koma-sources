# COMICポラリス

フレックスコミックス旗下 COMIC ポラリス，连载《同居人はひざ、時々、頭のうえ。》《おじさんはカワイイものがお好き。》等细腻日常漫画。本源仅收录「きらポ」门户中的ポラリス品牌及其公开章节，不含其他品牌。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。原件保留在 `dist/wave-41/evidence/upstream/`。精确计算键 `kiraboshi/ja/2`，按 ExtensionPlugin.kt：站名小写 / 原语言码 / versionId，MD5 前 8 字节大端并 `& Long.MAX_VALUE`，sourceId **7760875295931980663**。

固定快照中的 `src/ja/comicmeteor` 已是 Kiraboshi（name=Kiraboshi、lang=ja、versionId=2、baseUrl=https://kirapo.jp），旧 comic-polaris.jp / comic-meteor.jp 均已跳到新版门户。此源明确仅收 **COMICポラリス** 品牌，出版社为フレックスコミックス；不创建门户全品牌 mixed 源。Mihon ID 对应门户，work 映射只接受 /polaris/titles/，其他品牌不进入本源。

| 行为 | 上游/原站 | 本源消费 |
| --- | --- | --- |
| 目录/真实分页 | /titles?label=polaris + more_titles_button read_at → /api/title-list | `browse` 最多两次请求合并有限目录、去重，只收 /polaris/titles/；本地每20项分页，page2与page1不重复。目录名如实显示作品目录，不冒称原站人气榜 |
| 更新 | 上游 supportsLatest=false；新版 /polaris 的日期分组更新 | 本源接入该真实有限更新集合；有词范围过滤仅在这个集合内执行；没有虚构无限页或独立人气排序 |
| 搜索/交集 | /search?word=q，必要时同词 /api/title-list | 词检索后强制品牌边界；range / order 与词求交集。无结果必终止，不回退到全站 |
| 详情 | main h2、authors、#plot + div、div.pt-5 a.button-gray | `details` 完整简介/作者/标签；站方未明示出版状态时保留 unknown |
| 封面 | 网站卡片 AVIF，同时每个作品 meta og:image 提供官方 JPEG | 列表封面是本作品 #koma-cover 定位符；get_image_request 按需仅请求当前作品文档并返回 OGP JPEG，详情直接用此 JPEG。不会批量预抓全部详情，不会传 AVIF 给 App，不用通用站标/假图替代封面 |
| 完整目录 | .episode-item（含 hidden-episode）已经包含完整当前公开目录 | `chapters` 包含隐藏折叠话；只收真实 /pt/polaris/{slug}/{episode}/viewer，未公开无URL不伪造章；readingOrder 恒为旧到新，显示可逆序 |
| 页表 | SpeedBinb PtImg / #content [data-ptimg] | get_pages 一次 reader HTML 返回完整页定位符，**不请求逐页 JSON**；get_image_request 按需读取当前一份 ptimg JSON，再返回同目录 JPEG + wasm_image_v1 配置。拒绝其他资源/品牌/多图 atlas |
| 还原 | PtImgDescrambler：i:x,y+w,h>dx,dy 公开矩形 | 随包 `koma_polaris_ptimg_processor`，验证坐标与完整覆盖，逐扫描行整宽顺序写出；memory≤128 pages。严格生产宿主与独立 Pillow crop/paste 逐像素对照 |

品牌范围是合规边界，不能为了增加目录把其他 label 拼入。当前 portal sourceId 的 Mihon work 路径只映射本品牌；上游章节数字 ID 与 memo 中的品牌/作品合并成稳定 `polaris-ch:{slug}:{episode}`，不声称其他品牌或缺少作品信息的旧章可自动映射。官方 Apple Touch Icon 为新版 Kiraboshi Portal 正式标识，来源说明如实记录。

## Koma 调用链与生产边界

`get_listings → get_manga_list(args.listingId,args.page.cursor)` 与 `get_filters → search(args.query,args.filters,args.page.cursor)` 分离；所有榜单 supportsFilters=false，筛选 scope=search，仅协商 `source_filter_search_without_query_v1` 后输出 useSearchForFilters=true。空结果强制终止游标，禁止宿主空页自动连翻。设置只从请求 `settings` 读取，不使用 get_setting。HTTP 只读状态和 bodyText，不依赖响应 headers。失败沿原协议错误码返回，瞬时网络错误最多一次重试。

交付运行的是最终 `.koma` 解出的 source.wasm，检查 koma_host imports 生产白名单。全套双 Referer 实图、像素参考、官方原件/包内图标审阅与保护快照在 `dist/wave-41/evidence/`；这不代表 App 真机验收，本次不操作设备。
