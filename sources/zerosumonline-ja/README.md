# ゼロサムオンライン

一迅社的ゼロサムオンライン收录《馬鹿な女は愛せない、と離縁されましたので……！》《悪役のご令息のどうにかしたい日常》等女性向奇幻与恋爱漫画，提供官网当前免费公开的连载篇章。

版本0.1.0，language=ja，safe / nsfw=false，最低Koma 1.5.5。

## 移植前的源码对照

固定 Keiyoushi `extensions-source` commit **8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3**；对照 `src/ja/zerosumonline/build.gradle.kts`、主Kotlin文件及相关DTO。上游原件及SHA保存在 `dist/wave-42/evidence/upstream/`，不是开发副本或工作树。

精确名称 `Zerosum Online`，lang=`ja`，versionId=1。固定 ExtensionPlugin.kt 的算法：UTF-8 `zerosum online/ja/1` → MD5前8字节按大端读取 → `& Long.MAX_VALUE`，十进制 **8525996702535864887**。Koma身份 `com.zerosumonline.ja.koma`；work规则 `{"pathPrefix": "/detail/", "idPrefix": "zerosum:"}`；chapter路径规则见metadata，均由本源自己的目录/reader实际消费，不重写已发布源身份。

| 行为 | 固定上游 | 本源消费位置与停止条件 |
| --- | --- | --- |
| 目录 | GET api.zerosumonline.com/api/v1/list?category=series&sort=date | browse；实测同路由加format=json给出同类实体的公开JSON，避免生产bodyText处理二进制protobuf；宿主每页20项，完整响应内分页 |
| 真实字段 | 旧DTO的slug/authors/thumbnail，对应当前JSON是tag/author/imgUrl | model::project；只以真实当前字段投影，封面/author/简介缺失保持none/[]/空；一部不完整作品不会导致整页失败 |
| 最新/作品目录 | 原站sort=date/title/author；上游无独立热门 | listings区分最近更新(date)与作品目录(title)，不冒充热门排行；browse非search忽略默认搜索筛选 |
| 搜索+筛选 | 上游/search?keyword=q，空词/list+sort | 一个完整/list请求，在当前完整目录的name/author内匹配归一化关键词，然后20项分页；sort仍由官方接口处理。真实支持有词+排序、无词排序；无空列表带next |
| 无词筛选协商 | Koma正式宿主状态机契约 | get_filters仅在source_filter_search_without_query_v1协商后输出useSearchForFilters；选项scope=search；所有listings supportsFilters=false |
| 详情 | /title?tag=slug | details/project；本次JSON字段无可信连载状态/题材，不虚构status/tags，保留unknown/[] |
| 目录/权限 | /title返回公开chapters | chapters；按startTime与ID从旧到新，显示顺逆序独立；仅公开目录中的章节可传入viewer，越界返回chapter_locked |
| 页表 | POST /viewer?chapter_id=id，空正文，format=json | reader校验titleTag；只取pages[].imageUrl，排除endingAds和书店入口，一次接口给整章地址，完整顺序保留 |
| 图片/设置 | contents.zerosumonline.com原生WebP，无账号授权/解密 | image_request白名单HTTPS并加Referer；chapterOrder_zerosumonline独立请求设置，无get_setting或响应headers依赖 |

## Koma调用链与生产边界

`SOURCE_INFO/metadata → get_listings → get_manga_list(args.listingId,args.page.cursor)`；`get_filters → search(args.query,args.filters,args.page.cursor)`；`get_manga → get_chapters → get_pages → get_image_request`。菜单/设置/错误和安装描述由同一份metadata目录投影为zh-Hans/zh-Hant/en/ja/ko；内容本身保持原作语言。

只读取输入JSON的settings；不导入get_setting，不依赖HTTP响应头。公共HTTP请求仅消费正式status/bodyText，瞬时network_error最多重试一次，403/登录/权限不重试或绕过。空页始终next=None。可选展示资料缺失降级为cover:none、authors:[]、tags:[]；缺作品身份不能借此转成任意URL。

原站已经一次给出完整章图址，本源一次取页表；不会为入场扫描逐页HTML。图片URL仅限已验证官方HTTPS域，未使用代理/ArkWeb旁路权限。最终包source.wasm需通过生产imports白名单，证据在dist/wave-42/verification.json；本轮不操作设备，国内物理en0本地宿主验证不冒充真机QA。

素材见ASSET_SOURCES.md；官网原件、处理稿与最终包图标实物在wave42_pkg_icons_review.png核查，原生像素不放大。
