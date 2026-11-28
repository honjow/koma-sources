# Flame Comics

英语图像漫画目录，代表作《Omniscient Reader’s Viewpoint》。排除纯小说和成人题材标记，不把站内公告当作漫画章节。

## 移植前的源码对照

固定上游 [Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/flamecomics)。实际核对 `FlameComics.kt`、DTO、筛选及 `build.gradle.kts`，对照 SDK 导出与调用者；具体原件保存在本波 evidence/upstream 中。

| 项目 | 上游 / 官网 | 本源 |
|---|---|---|
| 身份 | Flame Comics，en，https://flamecomics.xyz | com.flamecomics.koma，en，0.1.0 |
| Mihon | build.gradle 明确固定 sourceId 8531542650987673943 | 原值写入 identity，不用重算值覆盖显式 ID |
| 目录 | Next.js browse series，popularityRank | 同一 SSR `__NEXT_DATA__`，人气排序后每页 20 项 |
| 最新 | latest allSeries 原站顺序 | 保留更新目录顺序，不受搜索默认筛选覆盖 |
| 搜索 / 筛选 | 完整目录的标题与状态/题材 | 使用当前 categories 字段，题材与状态和关键词取交集 |
| 详情 | series 的 author/status/description/categories | 完整作者、状态、清晰简介、标签 |
| 章节 | series chapters、notice、token、chapter | 排除公告，保留小数与整数话数，ID=seriesId/token |
| 图片 | chapter.images 的数字键及 release_date | 按数字而非字典顺序排序，CDN 原图，不混入 gallery |

上游数据路由依赖 build ID；本源从公开 SSR 文档提取相同 pageProps，避免失效 build ID 缓存。目录分类字段为 categories，详情题材字段为 tags；分别按实网结构读取并保留作品类型。作品与章节 Mihon URL 分别为 `/series/<id>`、`/series/<id>/<token>`，图片保持同序。

## 页表与图片预载

`get_pages` 仅校验作品元数据并请求指定章节的一份 SSR 文档，读取其中完整有序页表；不会下载图片、逐页请求或扫描下一章。`get_image_request` 校验该 CDN HTTPS 原图地址并附 Referer。进入短章和长章请求数相同。

## Koma 调用链与运行边界

`koma_source_exports!` → 本源 `runtime.rs` → `protocol.rs`；SDK 接管本地化 `info`、分组章节、HTTP 与 HTML。`port_support.rs` 是仓内已验证公共协议工具的本源副本，未更改既有共享模块或已上线书源。所有网络判断仅使用 HTTP 状态与正文，不读取响应头。生产最低版本为 1.5.5。

热门/目录与最新栏目均禁用浏览筛选；搜索负责关键词与筛选的交集。`get_filters` 根据 `source_filter_search_without_query_v1` 协商无关键词提交，筛选项作用域为 `search`，元数据同时声明 `useSearchForFilters`。五语名称、简介、栏目、筛选、章节与错误使用同一元数据目录，零参数 `SOURCE_INFO` 为英文基准。

官方图标保持原生尺寸和官方配色，不从低清 favicon 放大，不删除品牌中的白色。见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。真实最终包 WASM 联调、图片及素材复审记录位于 `dist/wave-35/verification.json` 和仓库根 `wave35_sol_report.md`；设备验收另行进行。
