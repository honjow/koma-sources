# MANHUACUBE

随安乐活的原创漫画合集，收录《异种族相亲档》《瓶中女巫》以及《盘古》等短篇。

## 移植前的源码对照

[Keiyoushi 固定版本](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的 Kotlin 和 Gradle 文件未发现此站。以作者官网的服务端 HTML 与 Next Flight 数据为参考。

| 原站行为 | Koma 适配 |
| --- | --- |
| [首页](https://lehuo.art/) 分长篇和短篇两区，桌面和移动各重复一次卡片 | `browse` 用作品原生路径去重，保留分类与封面。分页每页 9 个，按条件筛选后决定末页 |
| 没有独立搜索接口 | `search` 在公开目录按标题匹配，支持长短篇交集、空词和倒序 |
| [长篇详情](https://lehuo.art/comic/6) 含标题、状态、简介及章节数据，短篇详情和阅读共用页面 | `details` 读取实际字段。`chapters` 将长篇目录由最新优先转为阅读顺序，短篇为单章 |
| [长篇阅读](https://lehuo.art/comic/6/read/ch03) 和[短篇阅读](https://lehuo.art/post/20) 的 Flight 数据含完整图像数组 | `reader` 按原站顺序返回公开图像。`image_request` 只接受本站图片目录，无加密、登录或付款调用 |

作品 ID 使用 `comic/<id>` 或 `post/<id>`，章节 ID 保留原生阅读路径。有题材可能涉及成熟主题，分级为 `suggestive`。
