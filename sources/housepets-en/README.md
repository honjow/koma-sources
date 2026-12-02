# Housepets!

瑞克格里芬让猫格蕾普和狗花生像邻居一样串门斗嘴，原本只是宠物间的小事，经常闹成连人类都招架不住的喜剧。 [原站资料](https://rickgriffinstudios.com/housepets/)

阅读范围是主线归档，客作与作者站的其他作品各有独立目录。 [官网归档](https://rickgriffinstudios.com/housepets/archive/)

## 移植前的源码对照

Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 无 Housepets! 独立扩展。官网由 comic_git v1.0.9 生成。无限滚动页的 `load_page` 调用读取 `page_info_list.json`，用 `page_name` 和 `image_file_names` 的顺序构造原图地址。Koma 直接复用这份公开静态数据。 [官网无限滚动入口](https://rickgriffinstudios.com/housepets/infinite_scroll/) [前端源码](https://rickgriffinstudios.com/comic_git_engine/js/infinite_scroll.js)

| 宿主操作 | 源端映射 |
| --- | --- |
| 目录、详情、搜索与筛选 | 单部作品，列出首篇真图。可用作品、作者或角色查找，第二页终止。官网未声明连载状态，单作品不显示状态筛选，旧请求仍可带未标注选项。 |
| 章节 | `chapters` 只读一次静态索引，按官网给出的顺序返回条漫 ID。只收录实际出现的 strip 编号。章 ID 随附站内文件名。`chapterOrder_housepets` 改变显示方向。 |
| 页表 | `reader` 校验编号、文件名及后缀，在本地构造完整页表。取页与跨篇预载无需 HTTP。 |
| 图片 | `image_request` 只接受官网主线图片目录里的原图地址。 |

可搜 `Peanut` 或 `Grape`。重点查看 0271→0273、0779→0781、1188→1190 与 1966→1968 等官网编号缺口，并检查第 2038 号 《Valentines OF TOMORROW》。公开浏览无需账号。
