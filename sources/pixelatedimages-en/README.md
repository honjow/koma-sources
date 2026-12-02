# PixelatedImages

亚特兰大龙之漫展的多年摄影记录，镜头在场内的角色合影和音乐会之间穿梭，留住同一场盛会不同日子的面貌。 [原站资料](https://www.pixelatedimages.com/gallery/dragon-con)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

## 移植前的源码对照

Keiyoushi 固定提交 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 无该域名的 Kotlin 或 Gradle 实现。对照 [Dragon Con 目录](https://www.pixelatedimages.com/gallery/dragon-con)、[2026 年目录](https://www.pixelatedimages.com/gallery/dragon-con/dragon-con-2026/)及[星期五相册](https://www.pixelatedimages.com/gallery/dragon-con/dragon-con-2026/dragon-con-2026-friday/)。

| 原站 | Koma 检查点 |
|---|---|
| 年度下设分日相册 | get_manga_list 按原站年度顺序，每页 8 个条目；章节沿用各分日目录的原站路径和顺序。 |
| 目录显示真实预览图 | browse 支持年度标题搜索、空词倒序及页末终止。 |
| 每页 30 张，相册显示实际总图数 | reader 按 rel=next 请求同一相册的连续页面。使用 data-photo 建立页身份，按总图数核对末页。 |
| 原站图片存储 | 原始链接位于官方 DreamObjects 存储桶。get_image_request 保留原始 HTTPS 图链，验证固定主机与图库路径。 |

2026 年 Thursday 相册的最后一个 HTML 目录页返回 500。原站灯箱程序也为最后一张照片返回空图链，本源不收录该未完整相册。 [最后目录页](https://www.pixelatedimages.com/gallery/dragon-con/dragon-con-2026/dragon-con-2026-thursday?page=6) · [灯箱接口](https://www.pixelatedimages.com/pictures/data/16632/next)

真机可搜索 Dragon Con 2026，打开 Friday 相册，检查 181 张图，以及第 30/31 张切换。
