# Fandom Spotlite

从华盛顿的漫展到宾夕法尼亚的动漫活动，现场摄影师拍下展馆里遇到的角色扮演者，像翻看一册美国东岸漫展相簿。 [原站资料](https://www.fandomspotlite.com/category/conventions/con-photo-galleries)

部分造型较成熟，分级为 `suggestive`。来源路径为 Con Photo Galleries，图片取自 NextGEN 图集。

- 稳定 ID com.fandomspotlite.en.koma
- [官网摄影目录](https://www.fandomspotlite.com/category/conventions/con-photo-galleries)

## 移植前的源码对照

Keiyoushi 固定提交 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 没有对应站点实现。以官网 WordPress 归档与 NextGEN 阅读链接作为协议依据。

| 行为 | 原站与宿主适配 |
| --- | --- |
| 发现与浏览 | get_listings 暴露官方漫展图集类别。get_manga_list 从 args.page.cursor 读取目录页号，沿原站下一页链接停止。 |
| 搜索与筛选 | 搜索范围保持在漫展图集类别内。search 匹配标题、文章作者与公开时间的年份，通过实际源目录聚合并分页。不依赖混有其他文章的全站搜索。 |
| 详情 | get_manga 输出官网文章标题、作者、导语与首图。 |
| 章节 | NextGEN 有独立原生分页。get_chapters 从首份文档给出的页码枚举图集章节，每章只在进章时请求对应原站分页。最后一章可以少于 24 张。 |
| 页表与图片 | get_pages 只收录公开 NextGEN 全尺寸灯箱锚点，不抓缩略图、不逐张请求图片获取地址。get_image_request 使用第一方域名，另允许同站路径的 WordPress 图片代理封面。 |
| 登录与设置 | 不使用账号、评论与设置，也不声明独立首页。 |
