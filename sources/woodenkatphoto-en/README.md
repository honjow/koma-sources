# Wooden Kat Photo

[官方公开目录](https://www.woodenkatphoto.com/portfolio)。摄影者公开作品集，包含 FanExpo Canada、星球大战庆典日本站和角色肖像。

图标与官方原件见 [素材记录](ASSET_SOURCES.md)。书源版本 `0.1.1`，最低宿主版本 `1.5.5`。当前入口只读官网公开 Cosplay 摄影，场刊与服装可能有较多露肤，按 `suggestive`／`nsfw=false` 标记。

## 移植前的源码对照

核对 [Keiyoushi extensions-source 固定版本](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的 5,561 个 Kotlin 与 Gradle Kotlin 文件，站点域名、品牌和协议入口均未匹配。以官方匿名 HTML 及其图片链接为协议依据，未声明其他阅读器的源 ID 映射。

| 行为 | 官网请求与结果 | Koma 接口及处理 |
| --- | --- | --- |
| 发现与翻页 | Wix `/portfolio` 的公开作品集卡片，当前 8 部，保留摄影者排序，倒序选项用于从目录另一端浏览。 | `get_listings` 只声明目录。 `get_manga_list` 读取 `args.page.cursor`，每页 4 项，末页和越界页游标为空。 |
| 搜索与排序 | 官网目录标题和目录可用文案提供待筛选字段。 | `search` 按关键词查找并兼容旧请求的倒序参数。先筛选再切页，空结果终止分页。 |
| 详情与封面 | 目录与详情封面读取 SSR/OG 图片 ID，封面通过 Wix CDN 请求 384×512 内的 JPEG/PNG 缩略图。部分作品的 Open Graph 对象为匿名资源 ID，此时回退至首张真实照片。正文原图保留原生尺寸。 | `get_manga`。封面为可直取的实际图片 URL，字段缺失回退为 `kind: none`。 |
| 目录与阅读 | 每个 `/portfolio-collections/my-portfolio/<slug>` 内服务器实际发布的图格。用图片 ID 获取原始资产，跳过 1×1 preload 和展示专用 AVIF 转码，保留图格顺序。 | `get_chapters` 每相册一章。 `get_pages` 一次读取相册页的完整图片目录，`get_image_request` 校验并返回真实原图地址。 |
| 登录与设置 | 这些目录、相册和图片均可匿名读取。 | 不声明账号、设置或单独首页。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。
