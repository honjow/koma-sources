# WWSチャンネル

日本のファッション、アイドル、Cosplay、イベントを扱う公開写真記事。写真・水着記事を含むため、分級は `suggestive`。

## 移植前的源码对照

以 `d8e136126b969adff1b60b15ee48aced5ee9e3d0` 查重。按官网公开 HTML、WordPress REST 和图片查看器对照实现。

| 操作 | 原站入口及对应行为 |
| --- | --- |
| `get_listings` / `get_manga_list` | 最新内容及官网导航、首页栏目和 Cosplay 分类。排行是站内侧栏，无单独的稳定排行目录。REST `posts` 按发布日期降序，`categories` 取自本站 `categories` 接口。10 条窗口加 1 条前瞻判断末页，空页终止。 |
| `search` / `get_filters` | REST `search` 与 `categories` 原生相交。旧的关键词搜索请求仍可附带分类，空词回到最新内容。分类浏览继续使用顶层栏目。 |
| `get_home` | 官网编辑的 PICK UP 轮播独立为精选板块。 |
| `get_manga` / `get_chapters` | 公开正文页 `/{category}/{id}.html?view=more` 提供标题、主图、说明和新闻分类标签。每篇图集为一个章节。 |
| `get_pages` / `get_image_request` | 正文链接的图片附件视图提供完整且有序的图片清单。没有相册的文章使用正文主图，图片直接访问站方 WordPress 和其明确发布的 CDN。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

带视频的报道仍可能有站方附带的公开相册。适配器只提供相册或正文图片，不播放视频。

原站写真分类当前没有公开条目。该目录未作为空栏目加入，已有的公开写真仍随所属栏目展示。

旧档 `cosplayer/118090.html` 的主图和官网缩略图均返回 404，已排除该图集。其它归档按站方提供的图片地址读取。
