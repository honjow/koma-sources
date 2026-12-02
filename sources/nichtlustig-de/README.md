# NICHTLUSTIG

约沙·绍尔自 2000 年起发表的德语独立漫画系列。作者站的公开漫画主图按单篇收录，一篇对应一部作品和一章。[作者官网](https://joscha.com/nichtlustig/)

## 移植前的源码对照

调研以 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c`、Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 排重，两个固定版本均无本站专用扩展。列表依据作者站脚本 `loadCartoons` 及其请求的公开 JSON，详情依据同一索引链接指向的漫画页。宿主请求及返回形状对照 [Koma 源运行时 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md) 与 [宿主章节入口](../../../Koma/entry/src/main/ets/model/SourceChapterListResolver.ets)。[原站脚本](https://joscha.com/data/js/nichtlustig.js?1761568839) · [原站归档 JSON](https://joscha.com/get_cartoons_list.php)

| 宿主操作 | 书源实现 |
| --- | --- |
| `get_listings`、`get_manga_list` | “全部漫画”保留原站响应顺序，按 `args.page.cursor` 每页取 24 个合格条目。 |
| `search` | `args.query` 去除首尾空格后忽略大小写，匹配原站标签的空格边界或标题子串。 |
| `get_manga`、`get_chapters`、`get_pages` | 作品 ID 为官网 slug，章节 ID 为 `strip:<slug>`。三个入口共用同一公开归档范围，详情核对标题及 `img.current` 与归档主图。 |

归档没有官方年龄分级。按已核查的主题词排除明显边界条目，且仅收录有效图片文件名的公开主图。保留内容中的黑色幽默按 `suggestive` 标记，`nsfw` 为 `false`。附页、账号、设置及筛选均无入口。
