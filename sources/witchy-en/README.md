# Witchy

Ariel Slamet Ries 的原创奇幻漫画。Hyalin 王国的魔力取决于头发长短，Nyneve 面临加入卫队或反抗的选择。仅收录作者官网的编号故事页。归档目前停留在第六章。 [作者简介](https://www.witchycomic.com/about) [官网归档](https://www.witchycomic.com/comic/archive)

## 移植前的源码对照

Keiyoushi 提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 Hiveworks 扩展含本作专用 `witchyChapterListParse`。上游从 `.cc-storyline-pagethumb a` 取编号条目，逐页寻找 `#cc-comicbody img`。Koma 以官网故事章分组并保留第 1 页，不为条目填造发布日期。 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)

| 宿主操作 | 源端映射 |
| --- | --- |
| 目录、详情、搜索与筛选 | 单部作品，首图是已核实的官网直链。按标题、作者和角色关键词搜索，兼容旧请求的暂停更新状态，空结果或第二页终止。 |
| 章节 | `chapters` 按归档的 `.cc-storyline-contain` 顺序收录编号章节。`chapterOrder_witchy` 只改变显示顺序。 |
| 页表 | `reader` 只读一次归档，从当章的缩略图组提取各页定位。保留官网的数字别名和 page-360-2。跳过客作、公告和插图条目。 |
| 图片 | `image_request` 绑定页 ID 和文章地址，从 `#cc-comicbody img#cc-comic` 提取站内原图。每次只处理指定页，封面可直连。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

可搜 `Nyneve` 或 `Hyalin`。建议检查第 1 章第 8 页到第 2 章第 1 页，及第 6 章末页 418。仅访问公开目录和图片。
