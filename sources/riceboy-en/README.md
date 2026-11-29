# Rice-Boy.com

Evan Dahm 的原创奇幻漫画官网，免费阅读《Rice Boy》《Order of Tales》《Vattu》及连载中的《3rd Voice》。本源保持四部原作和各自的公开逐页目录，不收录商店、Patreon或购买PDF。

0.1.0 / en / nsfw=false / safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。完整树未发现 Rice-Boy.com 专属扩展，不能编造独立Mihon sourceId或冒认整个Hiveworks聚合ID。参照固定 `Hiveworks.kt` 的站内归档→单页HTML→正文图片模式，本站请求以作者第一方HTML为准；固定源码、树与SHA留在 `dist/wave-45/evidence/upstream/`。

| 行为 | 第一方/上游依据 | Koma接口与实现 |
| --- | --- | --- |
| 书目 | 作者首页真实四部作品链接；/about.php明确可免费在线完整阅读 | books()解析实际首页链接，仅接入rb/oot/vattu/3rdvoice，不把画廊、商店、PDF当漫画 |
| 栏目 | 四部作品有三部完成、一部连载，不存在人气榜 | get_listings提供作品目录/连载中/已完结；不伪造Popular/Latest，列表每页2项，空页next=null |
| 搜索/筛选 | 书名、作者、原作说明及已核实连载状态 | search本地书目交集，status+sort；不是正文全文检索。useSearchForFilters受source_filter_search_without_query_v1门控，scope=search，listings不消费默认搜索筛选 |
| 详情 | 各书官方介绍：rb/oot/vattu已finished/completed，3rdvoice ongoing | 作者Evan Dahm、原站介绍、Fantasy/Graphic novel、真实主页和封面；缺封面kind:none |
| 目录 | 各书index.php?c=...实际编号链接 | get_chapters仅取该书目录一次；只接收同书index.php的c参数，去重，忽略数字标签的art/及场景评论链接，不猜连续页区间；每200条分页 |
| 顺逆序 | HTML书目顺序 | 从v.settings.chapterOrder_riceboy读取asc/desc，默认asc；反转展示保留原始readingOrder，不调用host::get_setting |
| 页表 | 原站单个编号reader的正文图片 | get_pages只请求指定reader一次，正文限定同书根目录的JPEG/PNG/WebP，排除导航site/与画廊art/；绝不逐页预扫全书 |
| 图像/封面 | 首页有真实作品图，reader有真实原图URL | 封面直接图片及公开headers可走宿主快路；get_image_request限制官网图片路径并附公开Referer，不返回HTML body/未知MIME |
| 运行时 | 生产1.5.5公开ABI | 不依赖响应headers，无账号、web-fetch或图片处理器；未知导入/AVIF不放行 |

作品ID `riceboy:rb|oot|vattu|3rdvoice`；章节ID `riceboy-page:作品:c原编号`，保留原站前导零，页ID附顺序号。现有宿主从 `args.page.cursor` 传数字页码，空结果/越界均终止分页。若目录或原图路径改变、出现付费限制，返回明确错误，不猜图址或越权读取。

五语UI来自metadata统一目录，零参info为固定英文基准；书名/原作介绍保持英文。图标是首页明确使用的作者Knifebeetle发行标识，非Rice Boy封面、非伪造方形字母；见ASSET_SOURCES。原件/处理稿/最终包审图在本地完成，App呈现由后续用户指定真机QA，本轮不操作设备。

验证使用最终`.koma`中的WASM、无响应headers的真实en0宿主与生产imports白名单；交付报告为根目录`wave45_sol_report.md`和`dist/wave-45/verification.json`。
