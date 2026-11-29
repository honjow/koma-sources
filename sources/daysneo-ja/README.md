# DAYS NEO

DAYS NEO 连接创作者与杂志编辑，公开投稿包含《（わたく）しごとではございますが…》《ウェザーリポート》。

## 移植前的源码对照

固定参考：Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 [src/ja/daysneo](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/ja/daysneo)。已读取 build.gradle.kts、入口及 Filters/DTO，Mihon 算法核对同提交 ExtensionPlugin.kt 的 `computeSourceId`：MD5(UTF-8 `days neo/ja/1`)，前八字节大端后与 Long.MAX_VALUE 相与，得到 `4655533104466661727`。build.gradle versionCode 是扩展版本而非 source versionId，不混用。

| 行为 | 固定上游 | 本源 |
|---|---|---|
| 热门/最新 | `/sp/ranking/all/` / `new/`，`page_num`，`li.last a` | `browse` 同路由、正文分页，广告无作品链接跳过 |
| 搜索/筛选 | `free_word`, `status`, `genre_id`, `theme_id[]`；空词空条件选 ranking | 同参数、18 项分类、19 个标签、六榜；主题 AND；原站 free_word 会覆盖其他筛选；仅状态+关键词时保留关键词请求，在结果卡片本地过滤状态；题材/标签+关键词时只检查当前筛选页，空交集即结束分页；排名在关键词或其他条件非空时不生效 |
| 详情 | `div.inner.top` 的标题、作者、简介和标签 | `details`；原站只在卡片展示连载状态，详情未知不臆测 |
| 章节 | `strong a[href*=/episode/]`；无链接为编辑限定 | `chapters`；完整公开链接、去重和原顺序反转，不暴露编辑限定话 |
| 阅读 | script `#page_` 序号和 URL，或纵读 `img.lazy` | `reader` 同序号排序与去重，不扫逐页 HTML |
| 设置/账号 | 无 | 空设置，不发起登录 |

Mihon 作品 ID 是裸 32 位 work hash；本源相同。章节为 `work/episode`。上游网站地址变体 `/sp/works/` 和 `/works/` 均由本源页面解析处理；元数据按上游实际保存的裸 work ID 和 work/episode 章节 ID 声明映射，而非仅按网页展示路径推测。

## Koma 调用链与边界

宿主将 `args.page.cursor`、`args.filters` 和 `settings` 放进版本 1 请求。`runtime.rs` 校验请求并导出 API，`protocol.rs` 消费各项参数，`port_support.rs` 仅处理状态码、`bodyText` 与 HTML 描述符；不读取响应头，不导入 `get_setting`。`get_listings` 的 `supportsFilters` 为 false。筛选项 `scope: search`，协商 `source_filter_search_without_query_v1` 后返回 `useSearchForFilters: true`。关键词与筛选取交集，榜单忽略搜索筛选默认值。

`get_pages` 从单次原站阅读文档/图片 API 取得完整有序页表，不在阅读器入场前逐页扫描。`get_image_request` 仅解析当前图片描述并校验 HTTPS 域，返回本站 Referer。设置只读请求 JSON。无登录、付费、DRM 绕过；公开图像不需要随包还原处理器。

图标的原件、制作依据与实际尺寸见 ASSET_SOURCES.md。最终包导入检查、5 语 UI、最终 WASM 联网和图片解码证据保留于 `dist/wave-39/evidence/`；未操作设备，国内真机直连、App 列表图标呈现与离线下载需由后续真机 QA 验证。

## 已核对的调用位置

开发宿主 `tools/koma-source-dev/src/host.rs::run_operation` 将 get_listings/get_manga_list/search/get_filters/get_settings/get_manga/get_chapters/get_pages/get_image_request 映射到同名 `koma_source_*` 导出，补入 operation 后交给包内 WASM。源内 `runtime.rs::run_*` → `source_protocol::request` → `protocol.rs` 处理；分组选章由 `sdk/src/chapters.rs::GroupedChapters` 生成。`sdk/src/source_protocol.rs::feature` 消费 hostFeatures，`runtime.rs::search_filters` 消费协商结果；locale 由 `sdk/src/runtime.rs::Context` 与 `localization::Catalog` 消费。实测原样传入 `args.page.cursor`、`args.filters`、`settings`，未依赖开发宿主添加任何生产白名单外导入。

章节顺序适配：官网正文目录从第1话递增，上游为 Mihon 反转输出。保留最新话优先的列表顺序，但 Koma readingOrder 按最早话=0 递增，避免将 Mihon 的显示倒序误用作下一话导航顺序。

## 103 真机 QA：关键词与筛选分页适配

`free_word` 存在时原站忽略状态条件，但检索结果卡片具有 `連載中` / `完結済み`。因此，`query` 非空且 `genre`、`themes` 均为空时，请求原站关键词分页，在源内按卡片状态取交集并去重；ranking 与原站一致不参与关键词搜索。不能改从全站状态榜单搜索关键词，否则首屏空交集会触发宿主 `items=[] && hasMore` 连续排空数十页，阻塞同一源 worker。

关键词与题材/标签同时存在时，卡片无法验证题材/标签，继续读取该条件的当前分页，再按卡片文本取关键词交集。每次调用最多检查一个原站文档，不内部扫描下一页；若交集为空，一律返回 `hasMore=false`、`nextCursor=null`。这意味着不会为了寻找稀疏命中继续穿过空页，后续更深页的命中可能不展示；这是防止正式宿主空页自动翻页卡死的明确边界。无词筛选仍使用原站条件分页，无筛选关键词仍使用原站关键词分页，热门/最新与阅读链不变。
