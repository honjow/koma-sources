# The Adventures of Superhero Girl

Faith Erin Hicks 的原始黑白网漫。少女英雄的日常从打怪到缴房租无所不包。作者指向 Dark Horse 合作发布的官方网漫站，并注明同名合集获得面向 8–12 岁读者的 Eisner 奖。 [作者说明](https://www.faitherinhicks.com/webcomics/) [官网档案](https://www.adventuresofsuperherogirl.com/archive/)

## 移植前的源码对照

Keiyoushi 固定版本 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 的完整树中无本作独立扩展。以作者指向的 WordPress 原站为上游，参考 The Tea Dragon Society 的单作宿主调用及 GroupedChapters。

| 行为 | 官网、宿主与实现 |
| --- | --- |
| 目录、详情、搜索 | 单作终刊，按原名、作者和简介匹配；旧请求中的状态参数仍可用，空页停止。 |
| 章节 | chapters 保留 #archive-page 内 01 至 100 发布顺序。官网以单篇为阅读条目，可倒序显示而不改变阅读序号。 |
| 阅读 | reader 只请求所选漫画帖子，从 #comic 内读取画幅。官网同域的旧 HTTP 链接转为实际可读的 HTTPS 形式。 |
| 封面、图像 | 使用原站第一篇清晰画幅为直链封面，排除导航、广告、出版预览和作者其他作品。 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

建议搜 Faith Erin Hicks 和 Superhero Girl。核对 #01、#50 和 #100，以及章节倒序后继续阅读。
