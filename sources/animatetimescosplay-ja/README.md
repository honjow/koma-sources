# アニメイトタイムズ コスプレ

[Animate Times 的 Cosplay 栏目](https://www.animatetimes.com/cosplay/)收录 Ultra acosta! 活动现场和ゲマコス摄影专访。公开文章含泳装等摄影服装，分级为 suggestive。

## 移植前的源码对照

Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的扩展目录没有 Animate Times 项。对照官网栏目、采访正文及官网照片列表。

| 行为 | 官网与 Koma 对照 |
|---|---|
| 目录 | `/cosplay/?p=1` 是可分页的官网列表。由 `args.page.cursor` 传递官方页码，使用栏目列表图，按下一页箭头决定是否继续。 |
| 搜索 | 官网 `/search/` 仅输出 Google CSE 脚本。源在 Cosplay 栏目最近 5 个官方目录页按标题检索，避免混入全站新闻。空词且默认筛选仍按正常官方分页浏览。 |
| 排序 | `filters.order` 缺省及 `""` 采用原站顺序；请求倒序时在同一个 5 页范围内反转结果。 |
| 详情 | 识别数字文章 ID，详情确认官网 Cosplay 标签 id 1395，读取原标题、摘要和首方 OGP 封面。 |
| 章节和页图 | 一个有图的文章对应一个相册。官网同文图集上的照片链接含原始文章页号和照片编号，按它们升序还原。源只使用文章自己列出的首方照片，避免将侧栏的其他文章作为相册页。 |
| 首页与设置 | 使用可分页目录，`get_home` 返回 `unsupported`。没有账号或设置。 |
