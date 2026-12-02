# コロナEX

## 移植前的源码对照

固定参照 Keiyoushi 的 [CoronaEx.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/ja/coronaex/src/eu/kanade/tachiyomi/extension/ja/coronaex/CoronaEx.kt)、[Dto.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/ja/coronaex/src/eu/kanade/tachiyomi/extension/ja/coronaex/Dto.kt)、[Filters.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/ja/coronaex/src/eu/kanade/tachiyomi/extension/ja/coronaex/Filters.kt) 和 [ImageInterceptor.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/ja/coronaex/src/eu/kanade/tachiyomi/extension/ja/coronaex/ImageInterceptor.kt)。

| 原站/上游 | Koma 调用与实现 |
| --- | --- |
| 按假名升序 24 条、按最新话日期降序 12 条 | BrowseViewModel 调用两个列表，`browse` 用响应 `next_cursor` 生成下一页，收到 `args.page.cursor` 后原样交给 `after_than`。 |
| `/search/comics` 优先处理非空关键词，空词走 `/comics` 的 Genre | `get_filters` 提供搜索作用域的 23 个上游 Genre，另加「全部」作为 Koma 清空默认。关键词分支忽略 Genre，空词未选类型时返回完整目录。普通栏目保持独立，以免出现无效筛选入口。 |
| `/comics/{id}` 提供简介、版权、作者分工和标签 | 详情使用作品 ID 实时读取，假名及其他标题走 Koma 的别名字段。作品卡给出站方封面。 |
| `/episodes` 按章序降序，每批 100 条 | `get_chapters` 跟随站方游标并提供 Koma 的阅读顺序。只请求并接收 `free_viewing`，空目录返回本地化提示。上游的订阅选项、登录和刷新令牌不属于本源的匿名公开范围。 |
| `begin_reading` 返回每页带签名的地址和 `drm_hash` | `get_pages` 独立核对免费状态和页身份。ReaderPageSourceAdapter 将页 ID 与原 URL 传给 `get_image_request`；源校验并展开 4×4 字节排列，向 `wasm_image_v1` 提交 JSON 像素配置。封面走普通 GET。 |
| 每块按 8 像素对齐的区域计算，右侧和底部余边原位复制 | 随包处理器逐行读取 RGBA 并输出完整行。Koma 负责标准图片输出和缓存，避免额外的有损 JPEG 编码。 |

公开 API 使用固定上游声明的客户端环境头。目录与阅读都不传账号信息。签名 URL 保持原样，重新获取页表可刷新签名。
