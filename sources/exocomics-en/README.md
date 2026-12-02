# Extra Ordinary

作者用轻柔的线条画自己和猫的日常，窗边一场雨或沙发上的小插曲，都可能拐进一个安静又古怪的幻想世界。 [原站资料](https://www.exocomics.com/rain/)

## 移植前的源码对照

在 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 完整树中未找到独立扩展。以官网 Hugo [公开归档](https://www.exocomics.com/archive/) 和 [单篇页面](https://www.exocomics.com/01/) 为协议依据。数字编号原样保留，包括最早作品 `01` 的前导零。

| 行为 | 上游与 Koma 路径 |
| --- | --- |
| 目录与封面 | `get_manga_list` 从 `.archive > a` 读取按原站排列的作品和 `picture img[src]`。默认最新在前，归档栏目从最早开始。封面为第一方 HTTPS 缩略图，避免逐个打开单篇页面 |
| 检索与分页 | `search` 在同一归档检索编号与作者图注，按 `args.filters.order` 选择顺序。以 `args.page.cursor` 逐页切片，每页 18 条，首屏单次归档请求。缺失缩略图保留条目，空页或末页无下一页 |
| 详情和章节 | `get_manga` 从 `#main-comic` 返回作者、原图与图注。`get_chapters` 把单篇作为独立章节 |
| 阅读 | `get_pages` 只取 `#main-comic img`，保留 DOM 顺序。`get_image_request` 校验同域 HTTPS 和正文文件路由，然后返回原图请求。匿名公开访问，无设置、登录或解密 |

官网品牌原件和处理记录见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。
