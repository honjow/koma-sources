# Zerocalcare

- **zh-Hans** 从《星球大战》预告片到越堆越乱的桌面，泽罗卡尔卡雷把流行文化、日常窘事和社会观察画成自嘲的短篇。这里收录他在 2011 至 2019 年画下的博客故事。
- **zh-Hant** 從《星際大戰》預告片到越堆越亂的桌面，澤羅卡爾卡雷把流行文化、日常窘事和社會觀察畫成自嘲的短篇。這裡收錄他在 2011 至 2019 年畫下的部落格故事。
- **en** A Star Wars trailer and a tabletop that never stays clear both get the Zerocalcare treatment. His blog comics from 2011 to 2019 bring the same self-deprecating wit to pop culture, everyday embarrassment and social life.
- **ja** 『スター・ウォーズ』の予告編も、いつの間にか物で埋まる机も、ゼロカルカーレの手にかかれば自虐まじりの短編になる。ポップカルチャーや日常の気まずさ、社会へのまなざしを描いた、2011年から2019年までのブログ漫画。
- **ko** 《스타워즈》 예고편도, 치워도 금세 물건이 쌓이는 책상도 제로칼카레의 손에서는 자조 섞인 단편이 된다. 대중문화와 일상의 민망한 순간, 사회를 바라보는 시선을 담은 2011년부터 2019년까지의 블로그 만화.

官网《Storie a fumetti》及其 WordPress REST 接口为原始行为依据。合集内各短篇保留官方标题和链接。

## 移植前的源码对照

参考原站 [Storie a fumetti](https://www.zerocalcare.net/storie-a-fumetti/) 和 [公开 REST 目录](https://www.zerocalcare.net/wp-json/wp/v2/pages?parent=129&per_page=20&_fields=id,slug,title,link)。原站把 2011 至 2019 年的博客故事列为一组，正文与目录缩略图在不同容器。

| 原站行为 | Koma 调用与源内处理 |
| --- | --- |
| 漫画归档是 WordPress 页面 129 的子页 | `get_listings`、`get_manga_list` 与 `get_manga` 保持同一合集 ID。作品链接打开官方目录。 |
| REST 按页返回公开归档，官网从较新故事开始展示 | `get_chapters` 从 `args.page.cursor = null` 读取完整归档，每次请求 20 条；遇到不足 20 条或 WordPress 的明确越界错误时结束。按原站完整序列反转为最早到最新，章节以 WP ID 去重。 |
| 原站搜索可用 `parent=129&search=…` 约束 | `search` 用同样的范围和 URL 编码查找短篇，返回合集卡片，副标题提供命中的短篇名。 |
| 正文有序图片位于 `content.rendered` | `get_pages` 用章节 WP ID 读单篇 JSON，复核父页 ID 和原文链接后，从正文中取官网上传图片。 |
| 各文章与图片公开可读 | API 和 `get_image_request` 都带桌面 UA、各自的 Accept 和官网首页 Referer。源没有登录、筛选及设置项。 |

通用列表、详情和图片请求入口见 [author_comic_archive.rs](../author_comic_archive.rs)，站点请求和正文提取见 [runtime.rs](src/runtime.rs)。
