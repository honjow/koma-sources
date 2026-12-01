# COMICメテオ

Flex Comix 的 [COMICメテオ](https://kirapo.jp/meteor)发布《邪神ちゃんドロップキック》等漫画。源只收录官网允许匿名阅读的章节。部分作品有成熟题材，分级为 suggestive。

## 移植前的源码对照

固定 Keiyoushi 提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 `src/ja/comicmeteor` 是覆盖 Kiraboshi 所有品牌的实现。Koma 将本源限制在 COMICメテオ 标签，现有 `comicpolaris-ja` 的作品路径与本源互斥。采用同一个 ptimg 处理器。本源不重复声明门户的 Mihon ID。[上游源码](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/ja/comicmeteor)

| 行为 | 上游与 Koma 对照 |
|---|---|
| 目录 | `/titles?label=meteor` 的 HTML 加一次 `api/title-list` 续页构成有限书目。Koma 保留原站顺序，每次返回最多 20 条。近期更新仅来自 `/meteor` 的品牌书目。 |
| 搜索和筛选 | `/search?word=...` 及实际续页响应限制为 `/meteor/titles/`。默认范围和顺序均接受缺省或 `""`，同样支持近期范围、倒序和关键词交集。 |
| 封面 | 目录里是 AVIF 缩图。用已有 ABI 的图片请求操作从详情页解析官方 JPEG，详情本身也直接提供此 JPEG。 |
| 详情、章节 | 详情读取标题、作者、摘要及标签。章目录接受 `/pt/meteor/<work>/<episode>/viewer` 免费入口，排除未开放章节。按已核对的章序生成阅读位置。 |
| 页图 | `get_pages` 只访问一次 viewer，返回有序的 `data-ptimg` 页地址。实际图片请求才访问单页 JSON，解码由包内 `koma_polaris_ptimg_processor` 完成。 |
| 首页与设置 | 默认进入书目。SDK 的 `get_home` 返回 `unsupported`，没有账号或设置。 |
