# 四畳半漫画馆

四畳半汉化组公开发布的简体中文漫画阅读档案，包含连载、短篇和完结作品。原站为翻译组站点。漫画作者与译校署名归各作品。内容包含战斗和成熟题材，分级为 `suggestive`。

## 移植前的源码对照

在固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 未找到该站对应扩展。以[官网](https://tatamicomic.org/)声明及其[公开数据入口](https://tatamicomic.org/tatami-content.php)为依据，沿用 Koma 的通用传输和分组章节写法。

| Koma 操作 | 官网数据与映射 |
| --- | --- |
| 列表与搜索 | 对应 `serials`、`shorts`、`archive`，各栏目按作品 slug 聚合，保留站点顺序。空词可按栏目检索，关键词匹配作品名和署名，每页八条。 |
| 详情 | 采用合集标题与简介，采用首页展示图。可选封面缺失时返回无封面。 |
| 章节 | 从同一栏目和作品的连续发布条目中收集 `type=manga` 的章节。作品和章节 ID 包含栏目、作品及章节 slug，保留发布目录中的正序。 |
| 正文 | 已公开的 `readerCover` 在首位，其后原样采用 `images` 顺序。页数根据有效图片 URL 计算。 |
| 图片请求 | 只接受原站两处已核对的 HTTPS 图片路径，支持封面及正文直链。 |

以《在梦见小镇相见吧》和《Levius》核对多话聚合与阅读顺序。对于原站只有图片列表、没有单独读者封面的章节，第一页即列表首图。

`src/runtime.rs` 负责把宿主 `get_listings`、`get_manga_list`、`search`、`get_manga`、`get_chapters`、`get_pages`、`get_image_request` 交给 `src/protocol.rs`。列表从 `args.page.cursor` 读取页码，默认第一页，空页与末页不再发游标。独立检索使用 `args.query` 和 `args.filters`。筛选与栏目提供五种界面语言，空词筛选由宿主能力门控。公开阅读无登录或账号设置，也没有独立首页接口。
