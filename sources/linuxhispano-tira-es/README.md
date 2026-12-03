# Tira de Linux Hispano

- **zh-Hans** Linux、开源硬件和程序员的日常麻烦，在丹尼尔·加西亚笔下常常几格就有一个包袱。从 2004 年的导读到 2026 年的告别篇《EOF》，共收录 1,144 则。
- **zh-Hant** Linux、開源硬體和程式設計師的日常麻煩，在丹尼爾・加西亞筆下往往幾格就能抖出一個笑點。從 2004 年的導讀到 2026 年的告別篇《EOF》，共收錄 1,144 則。
- **en** Daniel García finds punchlines in Linux, open hardware and the everyday frustrations of programming. There are 1,144 strips and entries, from the 2004 introduction to the 2026 farewell, “EOF.”
- **ja** Linuxやオープンハードウェア、プログラマーのちょっとした苦労を、ダニエル・ガルシアが数コマで笑いに変える。2004年の導入編から2026年の最終話「EOF」まで、全1,144本。
- **ko** 다니엘 가르시아는 리눅스와 오픈 하드웨어, 프로그래머가 일상에서 맞닥뜨리는 골칫거리를 몇 컷 만화로 풀어낸다. 2004년의 소개 편부터 2026년의 마지막 편 〈EOF〉까지 총 1,144편을 담았다.

作品链接保留 Linux Hispano 的栏目介绍。浏览、章名搜索和图片地址均来自 Daniel García 的静态全档。

## 移植前的源码对照

以 [作者的 Sphinx 全档](https://tira.danigm.net/) 为准。作者的 [搜索索引](https://tira.danigm.net/searchindex.js) 只覆盖部分条目，实测遗漏《Agua》和《EOF》。[Linux Hispano 作品介绍](https://www.linuxhispano.net/tiralh/) 保留为作品来源链接，[完结篇](https://www.linuxhispano.net/2026/09/10/eof/) 说明周更随此话结束。

| 原站行为 | Koma 调用与源内处理 |
| --- | --- |
| `all/0000-…html` 到 `all/1143-EOF.html` 构成完整目录 | `get_listings` 和 `get_manga_list` 展示一个合集，`get_manga` 返回作者和官方作品链接。 |
| Sphinx 首页按作者编号列出全部话次 | `get_chapters` 将目录按 0000 到 1143 排列，用编号作为章节身份。遇到缺号或截断的索引时报告解析失败。 |
| Sphinx 搜索索引有规模上限 | `search` 读取同一份完整 HTML，匹配编号、标题或 slug，优先精确命中。在合集卡片的副标题显示匹配话次。 |
| 正文在 Sphinx 主内容区，以相对路径引用 PNG | `get_pages` 按当前作者索引定位单话后读取正文。原图保留文件名大小写，`get_image_request` 补上作者全档的 Referer、桌面 UA 和图像 Accept。 |
| 作者全档公开可用，主站只有部分话次 | 阅读全程使用作者档案。源没有登录、筛选及设置项。 |

通用入口见 [author_comic_archive.rs](../author_comic_archive.rs)，目录和图片处理见 [runtime.rs](src/runtime.rs) 与 [provider.rs](src/provider.rs)。
