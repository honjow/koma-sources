# Digger

一只务实的袋熊挖进陌生神殿，卷入神祇和影子的纠葛。厄休拉弗农用黑白线条画出这部冷幽默十足的雨果奖奇幻长篇。 [原站资料](https://diggercomic.com/)

原刊主线已完结。

当前筛选面板为空。搜索仍接受旧请求传入的单项参数，以兼容既有预设。

## 移植前的源码对照

Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 固定树未找到 Digger 独立扩展。以[官网首刊](https://diggercomic.com/blog/2007/02/01/wombat1-gnorf/)、[章节标签](https://diggercomic.com/wp-json/wp/v2/tags?search=chapter&per_page=100&_fields=id,name,slug,count)和 WordPress 公开归档为协议依据。WordPress 分区 Comic 的 ID 为 3，以十二个章节标签确定原刊范围。逐一查看缺少标签的条目后，把三张属于故事的原刊页按日期插回对应章节。

| 行为 | Koma 与上游对应 |
| --- | --- |
| 目录和封面 | `get_manga_list` 提供单部长篇，封面使用首刊原图，直接请求第一方 HTTPS |
| 搜索和筛选 | `search` 过滤作品名、作者、简介和完结状态，旧请求仍可传入完结状态。越过第 1 页的游标返回空结果 |
| 章节 | `get_chapters` 以官网原刊章标签编号作为稳定 ID，`settings.chapterOrder_dg` 控制显示方向，`readingOrder` 保留正向阅读位置 |
| 页表 | `get_pages` 按章请求 `/wp-json/wp/v2/posts`，限定 `categories=3` 与章标签，按原刊时间前后排列。只获取 permalink 字段，并补入经原图核实的第 10、11、12 章漏标页。独立博客、奖项公告及未归入章内的插图保留在官网 |
| 阅读 | 页表保留原刊地址。需要某页时 `get_image_request` 打开该页并解析 `#comic` 中的第一方 `/comics/` 原图。无需登录、付费或解密 |

官网图标原件与处理依据见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
