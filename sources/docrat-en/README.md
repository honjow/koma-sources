# Doc Rat

澳大利亚医生漫画家 Jenner 从 2006 年起连载的动物诊所故事。鼠医生 Ben、护士与病人之间既有医疗双关和日常笑话，也有围绕朋友、家庭与互助展开的连续剧情。

0.1.0 / en / nsfw=false / safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 完整非截断源码树（evidence/upstream）。未见本站专属扩展；对照Hiveworks.kt/Filters.kt的目录→单页HTML→图片及可读范围分支，不冒认整个聚合源Mihon ID，不编造identity.mihon。实际请求以本站第一方页面/API为准。

宿主输入经source_protocol::request严格解析，分页消费args.page.cursor，筛选消费args.filters，设置仅从settings读取，不导入get_setting。无词筛选由source_filter_search_without_query_v1协商，scope=search且listings supportsFilters=false；列表不受默认搜索筛选影响。空items统一next=None；封面/作者/标签缺失不让整页失败，cover退回kind:none。新章导出使用SDKtyped chapter macro及GroupedChapters，position取实际目录索引，不猜编号/日期。

| 行为 | 第一方/参考契约 | Koma入口/源内消费 |
| --- | --- | --- |
| 范围 | 官方webcomic1漫画，排除news博客及商店 | rows只取article.webcomic1，使用实际comic链接，不取文章插图/广告 |
| 归档/最新 | /archive/page/N真实按升序固定，忽略order=DESC参数 | browse首屏读真实末页链接，再倒序取对应页/页内条目，最多2个请求；nextCursor保存已核实的页数边界，后续仅请求当前页一次（如2/176），刷新首屏重新发现新增页。不能靠传参假装已排序 |
| 关键词/交集 | /?s=q&post_type=webcomic1；/collection/2006|2026/?s=q已实证交集 | browse同时传真实taxonomy路径与s，空词年份也有效；有词负交集空页终止，不遍历全站找命中 |
| 详情 | reader article.webcomic1的标题/年份/附言；Creator公开署名Jenner | project未知说明用官网故事简介+原标题，作者不混入WordPress管理员Wolf |
| 章节 | 每个日报条目是一个公开漫画单话 | chapters单条position0，原出版时间只作展示，不拿日期推导阅读序 |
| 页图/封面 | 单reader .webcomic-image img为正文，.post-image为真实列表缩略图 | reader只请求当前页一次，排除新闻/捐款/导航图；有真实缩略图时可走公开快路；缺缩略图的条目使用reader#koma-cover且不带headers，由get_image_request只解析该页；详情已加载正文时直接复用真实图作为封面，仍无图则kind:none |

作品前缀`dr:`，章节前缀`dr-page:`，ID来自真实post或章节路径，不能和旧源混用。无账号、付费解锁、验证码通道或图片处理器；不依赖响应headers，不返回未知MIME body引用。HTTPS首方图路径和文件类型需通过白名单。

每次网络错误最多重试一次，HTTP拒绝不盲重放；官网范围/布局变化时返回结构化错误，不猜图址。素材原件与加工链见ASSET_SOURCES.md；官方原件、工作稿及最终包浅深底审图本地执行，App呈现由用户后续真机QA，本轮不操作设备。

实测索引：`dist/wave-46/verification.json`，完整对照报告`wave46_sol_report.md`。
