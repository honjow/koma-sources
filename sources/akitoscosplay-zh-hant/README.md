# Akito.S Cosplay（PIXNET）

台灣攝影師 Akito.S 的漫展場外相簿。從 FF、PF 到 CWT，一場往往有數百張現場人像，可以慢慢看同一場活動裡不同 Coser 的造型和演繹。 收錄範圍為作者本人未標成人限制的 Cosplay 相簿。

- Koma ID `com.akitoscosplay.zh-hant.koma`
- [作者官方公開相簿](https://akitosbus.pixnet.net/albums)
- 網站使用繁體中文，首批實拍的相簿來源為原作者相簿而非轉載。

## 移植前的源码对照

[Keiyoushi 固定版本](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 中无此作者账号的扩展。对照官网相簿 HTML，旧 Pixnet 公开接口在当前网络无法建立 TLS，因此实现以实际可用的官网页面为准。

| 行为 | 官网 | Koma 请求和源内消费 |
| --- | --- | --- |
| 栏目与列表 | `/albums` 以原站顺序呈现相簿，`?page=N` 原生分页，每页最多 10 本 | `get_listings` 提供相簿總覽與 FF、PF、CWT；`browse` 从 `args.page.cursor` 读取原生页号，投影作者的 Cosplay 子集 |
| 搜索与筛选 | 相簿无服务器搜索，`?search=…` 实测返回 422 | `search` 在相簿标题匹配关键词，可与 FF、PF、CWT 展会文字取交集；只在当前原生页无命中时前进到首个命中页，依链接到尾部终止，每次至多 30 个原生页 |
| 详情与访问 | Open Graph 提供标题与摘要；`window.PIXNET` 的账号、`album_id` 与 `AdultWarning` 区分真实相册与通用提示模板 | `details` 保留标题、作者、图集描述和首图，`load_gallery` 仅接受账号匹配且未设成人提醒的相簿 |
| 章节与页表 | 相簿原生分页 20 张，最后一页可能较短 | `chapters` 每次只读取一个原生分页，章节游标沿官网的下一页链接；`reader` 保留该页画廊锚点的顺序，不把末页当成截断 |
| 图片 | 画廊 `a.gallery-item[href]` 为站方提供的 HTTPS 实图 | `get_image_request` 仅接受该作者的图片目录；目录卡片返回实图封面，无懒解析 |
| 登录、设置 | 所选相簿直接呈现图片 | 不引入登录、设置或其他账号相簿 |

## v0.1.2 站点依据与浏览入口

[Akito.S 相簿](https://akitosbus.pixnet.net/albums) 顯示 FF、PF、CWT 場外攝影，多場活動達數百張。全部、FF、PF、CWT 直接進入各欄目，免在搜尋介面重複選活動，來源回傳空篩選。
