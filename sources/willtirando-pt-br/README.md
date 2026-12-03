# WillTirando

WillTirando 是巴西漫画家 Willian Leite 发表葡萄牙语条漫的网站。连载包括以 Anésia 为主角的《Dona Anésia》、以日常生活为题材的《Viva Intensamente!》，以及以猫为主角的《Astolfo: Um gato num mundo cão》。

## 移植前的源码对照

固定的 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 和 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c` 均无本源。有限作品卡参照 Keiyoushi 的 SandraAndWoo，续批与独立宿主实例间的恢复参照本仓 Sarah Burrini。实际分类、图像与章序来自 WillTirando 的官方 WordPress 接口及网页。 [参考源码](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/all/sandraandwoo/src/eu/kanade/tachiyomi/extension/all/sandraandwoo/SandraAndWoo.kt) · [Sarah Burrini 对照](../sarahburrini-de/README.md) · [官方分类 API](https://www.willtirando.com.br/wp-json/wp/v2/categories?slug=anesia,viva-intensamente,astolfo)

| 行为 | 官网与 Koma 调用 | 本源实现 |
| --- | --- | --- |
| 浏览、搜索、详情 | `BrowseViewModel` 通过栏目或查询进入，详情传入 `args.mangaId`。 | 固定三部作品，按标题做 Unicode 大小写与重音归一化。封面为官网分类缩略图。作品集单页，无筛选、独立首页、登录或设置。 |
| 章节 | `SourceChapterListResolver` 传入 `args.page.cursor` 与批量上限，读取 `data.page.nextCursor`。 | `work_category` 将 Dona Anésia、Viva Intensamente!、Astolfo 映射到分类 11、15、12。`archive_page` 按日期升序读公开 REST，每上游页 100 条，正文无需预取。以官网配置的当地时间冻结 `before`。游标包含作品、冻结秒数、上游页码与原始页内偏移，短页结束。确认目录已消费到完整上游页末时，额外的 WP `rest_post_invalid_page_number` 才算结束。 |
| 排除项 | 分类也收录采访和产品公告，部分带商品图片。 | `omit_post` 排除已核实正文无漫画的 5525、9949、10346、10447、11136、11326。原始位置用于跨批恢复。附带商品宣传的漫画保留画稿，包括用 Catarse 链接包裹画稿的正文。HTTP 失败仍返回错误。 |
| 阅读 | `SourceChapterPageHydrator` 仅保证章 ID。官网 `?p=<id>` 跳到原文章，`article` 的 ID 和分类标记确认身份。 | 章 ID 为 `chapter:<work>:<post-id>`，跨分类也有各自身份。阅读从 `article .entry-content img[src]` 按 DOM 顺序取图，过滤有证据的商品图。评论头像和视频 iframe 不在页表中。 |
| 历史图片 | 早期文章有站根 `/imagens/`、Google 历史图床和旧 `ww2` 上传地址。 | `image_url` 将 HTTP 转为 HTTPS，保留 Google 图床原路径与转义。确认有 TLS 问题的 `ww2.willtirando.com.br/wp-content/uploads/` 映射至现站同路径。封面和同域图可用浏览器 UA，Google 图直接匿名访问。 |

[作者介绍](https://www.willtirando.com.br/quem-e-esse-will/) · [采访反例](https://www.willtirando.com.br/will-leite-e-dona-anesia-no-programa-metropolis-tv-cultura/) · [画稿与宣传共存的样本](https://www.willtirando.com.br/a-critica-da-sogra/)
