# Journey Upstream

Minna Sundberg 画的一群动物的彩色旅途，借它们的相遇和抉择讨论基督教信仰。作者建议青少年及以上阅读。书源读取作者官网已公开的连载批次。 [作者与分级](https://www.journeyupstreamcomic.com/) [Hummingfluff Studio](https://www.hummingfluff.com/)

## 移植前的源码对照

核对 Keiyoushi 固定树 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，未见独立扩展。以作者首页和公开阅读器为上游。宿主页表结构对照 Koma 的 `get_pages` 与本仓 Scurry 的整批正文投影。

| 行为 | 作者站 | Koma 调用和实现 |
| --- | --- | --- |
| 目录、详情、搜索 | 一部连载，首页作品插图和作者介绍。 | 作品目录与详情直接返回第一方插图。可按标题、作者或简介搜索并叠加连载状态，第二页结束。 |
| 章节 | 首页最新阅读链接指向 `comicreader.php/?postnum=N`，公开阅读器从 1 起编号。 | `get_chapters` 从最新公开入口读取上界，每个发布批次为一个章节。按原发布序列标记阅读位置，默认从头，可在设置中倒序。 |
| 正文 | 单批 HTML 的 `#comicContainerDiv img.comicPage` 提供全部原图。 | `get_pages` 一次取当前批次，`get_image_request` 校验和返回本站原图。 |
| 权限 | Substack 的预览是单独渠道。 | 收录首页连向的公开连载。 |

列表分页只消费 `args.page.cursor`，章节顺序只读 `settings.chapterOrder_ju`。真机可搜 Minna Sundberg 或 Journey，核对更新 1 的第 1、7 页与最新一批的页数。
