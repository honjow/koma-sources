# Cospix

攝影師與角色扮演者留下社群合拍相簿，從北美漫展裡抓到的瞬間，到離開展館後為角色專門設計的外景肖像。 [原站资料](https://cospix.net/gallery) [作品或专题样本](https://cospix.net/dosiklens) [补充样本](https://cospix.net/)

分级为 `suggestive`。

当前筛选面板为空。搜索仍接受旧请求传入的单项参数，以兼容既有预设。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。该版本 Kotlin 源及模块设置无此域名，以[官网相簿](https://cospix.net/gallery)和 [Discover](https://cospix.net/discover) 浏览行为为准。

| 官网行为 | Koma 调用及对应实现 |
| --- | --- |
| `/gallery` 提供公开相簿；Discover 分段请求为 `/discover?page=N&jq=1` | `get_manga_list` → `browse` 按官网相簿页顺序去重，读取 `args.page.cursor` 每页 5 条。探测中 Discover 的匿名请求会改变相簿集合，目录仅使用稳定的相簿首页，避免翻页重复或漏项 |
| 列表原生提供作者、相簿名及图片链接 | `search` 匹配标题或作者，再应用旧请求中传入的排序 |
| `/{owner}/gallery/{id}` 有封面和按站方顺序排列的单图入口 | `details` 读标题与署名，`chapters` 将相簿映射为一章，`reader` 只返回单图入口 |
| 单图页 `img[itemprop=image]` 指向第一方图床 | `get_image_request` 按需解析单页；直链封面不请求相簿 HTML。部分 JPEG 的 HTTP MIME 为 `application/octet-stream` |
| 以上相簿和大图可匿名读取 | 只使用公开浏览入口，无账户及设置状态 |

本地核对可搜索 `Aura Guardian Ash` 或 `Great Fairy Cosplay`，分别核查正文首、中、末图。
