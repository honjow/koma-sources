# Martin Wong Photo

洛杉矶摄影师用商业大片的灯光与构图拍角色扮演，从服装纹理到人物神态都清晰可见，有些作品还登上了时代广场。 [原站资料](https://www.martinwongphoto.com/cosplay-photography/)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

## 移植前的源码对照

固定 Keiyoushi 快照 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 未发现此站扩展。官网分区和照片画廊定义下列行为。

| 行为 | 官网与 Koma |
| --- | --- |
| 首页 | get_home 对应独立的 Cosplay Portfolio 板块。section 返回 id、title、kind、listingId 与实际非空 items。 |
| 目录 | get_listings 与 get_manga_list 提供作品集和精选栏目。主目录从原站推荐列表中收录确有独立相册的 Cosplay 项目，排除纯视频及一般电竞内容。 |
| 搜索和筛选 | search 匹配作品名称与摄影师，接受缺省或空字符串作为原站顺序。按 args.page.cursor 结束单页目录。 |
| 详情 | get_manga 使用公开相册标题和首张实图。 |
| 读图 | get_chapters 每个公开相册一章。get_pages 按官网图片画廊取实图，排除视频缩略图和媒体导航。get_image_request 保持原地址，限制主机和图片路径。 |
| 登录与设置 | 对选定项目的阅读不依赖登录或设置。 |
