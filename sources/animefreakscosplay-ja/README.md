# アニメフリークス コスプレ

从池袋万圣节到日本动画展，跟着动漫媒体的镜头看现场角色扮装，也能读到扮演者对假发、妆容和道具的讲究。 [原站资料](https://times.abema.tv/anime/cosplay)

漫展造型整体分级为 suggestive。

Koma 的栏目直接打开图集，`get_filters` 返回空筛选。

## 移植前的源码对照

排查基线 `82dc04d4b2f2683de45a2792ea8b07954fd27db0`。以 [官方 Cosplay 专栏](https://times.abema.tv/anime/cosplay) 和其 [公开相册](https://times.abema.tv/articles/photo/10290892) 对照。

| 操作 | 原站实现和 Koma 映射 |
| --- | --- |
| `get_listings` / `get_manga_list` | 原站专题只有按时间排列的档案。页码来自 `args.page.cursor`，继续条件为该栏目自身的下一页链接。 |
| `search` / `get_filters` | 官网搜索为跨频道外置服务。本源在专题前五页内查找标题。无第二维筛选。 |
| `get_home` | 专题入口是单一目录，与该站跨频道首页分开，因此直接显示原站目录。 |
| `get_manga` / `get_chapters` | 原文路径中的数字 ID 对应同 ID 的公开照片页。一篇报道是一个图集章节。 |
| `get_pages` / `get_image_request` | 读照片页发布的 `window.GALLERY.photos`，按完整图库顺序使用 `imgx2` 高清图，缺失时使用该项的 `imgx1`。 |

不引入跨频道文章、站点账号或播放器。
