# Monster Pulse

当心脏、眼睛等身体部位化成有超能力的伙伴，几个孩子一边躲避追捕，一边学着面对自己身体与友情的变化。 [原站资料](https://www.monster-pulse.com/about-golden-boar)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

Magnolia Porter Siddell 的奇幻冒险。作者说明官网与内容面向青少年，正文含怪物与惊险情节。本源只收录编号 1–40 的完结正篇。 [作者分级说明](https://www.monster-pulse.com/comic/page-16-chapter-18) [正篇结尾](https://www.monster-pulse.com/comic/page-68-chapter-40-the-end)

## 移植前的源码对照

Keiyoushi 固定版本 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 无本作独立扩展。参考同版本 Hiveworks 的目录与正文调用，按站点真实 ComicControl 页面实现。宿主参考 Atomic Robo 的完整跳页表、按需图片与 GroupedChapters。

| 操作 | 官网与宿主映射 |
| --- | --- |
| 目录和搜索 | 单作已完结。匹配标题、作者和简介。归档没有第二个作品列表页。 |
| 章节 | 归档标题划分 40 章，按编号返回并保留阅读序号。 |
| 正文 | get_pages 读取一次 select[name=comic]，按相邻章节起点切片。保留原站特殊页号、跨页及最终画幅。编号正文以外的预告、客稿、投票和公告不计入。get_image_request 按需读取指定文档的 #cc-comic。 |
| 封面 | 第一章官网彩色章题图直链。同域 /comics/ 校验。 |

建议真机搜 Bina 或 Magnolia Porter Siddell，验证 Chapter 7 非标准分段、Chapter 3 双页、Chapter 40 结尾和倒序续读。
