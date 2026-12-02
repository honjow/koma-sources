# Swords Comic

Matthew Wills 的奇幻幽默漫画《Swords》围绕持剑英雄与 Quest Sprout 展开，用短篇图像故事把史诗冒险化作轻巧笑料；本源提供作者官网按时间排列的完整漫画档案。

版本0.1.2，language=en，safe / nsfw=false，最低Koma 1.5.5。

## 移植前的源码对照

固定 Keiyoushi `extensions-source` commit **8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3**；对照 `src/en/swordscomic/build.gradle.kts`、主Kotlin文件及相关DTO。上游原件及SHA保存在 `dist/wave-42/evidence/upstream/`，不是开发副本或工作树。

精确名称 `Swords Comic`，lang=`en`，versionId=1。固定 ExtensionPlugin.kt 的算法：UTF-8 `swords comic/en/1` → MD5前8字节按大端读取 → `& Long.MAX_VALUE`，十进制 **4098334577101891258**。Koma身份 `com.swordscomic.en.koma`；work规则 `{"pathPrefix": "/archive/pages/", "idPrefix": "swords:", "idSuffix": "all"}`；chapter路径规则见metadata，均由本源自己的目录/reader实际消费，不重写已发布源身份。

| 行为 | 固定上游 | 本源消费位置与停止条件 |
| --- | --- | --- |
| 作品目录 | createManga单一Swords Comic，url=/archive/pages/，supportsLatest=false | listings只有Swords漫画一项，明确是单作品作者官网；browse仅第1页可有作品，后续为空且next=None，不伪造热门/最新/多作品 |
| 搜索/筛选 | 上游无条件返回单作，没有真实筛选 | 本源在漫画名/作者/已核实简介内做关键词匹配；空词返回本作，无命中立即终止；filters=[]不设置伪选项 |
| 详情 | Matthew Wills、幻想幽默、官方图 | details；封面使用官网cover正文原图，非灰色占位；图标另取官网<link rel=icon>原件，未混用封面 |
| 目录 | GET /archive/pages/ a.archive-tile strong/small | chapters；本次1165条，保留官网从旧到新顺序；独立swords-ch:slug，大小写保留；显示排序从settings.chapterOrder_swordscomic读取 |
| 正文 | 每篇GET /comic/slug/，img#comic-image，原图+title补充文 | reader每次只取当前条目；Cloudflare图片变换URL回到同站公开/media原文件，避开format=auto的AVIF协商；正文是原始PNG/JPEG，无拼图 |
| 补充文字 | 上游TextInterceptor附加title悬浮文案 | 只有协商text_page_image_v1且showHoverText_swordscomic=true时输出原生text页；旧宿主/默认值仅原图。不会把文字伪装成图片URL或凭空生成位图 |
| 图片/权限 | 官网公开HTTPS，无登录 | image_request只允许swordscomic.com，无get_setting；不依赖响应headers；外站商店/社区链接不进入页表 |

## Koma调用链与生产边界

`SOURCE_INFO/metadata → get_listings → get_manga_list(args.listingId,args.page.cursor)`；`get_filters → search(args.query,args.filters,args.page.cursor)`；`get_manga → get_chapters → get_pages → get_image_request`。菜单/设置/错误和安装描述由同一份metadata目录投影为zh-Hans/zh-Hant/en/ja/ko；内容本身保持原作语言。

只读取输入JSON的settings；不导入get_setting，不依赖HTTP响应头。公共HTTP请求仅消费正式status/bodyText，瞬时network_error最多重试一次，403/登录/权限不重试或绕过。空页始终next=None。可选展示资料缺失降级为cover:none、authors:[]、tags:[]；缺作品身份不能借此转成任意URL。

原站已经一次给出完整章图址，本源一次取页表；不会为入场扫描逐页HTML。图片URL仅限已验证官方HTTPS域，未使用代理/ArkWeb旁路权限。最终包source.wasm需通过生产imports白名单，证据在dist/wave-42/verification.json；本轮不操作设备，国内物理en0本地宿主验证不冒充真机QA。

素材见ASSET_SOURCES.md；官网原件、处理稿与最终包图标实物在wave42_pkg_icons_review.png核查，原生像素不放大。
