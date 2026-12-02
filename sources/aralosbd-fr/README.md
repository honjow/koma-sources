# AralosBD

法国独立作者的漫画和海外作品的法语译本在这里相遇。喜欢全彩奇幻、赛博朋克或竖屏条漫，都能找到免费、无广告的作品。

Wave 8 首选 BDplus 的首页和目录语料在匿名请求时均返回 Cloudflare 403，按指定顺序采用了 AralosBD。上游固定为 [Keiyoushi AralosBD](https://github.com/keiyoushi/extensions-source/tree/c09b174459c037c62292e4e7a929a0cd59430bc4/src/fr/aralosbd)，宿主契约见 [Koma 运行 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md)。

| 行为 | 上游及原站 | Koma 路径 |
| --- | --- | --- |
| 热门及最新 | `AralosBD.kt` 的 `/manga/search` 分别按 `allviews` 和 `id` 倒序，过滤站点 ID 3。 | `get_manga_list` → `catalog`。由 `args.page.cursor` 转站点零基页号，使用 `page_count` 停止。最新指新上架作品。 |
| 题材及搜索 | 官网高级搜索使用原站标签，扩展使用 `text:`。 | `get_manga_list → catalog` 新增五个 `tag:*` 栏目，沿用官网高级搜索的独立标签条件。`search` 继续把 `text:` 与用户选择的标签组合进同一查询串，URL 编码前拒绝站点查询分隔符。 |
| 详情及目录 | `/manga/api?get=manga` 和 `get=chapters`。只采用 `chapter_released=1`。 | `detail` 和 typed `run_get_chapters` 使用数字 ID 和网站目录原序。章号 `2.5.1` 等文字保留在标题。简介解码实体，保留宿主能渲染的原站 Markdown。 |
| 阅读 | `get=pages&chapter=` 的 `links` 提供原尺寸图。 | `get_pages` → `pages`，按原数组顺序发 HTTPS 地址。 |
| 首页、设置与登录 | 扩展没有独立首页、源设置或登录流程。 | 公共匿名请求及既有错误合同。 |

五语覆盖包展示资料、栏目、源自编筛选标签及用户可见错误。

本次版本 0.1.1 的简介参考[站点资料](https://aralosbd.fr/)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。
