# Housepets!

Rick Griffin 创作的日常喜剧，讲述 Peanut、Grape 和邻居的生活。只收录作者的 Housepets! 主线目录。作者站还提供其他作品和独立客作目录，这些路径不在本源收录范围。 [作者站](https://rickgriffinstudios.com/housepets/) [官网归档](https://rickgriffinstudios.com/housepets/archive/)

## 移植前的源码对照

Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无 Housepets! 独立扩展。官网由 comic_git v1.0.9 生成。无限滚动页的 `load_page` 调用读取 `page_info_list.json`，用 `page_name` 和 `image_file_names` 的顺序构造原图地址。Koma 直接复用这份公开静态数据。 [官网无限滚动入口](https://rickgriffinstudios.com/housepets/infinite_scroll/) [前端源码](https://rickgriffinstudios.com/comic_git_engine/js/infinite_scroll.js)

| 宿主操作 | 源端映射 |
| --- | --- |
| 目录、详情、搜索与筛选 | 单部作品，列出首篇真图。可用作品、作者或角色查找，第二页终止。官网当前未声明连载状态，筛选保留未标注选项。 |
| 章节 | `chapters` 只读一次静态索引，按官网给出的顺序返回条漫 ID。只收录实际出现的 strip 编号。章 ID 随附站内文件名。`chapterOrder_housepets` 改变显示方向。 |
| 页表 | `reader` 校验编号、文件名及后缀，在本地构造完整页表。取页与跨篇预载无需 HTTP。 |
| 图片 | `image_request` 只接受官网主线图片目录里的原图地址。 |

可搜 `Peanut` 或 `Grape`。重点查看 0271→0273、0779→0781、1188→1190 与 1966→1968 等官网编号缺口，并检查第 2038 号 《Valentines OF TOMORROW》。公开浏览无需账号。
