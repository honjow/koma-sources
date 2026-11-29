# FoxTrot

Bill Amend 的《FoxTrot》以 Fox 一家的生活、校园和科技趣事为主题。本源收录作者官网免费公开的周日彩图及早期归档，每条为独立短篇，不包含新闻和书籍促销。

0.1.0 / en / nsfw=false / contentRating=safe / minAppVersion=1.5.5。每个条目是一则官方独立短篇，不把单篇声称为多话长篇。

## 移植前的源码对照

固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 完整树没有专属FoxTrot扩展；不捏造Mihon sourceId或其他站的identity。真实协议依据为作者官网公开的WordPress REST路由与本次en0样本，原件保留dist/wave-43/evidence/foxtrot-probes.json及http/；只读对照Koma SDK/port_support与tool runner的参数和响应，不改宿主。

| 行为 | 原站实证 | 本源消费与停止条件 |
| --- | --- | --- |
| 安全范围 | REST categories中3=Comics、4=News、141=Mini Collections | posts强制categories=3、categories_exclude=4,141；逐条再次验证类别，详情/目录/页表直入也不放宽；无新闻或书籍促销 |
| 目录 | /wp-json/wp/v2/posts + order/offset/per_page | browse；per_page=21，逻辑每页20，额外1条证明有后续。最后恰好20项也不会假next；不用headers或x-wp-total |
| latest/归档 | 官方按发表日期排列 | get_listings只列真实latest(desc)和archive(asc)，不虚构热门排行；浏览忽略搜索默认filters |
| 搜索+筛选 | REST search + after/before + order，categories同样强制 | search将关键词与年份边界在服务端相交；空词同路由；scope=search + feature(source_filter_search_without_query_v1)，supportsFilters=false |
| 年份 | /categories?per_page=100 中真实4位数字名 | filters只展示count>0年份；不把逗号categories的OR当AND，年份用after/before与Comics相交 |
| 详情 | title.rendered、content.rendered真实图的alt/段落、作者官网Bill Amend | project；缺cover/content/可选标题降级，不令整页错误；稳定post ID与安全类别必须有效；独立短篇status=completed |
| 章节/正文 | 每个post内容含完整独立漫画原图 | chapters单条；reader仅当前post GET，把正文实际图片原序全保留。无逐页HTML预扫；排除正文外广告，旧HTTP图片升级同域HTTPS已实测 |
| 身份/设置 | WordPress数字post ID | foxpost:ID / foxpost-ch:ID，保持原图顺序；没有无意义单话排序设置，get_settings返回空数组；无get_setting |

SOURCE_INFO/metadata→get_listings/get_filters→get_manga_list(args.listingId,args.page.cursor)或search(args.query,args.filters,args.page.cursor)→get_manga→get_chapters→get_pages→get_image_request。五语菜单/错误/名称与简介由同份metadata投影。HTTP只用status/bodyText；禁止响应headers依赖。所有空结果强制nextCursor=None。可选封面缺失为kind:none。无拼块/DRM/图片处理器；图片请求限foxtrot.com公开HTTPS并附Referer和非AVIF Accept。

最终包WASM全目录/边界回放与实图见dist/wave-43/verification.json。图标证据见ASSET_SOURCES.md及wave43_pkg_icons_review.png。本轮不操作设备、不提交或推送；物理en0通过不冒充其他运营商和真机QA。

## 普通HTTP客户端标识

物理en0对照同一REST URL与公网IP，旧工具默认Chrome125模拟UA返回403；curl默认与诚实的`Koma-Source-FoxTrot/0.1.0`均为200（证据foxtrot-ua-probes.json）。因此本源仅为普通API与图片请求明确标识此真实只读客户端；封面描述与get_image_request一致。它不设置或替换任何ArkWeb/验证页UA，不伪装桌面浏览器，不做403重试旁路、账号/挑战绕过。最终包需在此相同标识下重跑全量分页、native runner及物理en0实图。
