# El Goonish Shive

《El Goonish Shive》是 Dan Shive 于 2002 年开始发表的英语网络漫画，讲述一群青少年的日常生活与超自然经历。作者官网还收录短篇栏目 EGS:NP 和以独立漫画、速写为主的 Sketchbook。[作者建议读者年龄为 13 岁以上](https://www.egscomics.com/faq)。

## 移植前的源码对照

Wave 86 调研固定核对了 [Kotatsu 4d1e521](https://github.com/KotatsuApp/kotatsu-parsers/tree/4d1e521aef7e4d9f41c65adda5e274509e93807c) 与 [Keiyoushi 3d10cf1](https://github.com/keiyoushi/extensions-source/tree/3d10cf18f29fa561364c51a82e153362402faee8) 的完整源树，未找到本站专用扩展。[Hiveworks 的上游实现](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)使用归档下拉和正文容器，同样的 HTML 入口在 EGS 可用。Hiveworks 将下拉项映射为单话，本源用原站子章标题划分故事段，具体合同对应 [Koma 的运行时调用](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#调用路径和操作)。

- `get_listings → get_manga_list` 以三份官方归档分别提供一张作品卡。`get_manga` 返回该栏目的信息与首条原图封面。空搜索浏览全部三栏，非空词匹配栏目或子章标题，无下一页、筛选、登录和设置。
- `get_chapters` 在 `src/site.rs::archive` 从 `select[name=comic]` 建立栏目页序。顶层栏目标题可能指向中段，只用真实子章起点分段，按选项索引切分半开区间。`/egsnp/archive` 是 EGS:NP 的独立归档。`/np/archive` 会返回正篇。
- `get_pages` 用该章区间生成按序的 permalink 页表。每次 `get_image_request` 只读取对应原站阅读页的 `#cc-comicbody img`，相对地址按阅读页解析，正规化历史 `..` 路径，并返回干净的 Referer 和 SDK 的普通 HTTP User-Agent。
