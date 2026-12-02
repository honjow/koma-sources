# ジャンプルーキー！

集英社的读者投稿擂台，能先读到漫画新人的原创短篇和连载。投稿还可角逐《少年 Jump＋》独立连载资格。

文案核对依据为站点的公开页面，取样 [原站](https://rookie.shonenjump.com/)、[厂牌或栏目说明](https://www.shonenjump.com/p/sp/indies/)。

## 移植前的源码对照

固定参考：Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 [src/ja/jumprookie](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/ja/jumprookie)。已读取 build.gradle.kts、入口及 Filters/DTO，Mihon 算法核对同提交 ExtensionPlugin.kt 的 `computeSourceId`：MD5(UTF-8 `jump rookie!/ja/1`)，前八字节大端后与 Long.MAX_VALUE 相与，得到 `4194563020378281165`。build.gradle versionCode 是扩展版本而非 source versionId，不混用。

| 行为 | 固定上游 | 本源 |
|---|---|---|
| 热门 | API popular，下一游标只在 `Tky-Link-Rel-Next` 头 | **生产兼容适配**：网页 `/categories/general/popular` 的真实公开精选，诚实声明不分页；不声称可遍历全站热门，不依赖不可用响应头 |
| 最新 | `/categories/general/recent?page=N`，`.button-next` | `browse` 同路径，支持真实分页 |
| 搜索 | `/search?query=`，`#search-series`，非分页 | 同路径、去重；有词并选分类时根据命中作品真实详情分类取交集，上游原实现会忽略分类，本源明确补齐 |
| 空词分类 | API popular + `category`（1,2,3,4,6,7,8） | 原站该分类推荐首屏，不伪造下一页 |
| 详情/目录 | `.series-title`, `.user-name`, `.series-description`, `.series-category`, `#episode-list` | 同语义，公开目录完整；未声明的连载状态保留 unknown |
| 阅读 | `.js-page-image[src]` | 单文档完整有序页表，无加扰 |
| 设置/账号 | 无 | 空设置，不登录 |

作品 ID 为 `/series/{id}` 的 `{id}`，章节 ID `{work}/{episode}`，与上游路径保持一致；元数据同时声明 work/chapter 映射。

## Koma 调用链与边界

宿主将 `args.page.cursor`、`args.filters` 和 `settings` 放进版本 1 请求。`runtime.rs` 校验请求并导出 API，`protocol.rs` 消费各项参数，`port_support.rs` 仅处理状态码、`bodyText` 与 HTML 描述符；不读取响应头，不导入 `get_setting`。`get_listings` 的 `supportsFilters` 为 false。筛选项为 `scope: search`，`get_filters` 返回 `useSearchForFilters: false`。有关键词时按原规则与筛选取交集，榜单沿用原排序。

`get_pages` 从单次原站阅读文档/图片 API 取得完整有序页表，不在阅读器入场前逐页扫描。`get_image_request` 仅解析当前图片描述并校验 HTTPS 域，返回本站 Referer。设置只读请求 JSON。无登录、付费、DRM 绕过；公开图像不需要随包还原处理器。

图标的原件、制作依据与实际尺寸见 ASSET_SOURCES.md。最终包导入检查、5 语 UI、最终 WASM 联网和图片解码证据保留于 `dist/wave-39/evidence/`；未操作设备，国内真机直连、App 列表图标呈现与离线下载需由后续真机 QA 验证。

## 已核对的调用位置

开发宿主 `tools/koma-source-dev/src/host.rs::run_operation` 将 get_listings/get_manga_list/search/get_filters/get_settings/get_manga/get_chapters/get_pages/get_image_request 映射到同名 `koma_source_*` 导出，补入 operation 后交给包内 WASM。源内 `runtime.rs::run_*` → `source_protocol::request` → `protocol.rs` 处理；分组选章由 `sdk/src/chapters.rs::GroupedChapters` 生成。`sdk/src/source_protocol.rs::feature` 消费 hostFeatures，`runtime.rs::search_filters` 消费协商结果；locale 由 `sdk/src/runtime.rs::Context` 与 `localization::Catalog` 消费。实测原样传入 `args.page.cursor`、`args.filters`、`settings`，未依赖开发宿主添加任何生产白名单外导入。

章节顺序适配：官网正文目录从第1话递增，上游为 Mihon 反转输出。保留最新话优先的列表顺序，但 Koma readingOrder 按最早话=0 递增，避免将 Mihon 的显示倒序误用作下一话导航顺序。
