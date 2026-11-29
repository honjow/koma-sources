# COMIC熱帯

光文社的官方漫画平台，连载《そばギャルとおじさん》《こいしとこさめの旅チャンネル》等原创作品，兼有饮食、旅行与日常题材。收录出版社当前公开的免费章节。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。原件保留在 `dist/wave-41/evidence/upstream/`。精确计算键 `comic nettai/ja/1`，按 ExtensionPlugin.kt：站名小写 / 原语言码 / versionId，MD5 前 8 字节大端并 `& Long.MAX_VALUE`，sourceId **1398057210066455013**。

对应 `src/ja/comicnettai/ComicNettai.kt` / `build.gradle.kts`，上游 name=Comic Nettai、lang=ja、baseUrl=https://www.comicnettai.com、versionId=1，ContentWarning.SAFE。出版社为光文社。

| 行为 | 上游/原站 | 本源消费 |
| --- | --- | --- |
| 目录/分页 | GET /series?page=n；.full--comic__item，真实 next 锚点 | `browse` / runtime pg；名称为作品目录，不伪称人气榜 |
| 更新 | 上游 supportsLatest=false；官网首页按实际日期列出 comic__link | 本源独立接入首页“近期更新”，只收公开首页更新作品；有限列表，末尾无游标 |
| 搜索 | /search?q=query&page=n | 保留服务端词检索；range=recent 时仅搜索该首页更新集合，order=title 明确为本页排序 |
| 详情 | .detail--title / detail--discription / detail__author__item / detail-catch__img | `details` 取原始字段。无可靠状态/题材则 unknown/空，不从通用导航编造 |
| 完整目录 | .detail--product__item + 真实 next；thumb /book_contents/{product} | `catalogue` 按真实分页合并去重，最多64页并支持取消；只收当前有公开 viewer cid 的话；到期无 reader 不冒称可读 |
| 身份/顺序 | Mihon work=/book/{book}；chapter=缩略图 product ID | work `nettai:{book}`、chapter `nettai-ch:{book}:{product}`；cid 不作章节 ID，读取时从官网重新定位。readingOrder 恒为旧到新；显示可逆序 |
| 页表 | /api/viewer/c?cid=官网当前值 → 返回 CDN 目录 → configuration_pack.json | `reader` 只取得章节文档、一次配置；复用经验证的 Publus pack/filename 算法，不逐页扫图。仅原站当前公开授权；非200授权返回 chapter_locked |
| 图像 | lib/publus 配置的 DummyWidth、keys 公开拼块参数 | get_pages 返回图址+公开配置片段，get_image_request 只取指定图描述并协商 wasm_image_v1；复用 `koma_bookwalker_publus_processor`，旧处理器逐字节不改 |

`src/publus_pack.rs` 是既有 BookWalker 公开 Publus 协议文件的本源副本，保留其固定上游 8947c372cd87f546a0b80cb0e4b0a5a8add5ef88 的 Apache 署名；与本次固定 8d597e1 的 Publus.kt 对照。Mihon 作品路径映射已声明；上游章仅存 product，不含所属 book，当前宿主身份规则不足以无损复原此二元章 ID，因此不伪造 Mihon chapter 映射。书架与下载使用稳定本源章节身份。

## Koma 调用链与生产边界

`get_listings → get_manga_list(args.listingId,args.page.cursor)` 与 `get_filters → search(args.query,args.filters,args.page.cursor)` 分离；所有榜单 supportsFilters=false，筛选 scope=search，仅协商 `source_filter_search_without_query_v1` 后输出 useSearchForFilters=true。空结果强制终止游标，禁止宿主空页自动连翻。设置只从请求 `settings` 读取，不使用 get_setting。HTTP 只读状态和 bodyText，不依赖响应 headers。失败沿原协议错误码返回，瞬时网络错误最多一次重试。

交付运行的是最终 `.koma` 解出的 source.wasm，检查 koma_host imports 生产白名单。全套双 Referer 实图、像素参考、官方原件/包内图标审阅与保护快照在 `dist/wave-41/evidence/`；这不代表 App 真机验收，本次不操作设备。
