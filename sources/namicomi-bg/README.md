# NamiComi

保加利亚语目录适合想找反乌托邦漫画的读者，从财团掌控的城市到少年组织反抗，能看到独立创作者译介的不同世界。

文案核对依据为按章节语言查询的 [NamiComi 目录](https://api.namicomi.com/title/search?availableTranslatedLanguages%5B%5D=bg&hasAvailableChapters=true)，取样 `retrodiction`、`the-blue-rebel`、`the-eternal-rebellion`。

## 移植前的源码对照

固定参考：Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 [src/all/namicomi](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/all/namicomi)。已读取 build.gradle.kts、入口及 Filters/DTO，Mihon 算法核对同提交 ExtensionPlugin.kt 的 `computeSourceId`：MD5(UTF-8 `namicomi/bg/1`)，前八字节大端后与 Long.MAX_VALUE 相与，得到 `7871287213449294583`。build.gradle versionCode 是扩展版本而非 source versionId，不混用。

| 行为 | 固定上游 | 本源 |
|---|---|---|
| 身份/语言 | Factory `bg`，name NamiComi，默认 versionId=1 | 独立 bg 身份、前缀与设置；主页 `/bg` |
| 热门/最新 | `/title/search` order[views]/order[publishedAt] desc，limit/offset | `browse` 同排序和完整 meta.total；当前 safe 可免费阅读目录较小，hasMore 为 false 时不制造第二页 |
| 搜索/筛选 | title、语言、状态、排序、类型及内容级别 | 固定 safe 与 `hasAvailableChapters=true`；保留真实状态与5种排序双向，与关键词一起传 API。主动不开放 mature/restricted、完整内容警告标签和账号筛选 |
| 详情 | 目标语言 -> 英语 -> 首个值，组织作者、标签、封面 | `localized` / `project`；bg->en->首个值；拒绝非 safe 详情 |
| 目录 | `/chapter?titleId=...&translatedLanguages[]=bg` limit200/offset；gating/check | `chapters` 读取完整目录并对每个 ID 检查匿名权限；默认隐藏锁定；设置只读取 `settings.showLockedChapters_bg` |
| 阅读 | `/images/chapter/{id}?newQualities=true` | `reader` 同接口，先核验父作品 safe 漫画类型、章节归属与 bg 语言，再 gating；完整一次页表；默认采用原站 medium 标准尺寸，避免超大原图；具体像素随章节而异；high/source/low 可选且 ID 不变 |
| 图像/设置 | uploads CDN、图像质量与锁话偏好 | HTTPS `uploads.namicomi.com`，独立 imageQuality_bg 与 showLockedChapters_bg；不使用 host::get_setting |
| 账号/评论 | 上游有会员、动态标签与章节评论 | 本源无账号，不声明未移植评论或账号能力 |

前缀 `namicomi:bg:` / `namicomich:bg:{work}:{chapter}` / 页 ID `{chapterId}:{index+1}` 互相隔离。仅声明验证过的 Mihon 作品裸 ID 映射；章节导入没有同页序保证时不声明 samePageOrder。

## Koma 调用链与边界

宿主将 `args.page.cursor`、`args.filters` 和 `settings` 放进版本 1 请求。`runtime.rs` 校验请求并导出 API，`protocol.rs` 消费各项参数，`port_support.rs` 仅处理状态码、`bodyText` 与 HTML 描述符；不读取响应头，不导入 `get_setting`。`get_listings` 的 `supportsFilters` 为 false。筛选项为 `scope: search`，`get_filters` 返回 `useSearchForFilters: false`。有关键词时按原规则与筛选取交集，榜单沿用原排序。

`get_pages` 从单次原站阅读文档/图片 API 取得完整有序页表，不在阅读器入场前逐页扫描。`get_image_request` 仅解析当前图片描述并校验 HTTPS 域，返回本站 Referer。设置只读请求 JSON。无登录、付费、DRM 绕过；公开图像不需要随包还原处理器。

图标的原件、制作依据与实际尺寸见 ASSET_SOURCES.md。最终包导入检查、5 语 UI、最终 WASM 联网和图片解码证据保留于 `dist/wave-39/evidence/`；未操作设备，国内真机直连、App 列表图标呈现与离线下载需由后续真机 QA 验证。

## 已核对的调用位置

开发宿主 `tools/koma-source-dev/src/host.rs::run_operation` 将 get_listings/get_manga_list/search/get_filters/get_settings/get_manga/get_chapters/get_pages/get_image_request 映射到同名 `koma_source_*` 导出，补入 operation 后交给包内 WASM。源内 `runtime.rs::run_*` → `source_protocol::request` → `protocol.rs` 处理；分组选章由 `sdk/src/chapters.rs::GroupedChapters` 生成。`sdk/src/source_protocol.rs::feature` 消费 hostFeatures，`runtime.rs::search_filters` 消费协商结果；locale 由 `sdk/src/runtime.rs::Context` 与 `localization::Catalog` 消费。实测原样传入 `args.page.cursor`、`args.filters`、`settings`，未依赖开发宿主添加任何生产白名单外导入。
