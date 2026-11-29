# Dragon Ball Multiverse (English)

Dragon Ball Multiverse 英语漫画区：围绕《龙珠Z》分歧世界的武道大会展开。本源只收录官网英文黑白主线与高清彩色版；它是创作者公开发布的同人漫画，并非《龙珠》官方出版物。文字同人小说和暂未核准图片渲染的衍生作品不收录，不声称覆盖全站全部作品。

版本0.1.0，language=en，nsfw=false / contentRating=safe，最低Koma 1.5.5。现有`dbmultiverse-zh`源码、版本、包、标识与行为完全不改。

## 移植前的源码对照

固定Keiyoushi `extensions-source` **8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3** 的 `src/all/dragonballmultiverse/build.gradle.kts` 和 `DbMultiverse.kt`，并只读对照现有中文源。上游name=`Dragon Ball Multiverse`，lang=`en`，versionId=1；内站语言严格映射en→en（不使用中文源cn入口）。ExtensionPlugin标准算法：`dragon ball multiverse/en/1` UTF-8 → MD5前8字节大端 → `& Long.MAX_VALUE`，十进制Mihon sourceId **5855032551259176250**。

| 行为 | 上游与当前官网 | Koma消费位置与边界 |
| --- | --- | --- |
| 作品发现 | GET /en/read.html 的 #dbm-reads .dbm-read | books/browse；只核准comic=page和dbm-colors，明确排除fanfics.html纯文字与实验衍生版本。单个官方有限列表，不伪造热门/独立latest或无限分页 |
| 搜索/筛选 | 上游search不实现；官网两版本名/简介 | 本源一次读取有限目录，按关键词与version交集匹配；空词选黑白/彩色返回不同集合，空交集next=None。无不必要全站翻页 |
| 无词筛选 | Koma生产状态机 | feature(source_filter_search_without_query_v1)协商后useSearchForFilters=true；scope=search；listing supportsFilters=false，浏览忽略默认搜索筛选 |
| 详情 | 官网h3、首个简介div、a.illustration img | details；缺封面None、作者/标签空数组，不捏造官网未提供的集合作品作者/状态字段；各章作者署名保留在原图中 |
| 章节 | /en/chapters.html?comic=VERSION 的 .cadrelect.chapter | chapters；解析第一章链接chapter数字，去重、按章号排chronological position；chapterOrder_dbmultiverse_en只改显示顺序，readingOrder不变 |
| 页表 | GET /en/chapters.html?comic=VERSION&chapter=N 的 .pageslist a[href] | reader每次只请求一个目录HTML，返回完整有序英文页HTML定位符；保留跨页合图，绝不预扫整章所有页 |
| 按需图片 | getImageUrl在每页读取 #balloonsimg 后的src/img或字幕 | resolve_image只对指定一页GET；同时支持节点src、子img及style中的url。已核准英文主线和彩色版由官网image.php(lg=en)服务端给出包含英文对白的JPEG；没有对白的跨页合图（如主线8–9页）使用官网CSS背景的lg=ono中性原图，原样保留，不能漏页或伪造lg=en签名。禁止把未渲染的.balloon译文丢掉；出现客户端字幕模式则明确unsupported，不提供错误外语底图 |
| 原图下载 | 官网公开签名image.php链接和/imgs/read封面 | get_image_request保留官网实际URL查询与英文语言，不重建签名、不绕过账号；只允许www.dragonball-multiverse.com的HTTPS。带/不带Referer均须真实200并解码 |
| 设置/权限 | 无get_setting、无登录要求、公开阅读 | 所有设置从请求settings读取；不依赖响应headers。瞬时network_error最多重试一次，权限/403不重试绕过 |

## 身份与完整性

作品`dbm:en:page`/`dbm:en:dbm-colors`；章节`dbmch:en:VERSION&chapter=N`。Mihon work/chapter 都按`/en/chapters.html?comic=`去前缀，分别加`dbm:en:`与`dbmch:en:`；章节后缀直接保留`&chapter=N`，不靠猜测页数生成ID。上游与本源读取相同的`.pageslist`顺序，章节同页序映射仅适用于上述已核准两版。中文源身份不合并、不替换。

最终包WASM测试包括目录全量/越界终止、五语UI、版本过滤与带词交集、详情、章节顺逆序、首/中/末页按需解析和真实图片。`get_pages`入场请求数不随章页数增长。官网原件图标保留在assets；包内实物审图与联网数据见wave42审核图和dist/wave-42/verification.json。本轮不操作任何设备，不将本地宿主验证等同真机QA。
