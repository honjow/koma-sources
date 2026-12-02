# History of Hyrule (日本語)

梅洛拉整理的《塞尔达传说》日文出版漫画档案，按卷收录乱丸等作者的游戏改编作品与短篇。

## 移植前的源码对照

[原站目录](https://historyofhyrule.com/publications/manga_index_lang.php#japanese) · [固定版本的 Keiyoushi 上游](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/all/historyofhyrule/src/eu/kanade/tachiyomi/extension/all/historyofhyrule/HistoryOfHyrule.kt)。

上游按出版物类别检索，将各语种列为章节，并从 pages/ 枚举扫描图。本源只收录日文漫画索引中有正文的出版物。卡片标题可能链接英文版，catalogue 只取日本国旗所在链接。部分索引卡误用英文目录缩略图；23 个日文卷的资料页均以该卷 pages/cover.jpg 为正式封面，节选使用日文原站章卡。带 #japan 的十条链接定位到各国出版资料，实查只有封面或封底。

按单行本、漫画攻略与百科、书中节选浏览。搜索匹配馆藏标题及作者。详情保留 #info 和 #contrib 的出版与扫描资料，章节沿用日文卷目录身份。reader 按文件编号及字母后缀排序，封面在前、封底在后；同编号同后缀优先 JPEG。印刷页数与扫描图数量分别计算。Hyrule Historia 的日文选页器在 Manga 段仅列 017.html 和 019.html 两个跨页，分别展示 manga_1.jpg 至 manga_4.jpg，因此只列出四页节选。

BrowseViewModel 以 listingId 调用 get_manga_list，源内 browse 消费 args.page.cursor，完整目录后返回 hasMore=false，再请求第二页返回空列表。普通浏览无筛选，未声明独立首页、登录或设置。get_manga、get_chapters 使用列表返回的 mangaId；分章按原站顺序输出。ReaderPageSourceAdapter 和离线下载把页身份和 URL 传入 get_image_request。源内实现见 src/protocol.rs，ABI 出口与错误本地化见 src/runtime.rs。
