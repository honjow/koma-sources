# Beetlebum

- **zh-Hans** 约翰内斯·克雷奇马尔从 2005 年起用数位板画日记，把生活里的尴尬、对技术玩具的着迷和带孩子逛漫画节的见闻画进格子里。翻开早年的单幅，也能读到近年的多页短篇。
- **zh-Hant** 約翰內斯・克雷奇馬爾從 2005 年起用繪圖板畫日記，把生活裡的尷尬、對科技玩具的著迷，以及帶孩子逛漫畫節的見聞畫成一格格故事。從早年的單幅到近年的多頁短篇，都能在裡頭讀到。
- **en** Johannes Kretzschmar has kept a drawn diary since 2005, finding jokes in awkward moments, a weakness for gadgets and trips to comic festivals with his kid. The archive ranges from early single drawings to recent multipage strips.
- **ja** ヨハネス・クレッチュマーは2005年からペンタブレットで日記を描いてきた。気まずい日常やガジェットへの愛、子どもと出かけた漫画祭の思い出を、初期の一枚絵から近年の数ページの短編まで、ユーモアたっぷりに綴る。
- **ko** 요하네스 크레치마르는 2005년부터 그림 일기를 써 왔다. 일상의 어색한 순간과 기기에 푹 빠진 이야기, 아이와 함께 간 만화 축제까지, 초기의 한 장짜리 그림부터 최근의 여러 쪽짜리 단편에 담았다.

Johannes Kretzschmar 的官方绘图日记。站方 [FAQ](https://blog.beetlebum.de/bloginfo/) 标注 CC BY-NC-SA 3.0，图像原件归原作者。

## 移植前的源码对照

参考作者 [博客归档](https://blog.beetlebum.de/archive/) 和 [WordPress 公开文章](https://blog.beetlebum.de/wp-json/wp/v2/posts?per_page=20&_fields=id,link,title)。归档把绘图日记与其他博客内容混在同一列表，类别 1 也会出现公告和照片。

| 原站行为 | Koma 调用与源内处理 |
| --- | --- |
| 同一作者经营的一份归档 | `get_listings`、`get_manga_list` 与 `get_manga` 使用同一个合集 ID 和原站链接。 |
| WordPress 公开文章按发表时间分页 | `get_chapters` 从最早的归档开始，采用每页 100 条的 REST 批次，按宿主的 `args.page.limit` 分批返回。游标保存固定的 UTC 截止时间、REST 页和原始偏移，过滤前的原始位置用于阅读顺序。缺失标题的迁移旧章使用原站 slug。 |
| WordPress 搜索匹配标题与正文 | `search` 将最先找到的可读文章标题写入合集副标题。 |
| [2005 年旧文](https://blog.beetlebum.de/2005/10/03/nussli-yesterday-and-today/) 用旧图床 HTTP 地址，[2013 年文章](https://blog.beetlebum.de/2013/08/19/hochzeitsrituale/) 和近期文章有响应式候选 | `get_pages` 从单篇 REST 正文中读作者的图床路径，按正文顺序保留图像，并在有效 `srcset` 中选最大宽度。旧地址统一使用 HTTPS。 |
| 正文可能包含摄影、装饰、播客和活动内容 | 排除原站摄影、播客类别 21 和 24，并按人工核对的原文排除 1715、1717、1727、1757、7000。混合文章 355、620、663、6914、6923 只排除经核对的附属照片或地图，保留有漫画的页面；正文无有效图返回 `chapter_unavailable`。 |
| 文章与图像公开可读 | REST 与 `get_image_request` 都带桌面 UA、各自的 Accept 和博客 Referer。源没有登录、筛选及设置项。 |

原站没有给未分类文章或画页提供统一的漫画标记。过滤依据是正文可见的站内图床、尺寸、装饰类名和已核对的文章例外。规则见 [provider.rs](src/provider.rs)，调用见 [runtime.rs](src/runtime.rs) 和 [author_comic_archive.rs](../author_comic_archive.rs)。
