# PHD Comics

导师会议、实验室咖啡和永远写不完的论文，被画成研究生一看就懂的吐槽短漫，连拖延都能成为科研生活的笑料。 [原站资料](https://phdcomics.com/about.php)

**v0.1.2 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

Jorge Cham 的《Piled Higher and Deeper》用短篇描绘研究生的校园与实验室生活。收录作者[官网日期归档](https://phdcomics.com/comics/archive_list.php)的公开条目。归档目前止于 2018 年底，首页的后续活动、推荐或链接未纳入。

## 移植前的源码对照

在 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 完整树中未找到独立扩展。以官网日期归档和 [原刊单篇](https://phdcomics.com/comics/archive.php?comicid=1) 为协议依据。

| 行为 | 上游与 Koma 路径 |
| --- | --- |
| 单作品目录 | `get_manga_list` 提供完整作品入口，使用第一篇原刊作为真实封面。`search` 匹配作品名称、作者和简介；官网未注明当前连载状态，原样表示为未注明 |
| 章节 | `get_chapters` 从归档日期归并成年份，年份为稳定 ID，同年保留官网表格顺序。`settings.chapterOrder_phd` 只控制章节展示方向，目录阅读顺序保留 |
| 页表 | `get_pages` 单次读取日期归档，收录实际存在的 `comicid` 地址，保留同年排序，不根据编号猜测或预扫正文 |
| 正文 | `get_image_request` 单页解析 `img#comic`，同站的 `og:image` 为兼容回退；旧 HTML 的 HTTP 和 www 链接转换为已经实测的第一方 HTTPS 正常入口。保留原图的格式，匿名浏览，无账户或解密 |

官网品牌原件和处理记录见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
