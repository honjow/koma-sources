# MangaRead.org

同一个英文书库里，既有适合回头补完的日本长篇，也有武侠修炼与异世界经营的更新，能在日漫、韩漫和国漫之间切换。

文案核对依据为站点的公开页面，取样 [原站](https://www.mangaread.org/)。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3：src/en/mangareadorg/{build.gradle.kts,MangaReadOrg.kt}，lib-multisrc/madara/Madara.kt与同族请求字段。上游name=MangaRead.org/en/versionId=1，MD5(`mangaread.org/en/1`)前8字节大端清除符号位=2681651342533848540，versionCode=3不是source versionId。

| 行为 | 固定上游/官网 | 本源 |
|---|---|---|
| 热门/最新 | admin-ajax madara_load_more，views/latest_update | 同字段与模板，page从cursor N转换为N-1；每页12，不把默认搜索order传进榜单 |
| 搜索 | vars[s]及标题/别名 | 本版标题关键词+题材/状态/排序的交集，不额外制造重复别名结果 |
| 排除成人 | 通用AdultFilter使用manga_adult_content NOT EXISTS | 实测该站字段存在且非成人值为no；NOT EXISTS返回空，改用!=yes，并排除smut/ecchi/hentai/mature/adult/doujinshi/harem分类 |
| 排除小说 | 有些老漫画缺chapter_type字段 | 采用“字段不存在 OR 值!=text”，不以必须存在该字段误杀旧漫画；详情再次检查Type/Tags |
| 详情 | summary区域 | title、author/artist、Status、genres、summary正文全部读取，非不必要留空 |
| 目录 | MangaAjax，部分已在详情文档 | 有完整wp-manga-chapter时直接读取，确实缺失才调用同作ajax/chapters；不扫描每话 |
| 阅读 | 当前章reading-content img | 全量当前章页表，保持源顺序，只接受HTTPS JPEG/PNG/WebP；不混入推荐/头像/广告 |
| 身份 | /manga/slug/与/manga/slug/chapter/ | work=slug，chapter=slug/chapter，保留n-a等真实business ID，不用标题数字重造ID |

安全条件由服务器查询与详情入口共同约束，不能通过清空筛选关闭成人排除。官网评论表单使用的Turnstile不参与匿名列表/读页；本版不提供评论登录/提交或绕过验证。实际核心路径直连与默认宿主UA均验证HTTP200。图片Referer必须是带尾斜线的`https://www.mangaread.org/`；无尾斜线会被站方防盗链规则替换成2172×724宣传横幅（虽然HTTP仍为200），不能当作正文通过。所有正文原图必须带/不带Referer双测，不以首页200代替阅读成功。

图标来自官网1039×197高清logo中左侧独立且完整197px的M徽记，保留原生像素，不放大32px favicon、不重排字母、不自绘。完整原件与徽记同时审图，见ASSET_SOURCES.md。

## Koma调用链与通用边界

本源lib.rs声明身份，runtime.rs通过SDK导出→protocol.rs实现；port_support.rs为仓内已验证工具的独立副本。既有源与共享模块零修改。只读HTTP状态和bodyText，不读取响应headers。列表直接提供封面及Referer，不为封面额外拉详情。

有关键词的 search 消费筛选并取交集。`get_filters` 返回 `useSearchForFilters: false`，筛选项为 `scope: search`，热门与最新栏目为 `supportsFilters: false`。五语名称、简介、栏目、筛选、章节和错误显式从metadata投影；零参source_info固定英文基准。无独立首页，不把热门首屏伪装首页。

页表仅处理指定章的一份现有完整图片表，不进入章节前逐页取HTML/图片。get_image_request只处理指定原图；optional mangaUrl为source://时不参与解析，身份以mangaId/chapterId校验。

素材官方原件、处理与包内实图检查见ASSET_SOURCES.md；最终包WASM联调与12张正文×双Referer、PNG/WebP/JPEG像素/魔数/SHA证据在dist/wave-36/verification.json与根wave36_sol_report.md。没有操作设备，App书源列表真实显示需后续用户QA。

原生只读请求若发生网络传输瞬断，最多重试1次；HTTP拒绝、429、服务器状态和解析失败不重试，取消优先。不是绕过访问限制。
