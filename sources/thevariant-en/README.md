# The Variant

The Variant 摄影团队的公开月度 Cosplay 特辑，包含 LuminaLuxe、Foggy Knight 等扮演者的专题摄影。作品包含部分成熟服装和恐怖造型，包评级为 suggestive。

- 稳定 ID com.thevariant.en.koma
- [原站历期特辑](https://www.the-variant.com/previous-spotlights/)

## 移植前的源码对照

Keiyoushi 固定快照 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 未找到对应扩展。按官网月度特辑的公共 HTML 移植。

| 行为 | 原站与宿主适配 |
| --- | --- |
| 发现与目录 | 原站桌面目录的封面网格按顺序与透明链接层一一对应。catalog 当两层行数一致时投影公开链接和真实封面，跳过空链接与首页链接。get_manga_list 使用 args.page.cursor 每页返回 12 项。 |
| 搜索与筛选 | 原站目录以月份标记各期。search 按月份、年份和链接中的扮演者标识匹配，兼容旧搜索请求的年份；不为搜索一次请求数十个详情。 |
| 详情 | get_manga 使用原站 Open Graph 专题名称、封面和正文可见图注。 |
| 章节与页表 | 每个原站专题为一章。get_pages 按页面中的单图、灯箱滑块和照片网格顺序采集图页。同一照片在不同布局重复时按 Pixieset 资源标识去重，排除独立标识图和截屏。 |
| 图片 | get_image_request 只接受站点所属 Pixieset 媒体目录。选择原站 srcset 实际提供的最大分辨率；不猜没有公布的原始文件。 |
| 登录与设置 | 只收录站内公开历期特辑，外置 Con Photos 客户私有图集在范围外。无登录、设置或付费操作。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。
