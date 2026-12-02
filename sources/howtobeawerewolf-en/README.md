# How to Be a Werewolf

从小藏着狼人身份的玛拉雅在自家咖啡店遇见同类，终于有人陪她面对满月。小镇奇幻写的是如何重新学会信任。 [原站资料](https://www.howtobeawerewolf.com/about)

## 移植前的源码对照

Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无本站独立扩展。参照 Hiveworks 的 ComicControl 目录和正文分工。本站归档已为每个故事章提供专属 `.cc-pagerow` 列表，Koma 保持组内的原始顺序。 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)

| 宿主操作 | 源端映射 |
| --- | --- |
| 目录、详情、搜索与筛选 | 单部作品，取官网第 14 章扉页直链。标题、作者或人物可用于搜索，单作品不显示状态筛选，仍识别旧状态参数，第二页终止。 |
| 章节 | `chapters` 按原始章分组依次返回正文和番外。`chapterOrder_howtobeawerewolf` 只改变显示方向。 |
| 页表 | `reader` 只用一次归档请求定位所选故事章。排除首页预告组和已确认的筹款、延期公告，保留正篇结束页与番外。 |
| 图片 | `image_request` 只访问指定的原站正文页，从 `#cc-comicbody img#cc-comic` 取图片。 |

可搜 `Malaya` 或 `Elias`。建议检查第 13 章末到 Side Story 1，再到第 14 章首。连读时归档页仅提供定位，宿主按需解析每张原图。
