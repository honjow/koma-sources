# COMICポルタ

日本东出版社的漫画站，让巨蛾成为家里的伙伴，让妖怪和人类做邻居。奇幻从这些有点怪又温暖的日常里长出来。 [原站资料](https://comic-porta.com/)

分级为 `safe`。

## 移植前的源码对照

基线 `82dc04d4b2f2683de45a2792ea8b07954fd27db0`。来源行为以 [原站首页](https://comic-porta.com/)、[作品目录](https://comic-porta.com/series/) 和站方发布的公开阅读器为准。矩形拼图协议参照固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 SpeedBinb PtImgDescrambler 与仓内 `comicpolaris-ja` 对生产 ABI 的实现。

| 操作 | 入口和 Koma 映射 |
| --- | --- |
| `get_home` | 读取站方分别编排的作品精选和更新列表。 |
| `get_listings` / `get_manga_list` | 更新清单、作品目录分别保留原站结构与顺序。网站的「もっとみる」展开 HTML 中已有卡片，适配器按 10 条切片，游标不返回空续页。 |
| `search` / `get_filters` | 使用站方的 `?s=`，过滤到《作品列表》。空词回到更新目录，浏览没有重叠筛选。 |
| `get_manga` / `get_chapters` | 作品页提供标题、作者、简介及免费入口。去重并按原站目录顺序返回；明确结束和第三方购买入口不收录。 |
| `get_pages` / `get_image_request` | 进入阅读器前只取真实页标识。收到单页请求才读取该页 ptimg JSON 和媒体路径。按 `source_required_image_decode_wasm_v1` 协商使用现有的逐行整宽处理器。 |
