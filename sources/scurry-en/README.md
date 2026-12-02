# Scurry

人类消失后，鼠群陷入饥荒，小侦察员外出找粮却迷失在危机四伏的森林。细密彩绘把小动物的求生画得惊心动魄。 [原站资料](https://www.scurrycomic.com/scurryoriginalhome)

**v0.1.2 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

Mac Smith 的公开动物奇幻正篇。人类消失后，老鼠斥候 Wix 必须在森林里求生。纸本合集为 8–12 岁的中年级读物，含动物危险与惊险画面。只收录作者归档中的原始正篇。 [官方阅读](https://www.scurrycomic.com/scurryoriginalhome) [出版方分级](https://www.simonandschuster.biz/books/Scurry/Mac-Smith/9781534324367)

## 移植前的源码对照

Keiyoushi 固定版本 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 的完整树中未找到本作独立扩展。Hiveworks 的发现目录不适用于独立的 Squarespace 作者站，宿主部分参考 The Tea Dragon Society 的单作品结构与 SDK GroupedChapters。

| 行为 | 官网、宿主与实现 |
| --- | --- |
| 目录、详情、搜索 | 单作，匹配站名、作者或简介，空页终止。 |
| 章节 | chapters 读取作者第一篇的完整侧栏。正文按原站帖子逐条编号、按时间顺序保留十个 Episode 入口；合集公告、地图、续作和商店不入目录。 |
| 阅读 | reader 对指定帖子请求一次公开 Squarespace JSON，从 item.body 取作者上传的全幅图。一篇可能有数图，例如 92–93 页和终篇，由真实文档顺序返回全部。无章节入场全站逐篇抓取。 |
| 封面、图像 | 官网公开封面直连该站 Squarespace 资源目录，返回可独立请求的 HTTPS 图片。 |

建议搜 Wix 或 Mac Smith。核对 Episode 1 Start、Scurry page 92 and 93、Scurry page 282，含同一帖子内左右翻页和切到相邻帖子。
