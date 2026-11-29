# WebKom（菲律宾原创漫画）

菲律宾英语/他加禄语原创平台，代表作The Mob Prince与Unladylike。本源只读/comics区，不处理小说、视频、成人题材或需要登录确认的章节；不发送Cookie和账号材料。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3快照全量路径未找到WebKom扩展，因而没有可核准的Mihon sourceId，metadata不编造identity.mihon。本源依官网公开HTML与实际请求独立适配，原件/页面证据保存在dist/wave-38/evidence/wk-*。这不是同站已有扩展的重复移植。

| 行为 | 官网实证 | 本源消费 |
|---|---|---|
| 热门 | /comics?SortBy=page-views&PageNumber=N，16条/页 | 解析a.text-decoration-none中的webkom-card-title、item-thumb-wrapper和subtitle；只接受单段/comics/作品路径 |
| 最新 | /comics默认最近发表作品，PageNumber分页 | 栏目明确最新作品，不伪称最近章节更新；默认榜单不读取搜索筛选 |
| 搜索 | /wksearch?Terms=query&PageNumber=N | 同真实搜索；只保留漫画作品路由，排除小说/视频跨区结果。有选题材时从官网/genres该分类的完整作品清单与关键词取交集；无题材时保留真实站内搜索，不发不存在的genre查询参数 |
| 筛选 | 卡片公开Genre；genre总页可核对名称 | 可选Action/Comedy/Romance/Fantasy/Slice of life。/genres实际按h5分组给出完整字母序漫画清单，本源以该真实分类本地16项分页；避免只筛热门第一页造成某分类假空。所有默认榜单仍沿原站PageNumber分页 |
| 详情 | h3.comic-title、comic-author、comic-genre、nav-profile | 保留作者、简介与tags；官网未提供状态，不从最近日期推测连载/完结，status=unknown |
| 目录 | comic-list里的业务章节路径，最新在前 | ID=workSlug/chapterSlug，位置来自完整原数组；只解析该作品前缀、去除Read First重复链接 |
| 阅读 | 指定章HTML中img.wk-image | 一次文档提取当前章全部漫画图片；不提取头像、评论图、UI或推荐缩略图。明确Login is Required内容确认页返回chapter_locked，不尝试登录 |
| 原图 | /media/webkom1或2，width=800等公开缩放参数 | 仅官网HTTPS JPG/PNG/WebP；去掉裁切/缩放查询取得已实测的原件，保持原顺序，不扫描其他章节 |

已淘汰样本Neo Destiny：公开详情200，但Prologue为内容确认登录页，未尝试绕过；最终验证选取The Mob Prince与Unladylike的正常公开漫画页。平台涵盖多语，SOURCE_INFO.language=all，名称清晰注明菲律宾漫画。没有可用账号设置，get_settings返回空数组。

## Koma 调用链与运行时边界

SOURCE_INFO → runtime.rs SDK ABI → protocol.rs站点实现；port_support.rs为独立工具副本，没有改动既有源或共享模块。仅读取HTTP状态和bodyText，不依赖响应headers。设置只来自请求settings，没有宿主设置导入。

所有筛选在search消费；协商source_filter_search_without_query_v1，支持时useSearchForFilters=true，组scope=search；listings均supportsFilters=false，榜单忽略默认搜索筛选。args.page.cursor按原站页码读取，不把首页伪装为独立get_home。空筛选窗口保留真实nextCursor，不谎称已到末页。

get_pages只请求当前章节的目录/元数据及原站一次返回的完整页表，不逐页扫描HTML；get_image_request只处理指定图像，不预抓后续图片。正文均为公开非加扰JPEG/PNG/WebP，不需要wasm_image_v1处理器。图片保留原公开Referer/格式Accept，禁止外部URL、凭据、任意端口或AVIF。没有账号、购买、点赞等写操作；POST如无不声明。

五语localizedNames/presentation/source.description/栏目/筛选/设置/错误使用同一metadata目录。最低App1.5.5；最终包导入白名单以生产Koma的11个koma_host符号核对，禁止get_setting等未导出符号。ID/版本/零参description从最终包source_info复核。

图标原件和制作见ASSET_SOURCES.md；主代理实际打开原件、处理稿、最终包内图标浅深底64/128审图。未操作设备，App内呈现及普通阅读路径由用户后续真机QA确认。最终包WASM两部作品、两张封面和至少8张正文实网证据、未入围候选与并发保护快照见dist/wave-38/verification.json。
