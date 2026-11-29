# Bad Machinery

John Allison 作者官网的公开故事归档，包含《Circus Windows》《Author Unknown》《Solver》及其他连作和作者附记。仅接入本站公开comic路径；原版书店、Patreon提前阅读与其他漫画网站不在范围内。

0.1.0 / en / nsfw=false / safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，完整树没有本站专属扩展。对照 `SandraAndWoo.kt` 的ComicPress正文容器与 `Hiveworks.kt` 的作者站归档模式后，按本站第一方ComicPress/Comic Easel接口适配；不编造专属Mihon ID，不冒用全站聚合Hiveworks ID。固定源与对照证据留于 `dist/wave-45/evidence/upstream/`。

| 行为 | 第一方/参照依据 | Koma接口与实现 |
| --- | --- | --- |
| 故事发现 | 首页select#chapter，/stories/给出Circus Windows/Author Unknown/Solver说明 | stories()沿实际option生成目录，父标题和首个子故事URL相同时保留最后叶子名去重；不把SOLVER和Circus Windows重复当作品 |
| 栏目 | 原站是按故事的连载归档，无人气数据 | get_listings只声明真实作品目录，每页8部；不把菜单逆序伪装Latest |
| 搜索/排序 | 官方故事标题及作者 | search限书目标题/John Allison，本地site/reverse/title排序与关键词交集；空词筛选门控、scope=search、supportsFilters=false，空页终止 |
| 详情 | 原篇作者附记、所属taxonomy与归档最新一条标题 | get_manga保留作者John Allison与真实附记，缺时用已核实平台说明；只有最新标题明确CONCLUDES才标completed，否则unknown，不将存档等同完结 |
| 章节 | 原篇article.type-comic中的.comic-chapter a，再到真实chapter taxonomy | get_chapters取当前故事引导页一次+该taxon指定分页一次，不扫全故事。ASC/DESC由原站order参数执行；从entry-meta实际发布日期生成稳定readingOrder，无日期时保留0而不猜日期 |
| 目录边界 | 原站a.next.page-numbers | 非空且确有next才返回下一游标；不会items=[]却有next；分页cursor从args.page.cursor读取 |
| 正文 | 指定reader的#comic img | get_pages仅抓指定reader一次，完整收集此容器实际JPEG/PNG/WebP/GIF图片（Pilot的官方GIF题页保留原格式）；广告/品牌图/侧栏不混入，不批量预扫其他页 |
| 图片路由 | 原站img引用i0.wp.com代理；相同/wp-content/uploads/原件在本站公开200 | origin_image()只对精确官方代理路径剥离/badmachinery.com和缩放查询，还原本站实际原件。并非替代镜像、伪造UA或账号绕过；官网源图已独立下载验证 |
| 封面分流 | 目录没有全部首篇图片，需要单篇懒解析 | URL为原篇#koma-cover；cover必须没有headers，强制宿主进get_image_request；解析#comic后真实原图请求才附公开headers。详情与列表采用同一规则，绝不让宿主把HTML当图片 |
| 生产ABI | min1.5.5 | 设置只读v.settings.chapterOrder_badmachinery，默认asc；无get_setting、响应headers、WebView会话、图片还原处理器 |

作品 `bm:首篇slug`，章节 `bm-page:作品slug:正文slug`。目录仅含官网菜单的独立公开故事，没有自动跳到scarygoround其他站、付费书或Patreon内容。未知作者/封面/标签不让单条或整页失败；无图返回kind:none，正文缺失则chapter_unavailable。

五语资料从metadata同目录投影；图标为官网head实际声明的原生512px site icon，不用Weebly或WordPress通用占位标。ASSET_SOURCES记录官网URL和完整工艺。最终包WASM须验证逻辑封面不带headers→解析→官网图片实际下载的完整调用链，不能仅验证一个正文直链。

本轮只在本地WASM/物理en0验收，不操作设备；真机QA另行进行。报告：`wave45_sol_report.md`和`dist/wave-45/verification.json`。
