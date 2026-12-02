# Ozy and Millie

爱闯祸的米莉和爱思考的奥兹是两只小狐狸，校园里的机灵对话和龙家长的古怪哲理，把成长写成带刺又温柔的短漫。 [原站资料](https://ozyandmillie.org/1998/index.html)

**v0.1.2 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

Dana Simpson 的原创校园条漫。Andrews McMeel 将同名纸本刊为 10–12 岁读物。这里仅收录作者公开的 1998–2008 年日期档案及漫画正文。 [作者站](https://ozyandmillie.org/) [出版方分级](https://publishing.andrewsmcmeel.com/book/ozy-and-millie/)

## 移植前的源码对照

Keiyoushi 固定版本 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 完整树中无本作独立扩展。上游作者日期档案为静态 HTML。宿主参考 The Tea Dragon Society 的单作、章节显示顺序和 #koma-page 按需解析。

| 操作 | 官网与宿主映射 |
| --- | --- |
| 目录和搜索 | 作品已完结。搜标题、作者或简介。空页结束。 |
| 章节 | 一年为一章，保持官网 1998–2008 的分组。设置只改变显示顺序。 |
| 正文 | get_pages 读取当年一个 #striplist，提取实际日期链接。get_image_request 只请求指定日期页，读取 #strip img#comicimg。 |
| 封面 | 作者首页同名合集图片直链，与购买链接分开。正文限制同域、同日期的图像。 |

建议真机搜 Dana Simpson 或 Millie，核对 1998 首幅、1999 跨月、2008 末幅、目录倒序和续读。
