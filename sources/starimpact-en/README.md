# Star Impact

杰克·麦基创作的英语拳击网络漫画，讲述阿斯特戴上失踪偶像的拳套参赛的故事，章节间穿插客座漫画。

## 移植前的源码对照

[原站目录](https://www.starimpactcomic.com/comic/archive) · [固定版本的 Keiyoushi 上游](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)。

原站 Archive 以 Prologue、正篇与 Guest Comics 为顶层故事组，每组的卡图、标题、起始页及锚点定义一个栏目和对应作品。上游 Hiveworks 从出版方目录选作品，从站点 select[name=comic] 取页链接；这里直接读取作者站的 Archive，保留其卷章边界。搜索匹配卷章名、作品名或作者。详情使用所在故事组的卡图。

reader 一次请求 Archive，在本章首项和下一章首项之间切分 option.value，末章读到末尾。image_request 每次只请求所选页的 HTML，提取 img#cc-comic 的 src。直接封面请求沿用图片地址。原站不规则拼写原样保留。

BrowseViewModel 以 listingId 调用 get_manga_list，源内 browse 消费 args.page.cursor，完整目录后返回 hasMore=false，再请求第二页返回空列表。普通浏览无筛选，未声明独立首页、登录或设置。get_manga、get_chapters 使用列表返回的 mangaId；分章按原站顺序输出。ReaderPageSourceAdapter 和离线下载把页身份和 URL 传入 get_image_request。源内实现见 src/protocol.rs，ABI 出口与错误本地化见 src/runtime.rs。
