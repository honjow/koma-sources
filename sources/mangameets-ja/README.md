# マンガMeets（日语）

集英社少女与女性漫画投稿平台，代表作《恋の1コマ (恋コマ)》。默认取真实周浏览榜，可按浏览量、喜欢数、编辑关注或题材发现公开漫画；排除セクシー分类、成人标签/明确成人词与locked作品。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3，src/ja/mangameets/{MangaMeets.kt,Dto.kt,Filters.kt,build.gradle.kts}。name=MangaMeets/lang=ja/versionId1，MD5(`mangameets/ja/1`)前8字节大端清除符号位=2561264003659474410。

| 行为 | 固定上游 | 本源消费与适配 |
|---|---|---|
| 热门 | comics/search.json sort=weekly_view_count、page/size20 | 同周榜、原page与total_page；通过included关系连接作品/封面/题材，原ID去重 |
| 最新 | episodes/latest.json page/size20 | episodes/latest实际缺少作品封面/题材关联；改用同站已核实comics/search?sort=last_episode_published_at，按真实最后一话发布时间返回完整作品卡片，避免逐卡请求详情。首批ID与章节更新流核对，不按标题猜作品 |
| 搜索 | keywords、sort、tag或genre | 固定上游旧参数genre实测被忽略；官网当前JS明确使用comic_genre，已实测两组有不同计数/作品。keywords与comic_genre/sort同一API请求，并对included真实题材再取交集。提供全部非Sexy题材及5种排序；本版未暴露自由官方tag输入，不冒称完整移植它 |
| 详情 | comics/dir_name.json | outline、authors、finished、comic_genre与image关系完整投影；locked或Sexy拒绝 |
| 章节 | comics/dir_name/episodes.json，sort_volume | 按真实sort_volume排序，不按标题数字；ID=作品dir_name/章节业务key，重排时不因顺序变化丢身份 |
| 阅读 | viewer.json的episode_pages.original_url | 当前作品+章节业务key核对归属，再读取sort_volume对应viewer；检查page_count和order_index连续，返回完整原有顺序 |
| 页图 | Cloudinary原图 | 仅官方res.cloudinary.com/damtwm3df/image/upload/路径，公开Referer与明确非AVIF Accept；f_auto在本请求下实测为WebP，不把扩展名当解码格式 |

章节UUID在Mihon依赖memo中的dir_name/sort_volume；Mihon存储作品URL是裸dir_name（网页链接才拼接/comics/）；只声明裸dir_name作品导入，不伪造旧裸章节UUID映射。单次阅读为详情/目录/当前章页表3次请求，不随页数增长；原图无加扰，无需处理器。

## Koma 调用链与运行时边界

SOURCE_INFO → runtime.rs SDK ABI → protocol.rs站点实现；port_support.rs为独立工具副本，没有改动既有源或共享模块。仅读取HTTP状态和bodyText，不依赖响应headers。设置只来自请求settings，没有宿主设置导入。

所有筛选在search消费；协商source_filter_search_without_query_v1，支持时useSearchForFilters=true，组scope=search；listings均supportsFilters=false，榜单忽略默认搜索筛选。args.page.cursor按原站页码读取，不把首页伪装为独立get_home。空筛选窗口保留真实nextCursor，不谎称已到末页。

get_pages只请求当前章节的目录/元数据及原站一次返回的完整页表，不逐页扫描HTML；get_image_request只处理指定图像，不预抓后续图片。正文均为公开非加扰JPEG/PNG/WebP，不需要wasm_image_v1处理器。图片保留原公开Referer/格式Accept，禁止外部URL、凭据、任意端口或AVIF。没有账号、购买、点赞等写操作；POST如无不声明。

五语localizedNames/presentation/source.description/栏目/筛选/设置/错误使用同一metadata目录。最低App1.5.5；最终包导入白名单以生产Koma的11个koma_host符号核对，禁止get_setting等未导出符号。ID/版本/零参description从最终包source_info复核。

图标原件和制作见ASSET_SOURCES.md；主代理实际打开原件、处理稿、最终包内图标浅深底64/128审图。未操作设备，App内呈现及普通阅读路径由用户后续真机QA确认。最终包WASM两部作品、两张封面和至少8张正文实网证据、未入围候选与并发保护快照见dist/wave-38/verification.json。
