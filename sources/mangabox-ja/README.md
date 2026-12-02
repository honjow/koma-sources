# MangaBox（日语）

从日本手机漫画杂志起家的平台，原创连载能把反派注定一死的游戏剧本，翻成主角步步拆解死亡预告的悬念故事。 [原站资料](https://www.mangabox.me/reader/127460/episodes/) [原站资料1](https://dena.com/jp/news/004617/)

访问权限由出版社的阅读接口判定，收录范围见下方移植对照。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3：src/ja/mangaboxme/{build.gradle.kts,MangaBoxMe.kt,Dto.kt,Queries.kt}，以及现有koma_kadocomi_xor_processor（只复用，不修改）。上游name=MangaBox/lang=ja/versionId=1，MD5(`mangabox/ja/1`)前8字节大端清除符号位=1624494110013319952。作品、章节都用上游裸数字ID，图片按imageUrls顺序。

| 行为 | 上游 | Koma |
|---|---|---|
| 热门/最新 | GraphQL featured RankingSection/NewArrivalsSection完整数组，不分页 | 取相同真实栏目，热门短榜每页3项，其余15项，按完整有序数组分页，不重复首屏 |
| 搜索 | honshiMangas的title/searchKeywords | 同一完整目录进行标题/检索词匹配；新增真实栏目范围+原站/标题升降序筛选，与词取交集 |
| 详情/目录 | jsonrpc get_all_episodes_by_manga_id，withTags=1 | 作者、真实简介、genre/subgenre/original与完整episode列表 |
| 状态 | 无可靠完结状态；seriesExpiredDate是售卖期限 | 明确unknown，不用售卖期限伪造completed |
| 权限 | 站方episode/images返回404等表示不可读 | 映射chapter_locked；不尝试授权/租阅/购买，不伪造Cookie或账号 |
| 图片 | images响应imageUrls、mask；整文件一字节XOR | 复用已有koma_kadocomi_xor_processor，signed mask按u8编码两位hex；不新建处理器或修改旧包 |

本版是匿名读取契约：不提供账号偏好/购买和依赖本地日期的hide_locked开关，默认完整目录由站方读页接口权威决定可读性。不能据本机猜测付费可读时间。明确成人文字/题材会被拒绝；元数据不声称对所有未来图片做过人工审核。

## 随包还原与页表

metadata声明wasm_image_v1、minAppVersion1.5.5和imageProcessorCrate=koma_kadocomi_xor_processor。get_pages只读作品归属与一份指定章images JSON，直接生成完整表；URL fragment保留该章公开mask参数。get_image_request移除fragment并在协商source_required_image_decode_wasm_v1后返回requiredImageDecode，bytes为十六进制mask；封面不加还原。原图真实下载后必须执行最终包内处理器，再与独立一字节XOR参考的字节及像素逐项比较；不能仅用Python参考当WASM已通过。

## Koma调用链与通用边界

本源lib.rs声明身份，runtime.rs通过SDK导出→protocol.rs实现；port_support.rs为仓内已验证工具的独立副本。既有源与共享模块零修改。只读HTTP状态和bodyText，不读取响应headers。列表直接提供封面及Referer，不为封面额外拉详情。

所有筛选统一由search消费，旧空词请求与有词请求同样处理交集。get_filters 声明 scope=search、useSearchForFilters=false，热门和最新声明 supportsFilters=false。五语名称、简介、栏目、筛选、章节和错误显式从metadata投影；零参source_info固定英文基准。无独立首页，不把热门首屏伪装首页。

页表仅处理指定章的一份现有完整图片表，不进入章节前逐页取HTML/图片。get_image_request只处理指定原图；optional mangaUrl为source://时不参与解析，身份以mangaId/chapterId校验。

素材官方原件、处理与包内实图检查见ASSET_SOURCES.md；最终包WASM联调与12张正文×双Referer、PNG/WebP/JPEG像素/魔数/SHA证据在dist/wave-36/verification.json与根wave36_sol_report.md。没有操作设备，App书源列表真实显示需后续用户QA。
