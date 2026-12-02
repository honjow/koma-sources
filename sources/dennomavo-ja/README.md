# 電脳マヴォ

竹熊健太郎主编的日本免费独立漫画，包含连载及短篇。上游标注为混合内容，本包按 suggestive 分级，显式带原站年龄提示的目录或回目不纳入正常浏览。

| 功能 | Keiyoushi 和 Koma 对照 |
| --- | --- |
| 目录 | 上游以 all-list.php 做默认列表。Koma 将原站作品目录，每周排行和首页实际更新划为三栏。目录按 12 条做本地分页。 |
| 更新、排行与首页 | 上游未实现最新。Koma 从站点最新更新区和今週のトップ10取顺序，通过同一漫画素材目录映射回作品 ID，按作品去重。映射有歧义就跳过。两区在首页保留独立 ID 和非空 items。 |
| 搜索 | 上游与 Koma 均用 search.php 的 keywords 参数。Koma 仅回传原站归类为作品的结果，作品和作者均可检索。无主分类筛选。 |
| 详情及章节 | 采用原站 title.php?title=ID 路径。保留作者、简介和章节标题，章节按从早到晚输出。 |
| 页表 | viewer.php?id=ID 中读 div.page img.img-responsive，前两页用 src，后续优先 data-original，按 DOM 页序交付。 |

上游参考 [DennoMavo.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/ja/dennomavo/src/eu/kanade/tachiyomi/extension/ja/dennomavo/DennoMavo.kt)。Koma 使用公开封面直链、具有稳定作品 ID 的列表和类型化章节输出。
