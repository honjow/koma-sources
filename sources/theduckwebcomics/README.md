# The Duck Webcomics（全年龄漫画）

The Duck 的原创网络漫画，本源只收录原站标为 Everyone 的作品，代表作是 Jorgear 的《Adam the Martian》。不开放 Mature/Adult 分级，也不把未评级内容默认为全年龄。

## 移植前的源码对照

固定 [Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 的 src/en/theduckwebcomics](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/theduckwebcomics)，实际读取 TheDuckWebcomics.kt、Filters.kt、build.gradle.kts，并核对 ExtensionPlugin.kt 的 Mihon 算法与 Koma SDK 导出/HTTP/HTML/分组章节/本地化调用者。

| 项目 | 上游/实际网站 | Koma 映射 |
|---|---|---|
| 身份 | The Duck Webcomics，en，https://www.theduckwebcomics.com | com.theduckwebcomics.koma，en，0.1.0，safe |
| Mihon | `the duck webcomics/en/1` 的 MD5 前8字节按大端、清除符号位 | **5361143498571709507**；build 的 versionCode=6 不等于 source versionId |
| 默认目录 | /search/?page=N | 额外固定 rating=E，按原站目录顺序；显示“作品目录”，不伪造热度排名 |
| 最新 | last_update=today | “今日更新”，保留真实网站排序与分页 |
| 搜索 | search 与 page 参数 | 与全部筛选取交集，始终固定 Everyone |
| 筛选 | Type / Tone / Genre / Style / Update / Rating | 完整保留前5组各选项的实际值；Rating 固定 E，不能绕过 |
| 详情 | 上游详情仅搜索页可得 | 从 Everyone 搜索精确匹配作品 slug，读取作者、完整简介、分级标签与封面 |
| 状态 | 网站搜索未提供可靠的完结/连载字段 | 明确 unknown，不能把仍在线或更新时间冒充连载状态 |
| 章节 | page_dropdown 倒序，非“-”项开始新章 | 同上游分组，最新仍增长的章保持逐页条目，完整目录一次返回 |
| 页图 | 每页 .page-image | 当前页按需解析，HTTPS、同站 /media/，拒绝 AVIF/视频 |
| ID | /Work_slug/、/Work_slug/pageId/ | 去除首尾 / 后作为 work/chapter ID；metadata identity 映射 |

安全检查不只依赖传入筛选：结果卡片必须实际显示 Everyone，详情和阅读页入口再次验证 Everyone 目录归属；第三方图床或成人提示页拒绝读取。原站分级是收录边界，不声称每一张图已独立人工审核。图片不强制降级 HTTP，也不代替原图做格式伪装。

## 页表与图片预载

`get_pages` 用固定次数的目录验证与一个指定章节 HTML，直接从完整 page_dropdown 生成阅读页定位符。**不在入口请求每页 HTML 或图片，第一张也留到按需解析。** `get_image_request` 只验证作品归属并请求当前一页的 HTML，读取 `.page-image` 原图；不会请求其他页或下一章。兼容旧章含多页与最新单页条目。

`get_listings` 的 supportsFilters=false；搜索处理全部筛选条件和关键词。`get_filters` 协商 `source_filter_search_without_query_v1`，scope=search，metadata useSearchForFilters=true。只用 HTTP 状态和正文，不读响应 headers。五语名称/简介/栏目/筛选/错误齐全；设置为空，因为原上游无本源实现的额外设置。

## 素材与验证

见 [ASSET_SOURCES.md](ASSET_SOURCES.md)：官网原生186×140品牌图透明居中到186×186，不放大、不裁剪、不清除品牌白色。最终包内图标与官方原图实图对照，见根 wave35_pkg_icons_review.png。最终 WASM 实网、图片、懒解析及保护基线证据见 dist/wave-35/verification.json 与 wave35_sol_report.md。设备QA不在本轮授权范围内。
