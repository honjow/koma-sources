# Litterbox Comics

切斯卡豪斯把养育两个男孩的趣事画成猫咪一家的生活，饭桌上的较劲和孩子自成一套的逻辑，几格就能让家长会心一笑。 [原站资料](https://www.litterboxcomics.com/) [原站资料1](https://publishing.andrewsmcmeel.com/book/parenting-is-weird/)

0.1.1 / en / nsfw=false / safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 完整非截断源码树（evidence/upstream）。未见本站专属扩展；对照Hiveworks.kt/Filters.kt的目录→单页HTML→图片及可读范围分支，不冒认整个聚合源Mihon ID，不编造identity.mihon。实际请求以本站第一方页面/API为准。

宿主输入经source_protocol::request严格解析，分页消费args.page.cursor，筛选消费args.filters，设置仅从settings读取，不导入get_setting。筛选项 scope=search，get_filters 返回 useSearchForFilters=false；栏目 supportsFilters=false，按原路由浏览。空items统一next=None；封面/作者/标签缺失不让整页失败，cover退回kind:none。新章导出使用SDKtyped chapter macro及GroupedChapters，position取实际目录索引，不猜编号/日期。

| 行为 | 第一方/参考契约 | Koma入口/源内消费 |
| --- | --- | --- |
| 范围/分类 | 官网主线category6；不收Bonus、商店或视频 | safe_post/project严格限制主线API作品 |
| 栏目/分页 | WP REST公开/posts，date asc/desc；21项作20+哨兵 | listings最新/归档；browse offset=(cursor-1)*20，不伪造热门，不读取响应总数头 |
| 搜索/筛选 | REST search+after/before+date sort可组合 | browse(search=true)；filters按实际最早/最新日期界定年份范围，不提供假题材筛选 |
| 详情 | 公开title/content/excerpt/author/term | project保留说明与真实标签、原日期；独立短篇标completed；缺作者用官网作者Chesca Hause |
| 章节/页表 | 一篇漫画一个章节，原API content一次包含全部图片 | chapters单条position0；reader仅取当前post一次，不预扫其他文章 |
| 图片/封面 | 内容img可能指向i0.wp.com的本站公开上传图 | normalize_image仅把明确代理的本站路径还原为公开第一方原图，非镜像；封面实际图片可带headers快路 |

作品前缀`lb:`，章节前缀`lb-page:`，ID来自真实post或章节路径，不能和旧源混用。无账号、付费解锁、验证码通道或图片处理器；不依赖响应headers，不返回未知MIME body引用。HTTPS首方图路径和文件类型需通过白名单。

每次网络错误最多重试一次，HTTP拒绝不盲重放；官网范围/布局变化时返回结构化错误，不猜图址。素材原件与加工链见ASSET_SOURCES.md；官方原件、工作稿及最终包浅深底审图本地执行，App呈现由用户后续真机QA，本轮不操作设备。

实测索引：`dist/wave-46/verification.json`，完整对照报告`wave46_sol_report.md`。

作者署名按官网Chesca及出版方[Andrews McMeel书目](https://publishing.andrewsmcmeel.com/book/parenting-is-weird/)核准为Chesca Hause，不猜扩展笔名。

主线中17238《New Style!》现场为纯文字公告，不是缺封面的漫画，本版仅将该固定ID从API列表及直接读取范围排除；一般缺展示字段仍保留条目。17174《Priorities》和32116《Claw Machine (remastered)》是官方GIF动画漫画，按原文件提供并用Pillow核验所有帧，不把GIF误当无图或改绘。
