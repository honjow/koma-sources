# Girl Genius

菲尔·福格利奥和卡娅·福格利奥创作的英语奇幻漫画。官网的卷与场景索引用于归档，卷内沿官网顺序阅读。Studio Foglio 建议青少年及以上读者阅读，提示暴力、偶尔的性暗示或粗口，对应 `suggestive` 和 `nsfw: false`。[Studio Foglio 官方问答](https://www.girlgeniusonline.com/aboutus.php)

## 移植前的源码对照

调研以 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c`、Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 排重，两个固定版本均无本站专用扩展。目录取自作者站的 `select[name=date]`；页面导航、书签日期、图片分别取 `#topnext`、`#savebookmark`、`#comicbody img[alt=Comic]`。宿主请求对照 [Koma 源运行时 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md)、[宿主页表入口](../../../Koma/entry/src/main/ets/model/SourceChapterPageHydrator.ets) 和 [逐页图片入口](../../../Koma/entry/src/main/ets/model/ReaderPageSourceAdapter.ets)。[官方卷与场景索引](https://www.girlgeniusonline.com/comic.php)

| 宿主操作 | 书源实现 |
| --- | --- |
| `get_listings`、`get_manga_list` | “按卷浏览”从卷一按官网卷首日期排下去，按 `args.page.cursor` 每页 12 卷。“最新一卷”取当前末卷。 |
| `search` | 忽略大小写查作品名、卷名和场景标题。找到场景时返回相应卷，卷详情列出其中各场景。 |
| `get_manga`、`get_chapters` | 卷 ID 为 `volume:<卷首日期>`，章 ID 为 `scene:<场景首日>`。原站重复日期只保留一章，卷首或番外标题在有独立日期时保留为章节，原站错序的选项按实际导航日期顺序归档。 |
| `get_pages` | 逐步沿 `#topnext` 列出页面日期，在下一场景或下一卷首日前停止；末场止于官网最新一页。书签日期用于识别错误回退，日期不前进、跳过已知边界、超过 256 页均明确报错。 |
| `get_image_request` | 根据宿主传入的页 ID 与站内阅读页地址解析唯一正文主图，并把同源 HTTP 地址提升为 HTTPS。封面采用官方首场首图。 |

官网索引的 `20250412`（Get Outta Town, You）直达返回无漫画。实际导航 `20250411 → 20250414 → 20250416`，4 月 14 日页面仍选中 Drink Your Tea，因此只排除此失效索引项并保留 4 月 14 日正文。原站把 Cats, the Non-Musical. 的部分标题误放进日期属性。按实际可达的 `20210331` 恢复这一场景。

官网归档只给出场景起点。进入章节时沿页面导航取得完整页身份，实际图片地址由宿主按需逐页取得。末场会随原站继续积累正文页，初次获取页表随该场页数增加。到卷尾后从目录进入下一卷。本站没有账号、设置、全文或筛选入口。
