# 最前線コミックス

星海社最前线的漫画区把奈须蘑菇的《空之境界》《月之珊瑚》化成画面，也收录围绕青春与推理展开的不同篇幅故事。 [原站资料](https://sai-zen-sen.jp/sitemap.html)

本源对接「最前线」漫画区的六部作品。ツイ4 是独立栏目，有单独的书源。

Koma 直接打开各栏目。`get_filters` 中的筛选项使用 `scope: "search"`，随关键词提交。

版本0.1.2，language=ja，nsfw=false / contentRating=safe，minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，实际读取build.gradle.kts、对应Kotlin与ExtensionPlugin计算规则；原件与SHA保存在dist/wave-43/evidence/upstream。本源代码位于src/protocol.rs；复用既有port_support只读，不修改任何已发布源。第一方HTML是当前请求/权限边界的最终依据。

| 行为 | 参考/原站真实规则 | Koma消费与停止条件 |
| --- | --- | --- |
| 目录/范围 | 固定快照无专属 Sai-Zen-Sen 源；同站 Twi4 已移植，本源不重复 | 官方 /comics/ 中 WORKS 明确六作，排除小说、Twi4、4PAGES、站外店；catalogue()，每页3项，有限目录 |
| 搜索/筛选 | 官方六作目录含作品名/作者 | browse 本地关键词与 site/title/author 排序交集；过滤在分页前完成；非 search 忽略默认筛选；不把原站展示顺序冒充热门/更新榜 |
| 详情 | 官方 /comics/SLUG/ 的 #synopsis / #authors | details；作者/封面/简介可选，缺封面 kind:none；未知状态和标签不虚构 |
| 章节 | 原页实际 /works/comics/SLUG/NUMBER/01.html 可点击链接 | chapter_rows 优先真实可见章节标题，不把“第一回を読む”等按钮alt当标题；缺标题仍用编号保留链接。去重、按数值从旧至新；失效/刊登終了无链接不收录，不猜测隐藏章URL |
| 正文 | 官方新版Bibi原图；旧版漫画由纵向原图条带组成 | reader 先核实公开章节，再一个HTML提取对应01.res/下真实img原序；过滤00.res介绍/广告。不预扫逐页HTML，不猜原图文件名，不把原生条带误当加密瓦片 |
| 旧版显示 | 原页面以多个784×272原生条带连续纵排，非拼图加扰 | 每张原生条带是一个有序阅读条目，保留全部像素与顺序；不声称已合成为纸页，适合连续翻阅。新版保留原生整页 |
| 身份/设置 | 无独立 Mihon sourceId，不臆造哈希 | Koma szs:SLUG / szs-ch:SLUG/NUMBER；chapterOrder_saizensen来自请求settings；五语UI与description同目录投影 |

## 宿主调用链与强契约

SOURCE_INFO/metadata → get_listings/get_filters/get_settings → get_manga_list(args.listingId,args.page.cursor) / search(args.query,args.filters,args.page.cursor) → get_manga → get_chapters → get_pages → get_image_request。全部菜单、设置、错误及安装描述由同份metadata投影zh-Hans/zh-Hant/en/ja/ko；正文与章名保持原站语言。

runtime.rs中的list_out在items为空时强制next=None。排序随关键词提交，漫画目录仍用站方顺序。所有设置只读输入JSON；没有get_setting、响应headers、认证/JS旁路依赖。HTTP network_error至多重试一次，403/权限错误不绕过。稳定身份必需，可选封面/作者/标签缺失不令整页失败。

真实普通漫画图无需wasm_image_v1，不新增拼图或图片处理器。get_image_request只给同站HTTPS公开图片附Referer与非AVIF Accept。不依赖代理/特殊UA；本地主机物理en0无代理验证不代表所有运营商或真实设备网络已验收。

素材URL、原生尺寸、原件/输出SHA、处理与实物审图见ASSET_SOURCES.md及wave43_pkg_icons_review.png；本轮不操作设备，App列表呈现交后续真机QA。最终ZIP内WASM全接口/全目录与空结果/缺封面边界、原图解码证据见dist/wave-43/verification.json及wave43_sol_report.md。
