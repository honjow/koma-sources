# Drive

## 原站与宿主对照

[New Reader](https://www.drivecomic.com/new-reader/) 提供详情介绍。作品和五幕标题可作本地关键词搜索。五幕按主线顺序进入[站方归档](https://www.drivecomic.com/acts/act-1/)，早读和附篇使用独立入口。每幕从归档读取真实 permalink，包含历史数字路径；`get_pages` 保留该顺序，并为[首幕末页](https://www.drivecomic.com/comic/act-1-pg-181/)的第二张英语图分配独立页身份。

ReaderPageSourceAdapter 用页 ID 与 permalink 调用 `get_image_request`。该操作只访问一篇正文，从 `#unspliced-comic .default-lang img` 取英语大图，并排除 GIF 占位。首幕官方幕终卡从同一容器取得，不需要在页表生成时逐篇访问正文。

封面和正文请求使用 SDK 的普通 HTTP User-Agent。实网对照中，站点图像 CDN 对 urllib 默认 User-Agent 返回 403，而对该 SDK 请求头返回 200。
