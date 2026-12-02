# Stand Still. Stay Silent

Minna Sundberg 的北欧末世冒险。作者在连载中说明以青少年及以上为读者，现行作者站另提示不适合儿童或对恐怖内容敏感的读者。书源范围是两个已完结的公开冒险正篇。 [原站](https://www.sssscomic.com/) [作者读者说明](https://www.sssscomic.com/comic.php?page=717) [现行内容提示](https://www.hummingfluff.com/)

## 移植前的源码对照

核对 Keiyoushi 固定树 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，未见本作独立扩展。以作者两部分的公开档案为上游。宿主逐页调用对照 Wave 53 的 Monster Pulse 与现行 ABI。

| 行为 | 作者站 | Koma 调用和实现 |
| --- | --- | --- |
| 目录、详情、搜索 | 作者将两部冒险归为同一部漫画。 | 一个作品目录，直接展示首幅题图。按作品名、作者和简介搜索，旧搜索请求仍可指定完结状态。 |
| 章节 | `?id=archive` 中两部分各有标题与编号页面。 | `get_chapters` 按冒险一、二依次读取，章节身份由冒险序号和该章首个官方页号组成。顺逆序只改变显示，跨冒险保留作者顺序。 |
| 页表 | 每章的 `.archivediv` 包含实际页链接。 | `get_pages` 读取一次目录以定位章节，返回真实链接和页身份。 |
| 正文 | 冒险一、二分别使用 `comic.php` 和 `comic2.php`。 | `get_image_request` 按页读 `img.comicnormal`，限定对应本站图目录。 |
| 权限与其他内容 | 作者站另有画廊、角色与留言。 | 范围限定公开漫画正篇。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

列表与搜索第 2 页起结束。章节设置只读 `settings.chapterOrder_ssss`。真机可搜 Nordic 或 Minna Sundberg，核对第一部最后一页与第二部第一页，以及章节倒序显示后的续读。
