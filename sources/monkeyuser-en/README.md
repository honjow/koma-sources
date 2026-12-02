# MonkeyUser

写代码的人才懂的冷幽默，把备份失手、产品需求和人工智能的胡话画成几格，让每次技术事故都多一个笑点。 [原站资料](https://www.monkeyuser.com)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。年份和排序仅在关键词搜索中组合使用，沿用搜索的原有参数。

## 移植前的源码对照

固定Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`完整树未发现专属扩展。对照Hiveworks.kt/Filters.kt的匿名目录→指定页HTML→正文图流程，使用第一方公开JSON及HTML。不能冒认整个Hiveworks聚合Mihon ID，因此不编造identity.mihon。

| 行为 | 第一方/上游核对 | Koma入口与消费 |
| --- | --- | --- |
| 完整发现 | 官方搜索使用/index.json，真实url/title清单 | index()去重并保持原顺序，不猜作品/图片地址；缺title用稳定路径，坏身份跳过 |
| 栏目/分页 | JSON原序从新到旧，首项2025/button，尾项2016/project-lifecycle | latest原序、archive逆序；20项分页，空/越界next=None，不伪造人气榜 |
| 筛选/搜索 | 完整JSON书名与路径年份可做本地交集 | browse(search=true)消费args.query+filters.year/sort，一次JSON GET；筛选只随关键词搜索发送 |
| 详情 | reader实际title、同篇正文img的title/alt、实际/tags/链接 | details()一次reader，保留原图注与标签，未核实个人姓名不猜作者全名，以官方品牌署名；独立短篇completed |
| 章节 | 一个短篇一个公开reader | SDKtyped章节导出；单条position0，不把日期或标题当顺序；无无效排序设置 |
| 页表 | 同篇reader一次含全部图片 | get_pages只请求指定reader一次，限定同主机同/年份/slug/路径，排除logo、社交/商店图；不预扫其他作品 |
| 逻辑封面 | /reader/#koma-cover才可解析真实图片 | cover省略headers以防宿主快路下载HTML；get_image_request单页解析再附公开headers，非逻辑真实封面可以走快路 |
| 错误/设置 | 正式1.5.5公开ABI | 不依赖响应headers、无get_setting、设置只从输入JSON读取；无账号/付费/挑战解锁；网络错误最多重试一次 |

作品`mu:年份/slug`；章节`mu-page:年份/slug`。页ID附顺序号；原图PNG/JPEG/WebP/GIF按实际提供，不接受AVIF。缺封面kind:none、缺标签/作者不会让目录整页失败。真实索引中2023/advent-calendar已核实是JPEG漫画页，不因名称猜成纯视频/游戏而误删。

五语UI与简介来自metadata统一目录。官方logo原件与完整加工说明见ASSET_SOURCES.md；本地原件、工作稿、最终包浅深审图保留，App列表呈现留后续用户真机QA，本轮不操作设备。

验证：dist/wave-46/verification.json与wave46_sol_report.md；上游对照在dist/wave-46/evidence/upstream/。

全量289条官方索引的reader实测：9篇正文为空，另1篇保留未展开的Liquid图片路径且其明确路径HTTP404；本版只排除这10个已确认不可读的固定ID，不因普通缺封面或其他可选展示字段而删作品。具体ID与原始HTTP证据见dist/wave-46/evidence/monkey-reader-qualification.json。两篇错误Markdown图片地址按页面明确给出的同篇原图路径读取，不猜文件名；修复后额外做真实图片下载。

最新首屏额外读取一次官方首页，直接复用已展示的真实图片作封面；不会为列表逐篇预扫reader。归档和未命中的逻辑封面仍不带headers，由按需get_image_request解析。

原图逐项下载又确认2016/buildings-built-like-software页面发布的20-architecture.png持续HTTP404，连同上述10篇不可读正文共排除11个固定ID；不猜测替代文件名。剩余278篇的原图通过独立下载/解码资格核验，预审中一次503有双Referer重查记录，最终包样本另重新下载验收。
