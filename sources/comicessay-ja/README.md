# コミックエッセイ劇場

KADOKAWA 的官方生活漫画平台，含《かみさまキツネとサラリーマン4》《父と暮らす 90歳の父と始めるふたり暮らし》等公开连载。当前官网约 737 部作品；仅提供真实漫画连载，不收书店商品、新闻、成人题材或相关宣传图。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 源目录未发现该独立官网的对应扩展（检索结果见 `dist/wave-40/evidence/firstparty-upstream-search.json`）。本源按 KADOKAWA 一方 HTML 实现，不虚构 Mihon sourceId。官网原始列表、分类、搜索、两部作品详情/目录/阅读响应均保留在本波 evidence 中。

| 行为 | 官网实际合同 | Koma 消费位置 |
|---|---|---|
| 作品目录 | `/comics/`、`/comics/page/{n}/`；`.section-col__main .thum-list__item` | `browse` 使用 img.alt 作为作品名（卡片文字是最新话标题，不能错当作品名）。栏目明确称“作品目录”，不伪造人气排行 |
| 近一周更新 | 卡片实际 YYYY.MM.DD 更新日 | `latest` 明确展示最近七个日本日历日的更新；和完整目录范围不同，遇到时间窗口外卡片终止游标，不把两个相同列表包装成不同排名 |
| 分类 | 官网 16 个真实 `/comics/{slug}/` 主题 | `GENRES` 完整五语标签；`filters.genre` 原样选择实际路由 |
| 无词筛选 | 分类 × 近七天/不限时间 | 单次分类 HTML 请求；从卡片实际更新日过滤，不扫描后续空页 |
| 关键词 | `/search/?keyword=q`，结果混合漫画作品信息、书店、新闻与章节命中 | 只收 `/episode/{id}/` 作品信息卡；按官网 `/search/keyword/{q}/page/{n}/` 分页，首次无作品信息即停止，不将书店或章节冒作作品/续翻空页 |
| 关键词 + 分类/时间窗 | 分类页卡片没有完整类别关联索引；CMS 分类模板忽略 keyword；全站混合搜索卡无统一更新日 | 只在本次分类/作品目录页匹配作品标题与实际更新日，至多一次 HTTP；即使无命中也结束游标。不丢弃分类、不全站扫几十页；此组合不是全目录全文检索 |
| 详情 | `/episode/{id}/` 的 `.episode-info__title/__synopsis/__author--item` 与官方大封面 | `details` 输出真实作者/简介/封面。原站不提供统一出版状态或逐作品题材字段时保留 unknown/空标签，不编造 |
| 章节 | `.episode-list__item--link` 指向 `/read/{work}/entry-{id}.html` | `chapters` 使用稳定 `essay-ch:{work}:{entry}`；官方目录页游标和件数决定 canonical readingOrder，最早章=0；显示顺逆序不反转阅读身份 |
| 正文 | 阅读 HTML 一次包含 `.episode-comic__image img[src]` 全部正文 | `reader` 只取该容器，过滤 ABJ 标识、广告、推荐封面；一次获取完整页表，无逐页预扫 |
| 图片 | 官网 `/archives/` 下的 HTTPS JPEG/PNG | `get_image_request` 精确主机/路径验证与原站 Referer；不依赖响应 headers，不需要还原处理器 |

## 宿主与权限边界

榜单 `supportsFilters=false`，筛选统一走 `search`；协商 `source_filter_search_without_query_v1` 后返回 `useSearchForFilters=true`，每项 `scope=search`。空结果统一在本源私有 `port_support::items` 关闭续页，避免正式宿主自动空页翻页卡死。

设置只读取请求 JSON `settings.chapterOrder_essay`，无 `host::get_setting`。只读时间使用生产白名单 `unix_time_ms` 并按 JST 处理日期。HTTP 只消费状态码与正文，网络/正文读取瞬断最多重试一次，4xx/429/5xx 不重试，不提升权限。

## 素材与验收

官方 180×180 Apple Touch Icon 原件无放大、无裁切、无加蒙版，证据见 `ASSET_SOURCES.md`。包内图标、两部作品封面和各六张最终正文图在 `wave40_pkg_icons_review.png` / `wave40_sample_images_review.png` 中审阅。真实 WASM、直连/代理对照、无响应 headers、页序与图像 SHA-256 证据见 `dist/wave-40/verification.json`。未操作设备，实际 App 书源列表呈现与各运营商线路仍留待授权真机 QA。
