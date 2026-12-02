# NamiComi

拉美西语目录有情绪低落的超级英雄和酸甜的日常爱情，也有当地创作者把大学生活写成带悬疑色彩的独立漫画。

文案核对依据为按章节语言查询的 [NamiComi 目录](https://api.namicomi.com/title/search?availableTranslatedLanguages%5B%5D=es-419&hasAvailableChapters=true)，取样 `depressed-hero`、`pink-lemonade`、`dark-strange`。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。原件保留在 `dist/wave-41/evidence/upstream/`。精确计算键 `namicomi/es-419/1`，按 ExtensionPlugin.kt：站名小写 / 原语言码 / versionId，MD5 前 8 字节大端并 `& Long.MAX_VALUE`，sourceId **3720618907480183068**。

对应 `src/all/namicomi/NamiComi.kt`、`build.gradle.kts`、dto/* 与 ExtensionPlugin.kt。上游独立声明 es-419，非其他语种别名；复用已经过真机 QA 的匈牙利语 safe-only 适配架构，但源码独立保存，旧源零修改。

| 行为 | 固定上游与 Koma 消费 |
| --- | --- |
| 作品过滤 | /title/search；availableTranslatedLanguages[]=es-419、contentRatings[]=safe、hasAvailableChapters=true，types 仅 manga/comic/manhua/manwha，排除纯小说及非safe作品 |
| 排序与分页 | 上游 views / publishedAt，API offset=(cursor-1)*20；popular 与 latest 分离，默认搜索 sort 不影响 latest；当前探测约121部，第二页使用真实 offset 分页并与第一页去重 |
| 搜索/筛选 | title=q 与 publicationStatuses[]、排序/升降序服务端求交集；无词筛选沿相同API；本地过滤后空结果终止 |
| 标题/简介 | es-419 → en → 站方首个文本回退，不改作品真实语种与书名 |
| 目录 | /chapter?titleId=...&translatedLanguages[]=es-419，完整分页；gating/check 匿名授权，不把锁定话当免费；language=es-419，readingOrder 保持原站章节次序 |
| 页表/图片 | /images/chapter/{id}?newQualities=true 一次取得整章地址；get_image_request 仅白名单验证/Referer，不批量扫描整章单页文档 |
| 设置 | imageQuality_es_419 / showLockedChapters_es_419 / chapterOrder_es_419，仅请求 settings；保留旧源真机已验的默认值与范围 |
| 身份 | 独立 namicomi:es-419:、namicomich:es-419:、页面前缀，Mihon work/chapter 映射与同平台规则一致 |

5语简介基于本语种真实 safe 漫画《Un Héroe Deprimido》《Limonada Rosada》，不借用其他语种代表作。官网图标从 /es-419 首页独立提取，未以旧源来源说明替代本次原件核验。

## Koma 调用链与生产边界

`get_listings → get_manga_list(args.listingId,args.page.cursor)` 与 `get_filters → search(args.query,args.filters,args.page.cursor)` 分离；所有榜单为 `supportsFilters: false`，筛选项为 `scope: search`，`get_filters` 返回 `useSearchForFilters: false`。空结果强制终止游标，禁止宿主空页自动连翻。设置只从请求 `settings` 读取，不使用 get_setting。HTTP 只读状态和 bodyText，不依赖响应 headers。失败沿原协议错误码返回，瞬时网络错误最多一次重试。

交付运行的是最终 `.koma` 解出的 source.wasm，检查 koma_host imports 生产白名单。全套双 Referer 实图、像素参考、官方原件/包内图标审阅与保护快照在 `dist/wave-41/evidence/`；这不代表 App 真机验收，本次不操作设备。

现有 namicomi-es 固定 API es-es，而本源严格 es-419；固定上游 extLang 对 es-419 原样传递，对 es 才映射 es-es。两者 chapter language/前缀/设置完全独立，不合并对方目录。

## 可选元数据边界（设备201回归）

热门第5页实际包含无 `cover_art` 的《La Élite de Soria》（58YBrVrh）。封面、作者、标签是可选展示资料：没有封面 relationship，或所有封面的 fileName 缺失、null、空白时，统一输出 `cover: {"kind":"none"}`，保留作品和整页；有可用封面仍按 es-419 → en → 其他语种选择，不让空文件名遮蔽真实备用封面。缺失/null 的展示 relationships 视为空集合，作者/标签为空数组。核心 ID、safe/漫画类型、章节语言/所属作品和匿名 gating 校验不放宽。

真实投影在 `src/projection.rs`，网络及目录权限逻辑仍在 `src/protocol.rs`。`cargo test --locked -p koma_namicomi_es_419_source --test projection` 执行同一投影实现的原生回归，覆盖缺封面、空文件名、可用封面优先级、20条列表完整保留及必需身份/分级边界。最终包全部7页和逐作品详情/目录的实测证据见 `dist/wave-41/evidence/missing-cover-fix/`，不能将可选字段缺失改回整页 parse_error。
