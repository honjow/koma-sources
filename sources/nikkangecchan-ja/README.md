# 日刊月チャン

秋田书店《月刊少年 Champion》官方免费短漫。作品围绕同一本刊物，官网只提供平铺连载目录，每部有独立作品页和公开回目。

| 功能 | Keiyoushi 和 Koma 对照 |
| --- | --- |
| 目录 | 原站 .contentInner > figure 是唯一漫画目录。Koma 将其作为一个顶层栏目，8 项一页。网站没有独立漫画排行榜和多分区编辑首页。 |
| 搜索 | 原站没有搜索接口。和上游一样读取完整目录并按标题过滤，Koma 同时支持作者关键词。空关键词返回目录。无虚构筛选项。 |
| 详情及章节 | /comics/{slug} 提供简介、作者及所有 .episodeBox。回目使用图像路径中的稳定编号。显示号可相同，例如同标为 009 的两条路径依然分别保留。 |
| 页图 | 官网每回对应一张原图，章节卡已给出 /comics/{slug}/{id}/image。get_pages 直接返回这个固定地址，无需再抓取回目 HTML。 |

上游参考 [Nikkangecchan.kt](https://github.com/keiyoushi/extensions-source/blob/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/ja/nikkangecchan/src/eu/kanade/tachiyomi/extension/ja/nikkangecchan/Nikkangecchan.kt)。封面直链和章节图始终限定在官方 HTTPS 图像路由。
