# Savage Chickens

黄色便签上的小鸡一本正经地说怪话，机器人和上班族也跟着出场。几笔简线就把办公室琐事画成冷面笑话。 [原站资料](https://www.savagechickens.com)

**v0.1.2 栏目与搜索。** 栏目直接进入原目录。角色或题材、年份和排序仅在关键词搜索中组合使用，沿用搜索的原有参数。

Doug Savage 从2005年起创作的便利贴漫画，以鸡、机器人和办公室生活的冷幽默见长。本源收录官网Cartoons及原作附记，排除新闻、动画、幕后、Extras和Mailbag文章，以及站方明示Profanity/Sex/Sexy/Porn/Nudity标签的内容。

0.1.0 / en / nsfw=false / safe / minAppVersion=1.5.5。

## 移植前的源码对照

固定 Keiyoushi extensions-source `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，完整树未发现本站专属扩展。对照 `SandraAndWoo.kt` 的ComicPress正文与章节模型，以及仓内已验WordPress公开REST合同，按本站公开API/HTML适配；不编造独立Mihon sourceId。原件/树与SHA在 `dist/wave-45/evidence/upstream/`。

| 行为 | 实网与固定上游对照 | Koma消费 |
| --- | --- | --- |
| 收录 | /wp-json/wp/v2/categories确认3=Cartoons，子分类含Aliens/Timmy Tofu/PROD3000等 | safe_post()要求Cartoons，固定排除误分类的19083（电子书获奖公告）/4614（外链出版商文章）及明确粗口/性/裸露标签1099/362/319/145/1958，排除8/5/68/69/2555/102（新闻/幕后/动画/Extras/Events/Mailbag）；详情/章节直入同样检查，明确纯video/iframe且无图片不作为漫画 |
| 列表 | REST posts + date/order | get_listings为真实Latest(desc)/Archive(asc)，无虚构popular；21条探测、20条输出，offset=(page-1)*20；不用响应headers算总页数 |
| 空页 | 本页可能因明确视频范围过滤为空 | list_out必强制next=None，禁止宿主连续空翻；缺cover/author/tags不当作整页错误 |
| 搜索 | 原站REST search、after/before、order | 关键词、年份、排序、角色题材全部服务端交集，条件仅在关键词搜索界面显示 |
| 题材分类 | 官方真实Cartoons子类 | 提供Aliens29、Timmy Tofu4、PROD300017、Cat Adventures2254、Dog Adventures3610、Little Chicken1972六项及全部。WP categories逗号是OR；选子类时只传该子类，safe_post仍核查Cartoons父类边界，不误当AND |
| 详情 | title/content/excerpt/_embedded作者和分类标签 | 原文标题/附记保留，Doug Savage署名，单则漫画status=completed不等于全站停止更新；缺文本退标题，缺图kind:none |
| 章节/页表 | 每篇独立便利贴漫画，合集可能多图 | 一篇一话；get_pages只取当前post一次，从实际content内取本站/wp-content/uploads与早期/images/原图（包括2005年Welcome的大小写敏感Chickens_welcome.jpg），过滤远端UI/emoji和非JPEG/PNG/WebP，不预扫其他篇 |
| 封面 | REST content直接给出真实第一张图 | cover带公开headers可用宿主直接图片快路；get_image_request返回同一实际图片及公开Referer，不涉及逻辑HTML封面 |
| 设置/身份 | 无无意义章节排序设置 | get_settings=[]；作品sc:POST_ID，章节sc-page:POST_ID；没有其他站点的数值ID黑名单残留 |
| 宿主 | 1.5.5正式ABI | 无get_setting、无响应headers依赖、无账号/WebView/未知MIME body，无图像解扰 |

此源只为本站独立新增，不改动Poorly Drawn Lines、Buttersafe或任何共享模块。官方原生100px Cartoons双鸡标识直接转存PNG，不放大16px favicon；见ASSET_SOURCES。UI/源简介为简中、繁中、英、日、韩五语；原作内容保持英文。

最终验收应沿实际包WASM检查全量分页、两组类别/年份与关键词交集、可选字段缺失、真实图像头/尺寸/SHA。报告为 `wave45_sol_report.md` 和 `dist/wave-45/verification.json`。不以本地通过冒充真机QA，不操作设备。

全目录巡检发现的两条误分类资讯不按“缺封面”任意丢弃，而是在/posts统一服务端exclude以保留分页完整性。五个明示标签采用tags_exclude固定排除，详情和章节直入也核查tags数组；这不是可关闭的成人设置。标签缺失作为可选展示字段不让整页失败。
