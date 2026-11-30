# Daughter of the Lilies

Meg Syverud 创作、Jessica “Yoko” Weaver 参与上色的奇幻漫画，讲述蒙面法师 Thistle 加入猎魔人小队的故事。作者标注为 Young Adult / PG-13，正在休刊。收录官网两部正篇与第一部尾声，保留原站内容告知页。 [作者分级与简介](https://www.daughterofthelilies.com/about/) [官网归档](https://www.daughterofthelilies.com/chapter/book-i-a-girl-with-no-face/)

## 移植前的源码对照

Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无本站独立扩展。参考 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt) 的单作者漫画处理方向，本站实际使用 WordPress Toocheke 的章归档与正文选择器。

| Koma 操作 | 原站请求与源码映射 |
| --- | --- |
| 目录、详情、搜索和筛选 | 单作目录返回官方第一部扉页直链。按标题、人物或作者检索，状态可叠加空词或关键词搜索，第二页终止。 |
| 章节 | `chapters` 按 `#chapters-nav` 原站顺序返回两部正篇、章首和尾声。客作、读者附录及推广归档排除。设置 `chapterOrder_daughterofthelilies` 的升降序只改变显示。 |
| 页表 | `reader` 跟随当前章的 `comics_paged`，保留编者指定的顺序与同号不同篇。进入阅读器只取该章的归档页面。 |
| 图片 | `image_request` 按页 ID 限定文章 URL，从正文默认语言的 `#spliced-comic` 取第一方原图。列表已知的真图封面直接交给宿主。 |

可搜 `Thistle` 或 `Meg Syverud`，叠加暂停更新筛选。阅读重点是第 5 章 `504-2` 与 `504c` 的官网顺序、第二个归档页，以及第 12 章的 `1200c`。REST 的发布时间排序会颠倒第 5 章这两个条目。源未开启账号、评论、会话或宿主授权能力。
