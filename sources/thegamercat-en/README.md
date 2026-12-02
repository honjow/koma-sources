# The GaMERCaT

Samantha Whitten 的游戏日常条漫，主角是戴红头巾的黑猫和它的伙伴。作者站说明连载休刊，保留公开条漫目录。收录作者官网公开漫画文章，包含开篇、旧版未加分类标签的条漫和休刊插图。 [作者介绍](https://thegamercat.com/about/) [官方条漫入口](https://thegamercat.com/) [作者的 Tapas 版本](https://tapas.io/series/thegamercat/info)

## 移植前的源码对照

Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无本站独立扩展。对照 [Hiveworks.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt) 的目录与读图分工，本作使用 Toocheke 注册的 WordPress 公开漫画文章类型。

| Koma 操作 | 原站请求与源码映射 |
| --- | --- |
| 目录、详情、搜索和筛选 | 单作，使用作者官方的群像直链。按标题、作者、角色检索并兼容旧请求的休刊状态，第二页终止。 |
| 章节 | `chapters` 对 `/wp-json/wp/v2/comic` 按发布日期使用 100 条偏移分页，一并读取 `content.rendered`。保留未加入 Comics 分类的三个旧条目。可用的单张原图以 `thegamercat-img:<文章 ID>:<上传相对路径>` 随章表返回。零图、多图或路径不能编码时仍使用 `thegamercat-chapter:<文章 ID>`。设置 `chapterOrder_thegamercat` 改变显示方向。 |
| 页表 | `reader` 从单图章 ID 校验并还原官网图链，直接返回页表。旧章 ID 与多图条目使用单篇 REST 公开正文，按原图顺序返回。两种入口沿用相同的页 ID。 |
| 图片 | `image_request` 校验官网上传地址，返回公开 HTTPS 原图。媒体、产品推广与普通新闻文章不进入条漫目录。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

可搜 `Glitch` 或 `GaMERCaT`。检查首篇 `Who Needs Cake…`、曾缺分类的 `Smokin’`、`Pokemon Avenue`、`Linked In`，以及最新一篇 `Press X to Start` 的图像。书源无需账号。

真机曾在第 100 篇 `Making a Splash` 翻入第 101 篇 `LET’S EAT!!!` 时，因预载期间连续请求 WordPress 动态正文而超时。当前单图章的取页与预载无需 HTTP，图片仍从官网上传目录读取。复测跨章时同时核对旧 ID `thegamercat-chapter:826` 的读取兼容性。
