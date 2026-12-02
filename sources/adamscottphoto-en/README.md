# Adam Scott Photography

摄影师亚当·斯科特用三十五毫米胶片记录美国亚特兰大漫展，把漫展角色装扮和参展者的神情留在带颗粒感的人像里。 [原站资料](https://justadamscott.me/dragoncon/)

本源對接攝影師歷年展會相簿，內容分級為 suggestive。

Koma 直接打开各栏目。`get_filters` 中的筛选项使用 `scope: "search"`，随关键词提交。

- 稳定 ID com.adamscottphoto.en.koma
- [官网 DragonCon 历年相册](https://justadamscott.me/dragoncon/)

## 移植前的源码对照

核对 Keiyoushi 固定提交 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3，未发现本站适配器。以下调用链以官网的 WordPress 活动目录及 Envira 公开相册为协议依据。

| 行为 | 官网到 Koma 调用链 |
| --- | --- |
| 发现与浏览 | get_listings 暴露公开 DragonCon 目录。get_manga_list 按官网相册顺序投影原生标题、相册地址与封面，单次请求。超过 12 项时按 args.page.cursor 分页，无下一项即终止。 |
| 搜索与筛选 | search 在同一公开目录内匹配年份、相册标题或摄影师名。关键词结果支持原序和倒序。 |
| 详情与封面 | get_manga 使用官方 Open Graph 相册名与相册首张响应式实图。目录封面直接取相册卡片原生 data-lazy-src。两个入口都返回实际图片地址。 |
| 章节和页表 | 每个官网 Envira 相册对应一章。get_chapters 从图集 DOM 算出图数。get_pages 核对同一灯箱锚点内响应式版本的资源路径与图片 ID，严格按官方顺序生成整章页表。 |
| 图片 | get_image_request 只允许官网在 i0.wp.com 下的上传路径。正文采用官网横图宽 840 或竖图高约 1024 的 data-envira-src，避免灯箱超大原件造成白屏和流量开销。 |
| 登录与设置 | 无账号、付费、全站检索、设置或独立首页。 |

验收从最终包提取 WASM，对当前收录的每张图片做 HTTP、字节与解码像素校验，并审读所有两辑照片的缩略网格。
