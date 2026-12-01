# Jeff Jenkins Photography

Jeff Jenkins 的公开 Cosplay 作品集。按原作归档，每张摄影作品用原站标题显示为一章。摄影含部分成熟角色造型，分级为 `nsfw=false` / `suggestive`。收录范围为官网 Portfolio 中的静态照片。

- Koma ID `com.jeffjenkinsphoto.en.koma`
- [官网作品集](https://www.jeffjenkinsphotography.com/#/portfolio)

## 移植前的源码对照

在 [Keiyoushi 固定版](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 中未发现同站实现。按官网 `WORKS` 公开数据和页面筛选按钮移植。

| 行为 | 官网 | Koma 请求和源内消费 |
| --- | --- | --- |
| 目录 | 官网首页脚本中的 `WORKS` 记录 `series`、`title`、`cat`、`img`、`cosplay` 与 `alt` | `get_listings` 提供作品集栏目，`browse` 按原作聚合，保留首次出现的次序，每页 8 项，游标取自 `args.page.cursor`。不执行脚本 |
| 搜索 | 官网按游戏、影视、漫画或音乐筛选 | `search` 对原作、照片标题、扮演者及图注全文匹配，并与类别取交集。无词筛选由宿主能力开关控制 |
| 详情 | Portfolio 提供作品原图及照片介绍 | `get_manga` 返回作者、类别、首图封面与官网图注 |
| 章节与阅读 | 原站数据中每张摄影作品有确定的标题与地址 | `chapters` 保留同系列照片次序，每张照片一章。章 ID 内的第一方路径经校验后直接投影为页表，翻章无需重新读取 HTML |
| 图片 | `/assets/work/` 同域 HTTPS JPEG，页面没有签名或加密 | `get_image_request` 校验协议、主机和公开目录，输出原图请求 |
| 其他 | 预约、Instagram 动态和外部表单与作品集分开 | 无登录、收藏、动态订阅、评论或设置依赖，不访问第三方服务 |
