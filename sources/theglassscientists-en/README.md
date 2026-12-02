# The Glass Scientists

《The Glass Scientists》是 Sage Cotugno 创作的英语历史奇幻网络漫画。作品以维多利亚时代的伦敦为背景，借用《化身博士》等文学作品中的人物，描写亨利·杰基尔与一群科学家的经历。[作者建议读者年龄为 13 岁以上](https://www.theglassscientists.com/about)。

## 移植前的源码对照

Wave 86 调研固定核对了 [Kotatsu 4d1e521](https://github.com/KotatsuApp/kotatsu-parsers/tree/4d1e521aef7e4d9f41c65adda5e274509e93807c) 与 [Keiyoushi 3d10cf1](https://github.com/keiyoushi/extensions-source/tree/3d10cf18f29fa561364c51a82e153362402faee8) 的完整源树，未找到本站专用扩展。[Hiveworks 的上游实现](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)使用的正文容器在本站同样可用。英语归档使用章卡与页行，按 [Koma 的运行时调用](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md#调用路径和操作)接入。

- `get_listings → get_manga_list` 提供英语正篇一张作品卡。`get_manga` 返回作者、简介和第一章官方封面。空搜索返回该作品，非空词匹配作品名或归档章标题，无下一页、筛选、登录和设置。
- `get_chapters` 在 `src/site.rs::archive` 从[英语归档](https://www.theglassscientists.com/comic/archive)读取章卡与逐页编号。章首按第 0 页，I 章到 `page-23`，`page-00` 是 II 章封面。由原图文件名和前后页核对确认，`page-30-9` 归 XII/30，归档已归位时同一链接只计一次。`page-16-19` 归 XVIII/17，保留 XVIII/16 的 `page-16-18`。三个指定站务插页排除，其余编号必须连续。
- `get_pages` 返回修正后的完整章内 permalink 页表。每次 `get_image_request` 只读对应原站阅读页的 `#cc-comicbody img`，返回正文原图地址、阅读页 Referer 与 SDK 的普通 HTTP User-Agent。
