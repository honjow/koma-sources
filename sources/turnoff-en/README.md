# turnoff.us

Daniel Stori 的原创技术短篇，主题包括 Linux 命令、Git 子模块、操作系统和企业开发日常。公开漫画保留一篇内的全部页图。

## 移植前的源码对照

Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 中没有该站独立源。参考其 Hiveworks 公开目录、本地搜索、指定 reader 读取模式。本站实际协议为 Jekyll 官网首页提供的 `var pages` 字面路径数组和 `.post-list a.post-link` 标题；不执行网页脚本。首页静态链接只覆盖部分作品，不能当作完整归档。RSS 核对最新文章的真实路径和标题。

| 操作 | Koma 入口与适配 |
| --- | --- |
| 浏览与分页 | `get_manga_list` 按首页正式数组原序或反序，过滤、去重后以 `args.page.cursor` 每页取 9 条。空页结束 |
| 搜索 | `args.query` 匹配归档标题或去连字符的 slug。缺少首屏正式标题时用可读 slug 展示，详情读原标题。继续接受旧搜索请求的排序参数 |
| 内容范围 | 排除已核实的服装广告与性题材条目，读者仍可在作者官网自行选择。源内不枚举被排除内容 |
| 详情与目录 | `to:<slug>` 为独立短篇，作者按官网 about。每篇一个 `to-ch:<slug>` 章节，实际标题从文章读取 |
| 页表与封面 | `article.post-content` 的第一方 `/image/en/` 图片按 DOM 顺序投影。首页首篇及 RSS 中匹配的条目优先返回带请求头的 HTTPS 原图。RSS 含排除项时，最新第 2 页仅为缺失的第 10 篇尝试读取正文图。RSS 失败仍能浏览，缺图条目返回省略 headers 的 `#koma-cover`，由宿主按需解析 |

`get_filters` 的筛选列表为空。栏目按原目录加载，关键词匹配与旧请求参数仍由 `search` 处理。

源内同主机请求限额为每 250ms 6 次。最新首屏优先使用直链封面，减少进入列表后的逐篇解析和图片下载排队。

仅公共 HTTP GET，无账号设置。官网声明漫画为 CC BY-NC-SA 4.0，适配器自身代码许可证另见 LICENSE。官方标识来源见 ASSET_SOURCES.md。
