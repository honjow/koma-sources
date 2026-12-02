# Bird and Moon

博物学家罗斯玛丽·莫斯科把鸭子的求偶舞、鸽子怎样用嗉囊乳喂雏鸟等怪知识，画成笑过以后还记得住的自然漫画。 [原站资料](https://rosemarymosco.com/comics/bird-and-moon/all)

Koma 直接打开各栏目。`get_filters` 中的筛选项使用 `scope: "search"`，随关键词提交。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 未见独立站源。参考 Hiveworks 的公开目录、本地搜索和单篇阅读模型，实际使用作者迁移后的 `rosemarymosco.com` 同站目录与阅读 HTML。旧 `birdandmoon.com` 跳转到同一目录身份，纳入去重。

| 行为 | Koma 路径及边界 |
| --- | --- |
| 浏览与筛选 | `get_manga_list` 以 `/comics/bird-and-moon/all` 原始顺序和反序分别表示最新与归档。空词与带词搜索共享 `args.filters.order`，`args.page.cursor` 每页 18 条 |
| 封面 | 列表直接提供官方 HTML 中的首方 `/_next/image` 缩略图及公开请求头。仅允许作者指定的存储桶漫画路径作为图片参数 |
| 详情与阅读 | 每个短篇一部一章，从作品标题和官方正文 DOM 读出全部图片。原站正文范围排除网页推广、社交图标和邮件订阅图。无需账户或脚本执行 |

原件与成品见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
