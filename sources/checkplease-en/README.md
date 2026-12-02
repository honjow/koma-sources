# Check, Please!

Ngozi Ukazu 的大学冰球成长漫画。First Second 的四学年故事出版为两册 YA 图像小说，出版目录标明 14–18 岁。此书源仅收录原故事在官网公开的作品页。 [作者说明](https://www.checkpleasecomic.com/about/) [出版方系列](https://us.macmillan.com/series/checkplease/) [出版目录](https://webservices.macmillan.com/macmillan-us/maccatalog/assets/previous/MCP_Winter-2020_03_2019.pdf)

## 移植前的源码对照

Keiyoushi 固定版本 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 无本作独立扩展。以作者的 Ghost 官网为上游，宿主部分参考 Scurry 的分帖正文与目录投影。

| 操作 | 官网与宿主映射 |
| --- | --- |
| 目录和搜索 | 单作，状态表示四学年正篇已完结。目录的 `supportsFilters` 为 false。输入关键词后，可按标题、作者或简介搜索，再叠加状态筛选。空页结束。 |
| 章节 | 第一篇右侧正文导航为作者提供的完整已发布帖子索引，保留四个学年与分段的原始顺序。排除番外、Frog Year 新系列与纸本专属篇。 |
| 正文 | 每话只读该篇一个 HTML，提取正文区域整幅图数组，遵循作者的发布顺序。 |
| 封面 | 作者归档页的宣传图走直链。媒体只接受作者 Ghost 租户的内容图目录。 |

可搜 Eric Bittle、Ngozi Ukazu。核对 Freshman Year #1 的多页、Senior Year #26 两个分帖的顺序，以及纸本专属 #19 的缺口。
