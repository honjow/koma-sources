# Cospix

公開 Cosplay 相簿。收錄公開相簿入口的角色人像和活動照片，使用 `suggestive` 分級反映社群服裝及拍攝題材可含性感造型。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。该版本 Kotlin 源及模块设置无此域名，以[官网相簿](https://cospix.net/gallery)和 [Discover](https://cospix.net/discover) 浏览行为为准。

| 官网行为 | Koma 调用及对应实现 |
| --- | --- |
| `/gallery` 提供公开相簿；Discover 分段请求为 `/discover?page=N&jq=1` | `get_manga_list` → `browse` 按官网相簿页顺序去重，读取 `args.page.cursor` 每页 5 条。探测中 Discover 的匿名请求会改变相簿集合，目录仅使用稳定的相簿首页，避免翻页重复或漏项 |
| 列表原生提供作者、相簿名及图片链接 | `get_filters` 在宿主支持时提供原站顺序与倒序；`search` 匹配标题或作者，再应用排序 |
| `/{owner}/gallery/{id}` 有封面和按站方顺序排列的单图入口 | `details` 读标题与署名，`chapters` 将相簿映射为一章，`reader` 只返回单图入口 |
| 单图页 `img[itemprop=image]` 指向第一方图床 | `get_image_request` 按需解析单页；直链封面不请求相簿 HTML。部分 JPEG 的 HTTP MIME 为 `application/octet-stream` |
| 以上相簿和大图可匿名读取 | 只使用公开浏览入口，无账户及设置状态 |

本地核对可搜索 `Aura Guardian Ash` 或 `Great Fairy Cosplay`，分别核查正文首、中、末图。
