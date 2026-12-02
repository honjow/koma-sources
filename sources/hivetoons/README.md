# Hive Toon

街头群架、校园身份反转，还有拳拳到肉的江湖武斗。这里的英文韩漫连载适合喜欢硬派动作和灰色人物的读者。

文案核对依据为站点的公开页面，取样 [原站](https://hivetoons.org/)。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3：src/en/hivescans/{build.gradle.kts,HiveScans.kt}及lib-multisrc/iken/{Iken.kt,Dto.kt,Filters.kt}。上游name=Hive Scans，lang=en，versionId=2，pkgName=en.infernalvoidscans（不是计算键）。MD5(`hive scans/en/2`)前8字节大端清除符号位，sourceId=6311653253665366075。当前官网品牌为Hive Toon，不能用新显示名重算来源ID。

| 行为 | 固定上游 | 当前网站与本源消费 |
|---|---|---|
| 列表 | Iken api/query，totalViews/lastChapterAddedAt | 当前SSR /series?sortBy=popular/latest_chapters，真实page分页；旧接口形状已改变，不能照搬未知参数 |
| 筛选 | orderBy/orderDirection/genreIds、状态/类型 | 当前genres/seriesStatus/sortBy；取实测题材Drama/Fantasy/Shounen/Action/Martial Arts，和关键词取交集 |
| 详情 | post author/status/postContent/genres | SSR h1、dl的Author/Status、itemprop description/genre；不依赖执行页面JS |
| ID | manga slug#databaseId；chapter /series/slug/chapterSlug#id | 从已取SSR标量id/slug对象只解析身份常量，原样保留业务ID；不执行JS或附带analytics/updateViews写请求 |
| 章节 | 完整章节列表，付费标记，默认隐藏锁话 | 首屏DOM仅显示25条，读取同一SSR中的完整章节标量表，不以25条可见卡截断目录；保留正式目录并由原站读页返回实际权限，不绕过付费；可读/锁定页均实测 |
| 阅读 | chapter.images按order顺序 | 当前章HTML已含完整ordered img；只取含Page标识的正文，排除封面与推荐图 |

不移植账号、付费、永久锁话绕过或网站流量计数。Koma固定匿名阅读范围；上游showLocked等账户偏好本版未开放，默认目录保留真实条目，可读性仍由原站决定。详见protocol.rs各operation对应函数。

## Koma调用链与通用边界

本源lib.rs声明身份，runtime.rs通过SDK导出→protocol.rs实现；port_support.rs为仓内已验证工具的独立副本。既有源与共享模块零修改。只读HTTP状态和bodyText，不读取响应headers。列表直接提供封面及Referer，不为封面额外拉详情。

有关键词的 search 消费筛选并取交集。`get_filters` 返回 `useSearchForFilters: false`，筛选项为 `scope: search`，热门与最新栏目为 `supportsFilters: false`。五语名称、简介、栏目、筛选、章节和错误显式从metadata投影；零参source_info固定英文基准。无独立首页，不把热门首屏伪装首页。

页表仅处理指定章的一份现有完整图片表，不进入章节前逐页取HTML/图片。get_image_request只处理指定原图；optional mangaUrl为source://时不参与解析，身份以mangaId/chapterId校验。

素材官方原件、处理与包内实图检查见ASSET_SOURCES.md；最终包WASM联调与12张正文×双Referer、PNG/WebP/JPEG像素/魔数/SHA证据在dist/wave-36/verification.json与根wave36_sol_report.md。没有操作设备，App书源列表真实显示需后续用户QA。

原生只读请求若发生网络传输瞬断，最多重试1次；HTTP拒绝、429、服务器状态和解析失败不重试，取消优先。不是绕过访问限制。
