# Maliki

Souillon 创作的法语网络漫画。每篇法语公开条漫对应一部作品和一章。[作者站条漫归档](https://maliki.com/strips/)

## 移植前的源码对照

调研以 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c`、Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 排重，两个固定版本均无本站专用扩展。访问逻辑沿用作者站 WordPress 模板 `.archiveStrips--content`、`.wp-pagenavi` 和 `section.singleContent--strip`，宿主请求及返回形状对照 [Koma 源运行时 ABI](https://github.com/honjow/Koma/blob/master/docs/source-runtime-abi.md)、[宿主章节入口](../../../Koma/entry/src/main/ets/model/SourceChapterListResolver.ets) 和 [宿主页表入口](../../../Koma/entry/src/main/ets/model/SourceChapterPageHydrator.ets)。

| 宿主操作 | 书源实现 |
| --- | --- |
| `get_listings`、`get_manga_list` | “全部条漫”从法语 `/strips/` 进入，按 WP-PageNavi 的下一页链接返回和消费 `args.page.cursor`。 |
| `search` | 将 `args.query` 编码成原站 `s` 参数并固定 `post_type=strips`，与归档共用条目解析和分页规则。 |
| `get_manga`、`get_chapters`、`get_pages` | 作品 ID 为官网 slug，章节 ID 为 `strip:<slug>`。三个入口直达 permalink 并检查 `form.post-password-form`。正文仅取漫画容器中的同站上传图片，保持 DOM 顺序。 |

目录与搜索排除标题有 `Protégé` 前缀的条目。保护状态改变后，直达入口仍以密码表单为准。翻译页、博客、推荐及前后篇缩略图不进入正文。本源无登录、设置或额外筛选入口。
