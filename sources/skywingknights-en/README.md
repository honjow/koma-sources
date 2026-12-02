# SkywingKnights Photography

从华盛顿地区同好集体出镜，到漫展上为一个角色量身拍摄的肖像，既有热闹的同作合影，也有带剧情感的单人画面。 [原站资料](https://www.skywingknights.com/galleries/photography-gallery/)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

图标与官方原件见 [素材记录](ASSET_SOURCES.md)。书源版本 `0.1.0`，最低宿主版本 `1.5.5`。当前入口只读官网公开 Cosplay 摄影，场刊与服装可能有较多露肤，按 `suggestive`／`nsfw=false` 标记。

## 移植前的源码对照

核对 [Keiyoushi extensions-source 固定版本](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的 5,561 个 Kotlin 与 Gradle Kotlin 文件，站点域名、品牌和协议入口均未匹配。以官方匿名 HTML 及其图片链接为协议依据，未声明其他阅读器的源 ID 映射。

| 行为 | 官网请求与结果 | Koma 接口及处理 |
| --- | --- | --- |
| 发现与翻页 | 摄影总目录首个 HTML 窗口中带有 Cosplay Photography 官方分类的卡片。HTML 摄影页当前 40 部；站方全部摄影分类与插件 Ajax 批次不在收录范围。 | `get_listings` 只声明目录。 `get_manga_list` 读取 `args.page.cursor`，每页 8 项，末页和越界页游标为空。 |
| 搜索与排序 | 官网目录标题和目录可用文案提供待筛选字段。 | search 匹配目录标题后按原站顺序分页，空结果终止。 |
| 详情与封面 | 目录 `data-src` 与详情 Open Graph 图片均校验为同一站点的 `wp-content/uploads/` 原生图片。详情标题优先读取 Yoast 面包屑。Otakon 2026 合集的 Open Graph 标题沿用 2025，面包屑与公开卡片同为 2026。 | `get_manga`。封面为可直取的实际图片 URL，字段缺失回退为 `kind: none`。 |
| 目录与阅读 | `/dt_gallery/<slug>/` 的 `.photoSlider > figure > a` 原图，稳定去重并保留官网顺序。Otakon 2026 的同一相册保留 734 张原图。 | `get_chapters` 每相册一章。 `get_pages` 一次读取相册页的完整图片目录，`get_image_request` 校验并返回真实原图地址。 |
| 登录与设置 | 这些目录、相册和图片均可匿名读取。 | 不声明账号、设置或单独首页。 |
