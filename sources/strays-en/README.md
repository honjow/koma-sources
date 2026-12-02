# Strays

Samantha Whitten 与 Stacey Pefferkorn 的已完结奇幻漫画。狼族孤女 Meela 与佣兵 Feral 在 Meoley 相识并追查各自的往事。收录官网三卷、十五章和尾声，作者同步发布的 Tapas 版本在公开社区漫画目录。 [作者介绍](https://www.straysonline.com/about/) [官方归档](https://www.straysonline.com/chapters/archives/) [作者的 Tapas 版本](https://tapas.io/series/strays/info)

## 移植前的源码对照

Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无本站独立扩展。对照 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt) 的原站目录和逐条正文分工。本作实际使用 WordPress Toocheke 的归档卡片和公开 REST API。

| Koma 操作 | 原站请求与源码映射 |
| --- | --- |
| 目录、详情、搜索和筛选 | 单作，第一卷封面直链。按标题、作者、人物检索，兼容旧请求的完结状态，第二页终止。 |
| 章节 | `chapters` 按 `.chapter-thumbnail` 顺序联结公开章节分类，稳定使用分类 ID，保留三张卷首及尾声。设置 `chapterOrder_strays` 可倒序显示。 |
| 页表 | `reader` 用该章的分类查询 `/wp-json/wp/v2/comic`，按发布日期正序投影所有原图。第 XV 章跳过答疑与售书公告，尾声保留图像化的作者收尾页。 |
| 图片 | `image_request` 校验第一方上传路径，返回原始直链及公开请求头。相对地址以作者官网补全。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

可搜 `Meela` 或 `Samantha Whitten`。检查第 V 章到第二卷卷首再到第 VI 章的过渡，第 XV 章到尾声，以及尾声第 11 页。源无需账号。
