# The Order of the Stick

《The Order of the Stick》是 Rich Burlew 创作的英语奇幻网络漫画。作品以火柴人画风呈现一支冒险队伍的经历，并以《龙与地下城》的规则和惯例构成叙事与幽默。

## 移植前的源码对照

Wave 86 调研固定核对了 [Kotatsu 4d1e521](https://github.com/KotatsuApp/kotatsu-parsers/tree/4d1e521aef7e4d9f41c65adda5e274509e93807c) 与 [Keiyoushi 3d10cf1](https://github.com/keiyoushi/extensions-source/tree/3d10cf18f29fa561364c51a82e153362402faee8) 的完整源树，未找到本站专用扩展。以[作者站归档](https://www.giantitp.com/comics/oots.html)作为目录与阅读的协议依据，按 [Koma 的运行时调用](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#调用路径和操作)接入。

- `get_listings → get_manga_list` 提供主线一张作品卡。空搜索返回该作品，非空词匹配作品名或公开原刊标题，结果单页完结。原站公开归档无需过滤、登录或设置。
- `get_manga` 按归档路径返回作品详情和官方归档横幅。
- `get_chapters` 在 `src/site.rs::episodes` 精确读取原刊链接，去重后按编号升序。每条原刊独立成章，以 permalink 为标识。章表保留 512 KiB SDK 缓冲并由 `ChapterResponse::ordered` 验证容量。
- `get_pages` 读取该原刊 HTML 的正文图。保留官方哈希文件名与原图格式。`get_image_request` 给正文图附原刊 Referer，封面附官网 Referer，两者使用 SDK 的普通 HTTP User-Agent。
- 封面 CDN 会拒绝部分默认 HTTP UA。旧宿主经 `get_image_request` 取完整请求头，支持封面 User-Agent 协商的宿主可直接使用作品卡中的完整描述。
