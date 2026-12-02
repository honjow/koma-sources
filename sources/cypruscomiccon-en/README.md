# Cyprus Comic Con Photos

塞浦路斯漫展主办方的历年相册，从地中海角色扮演锦标赛的舞台，到照相亭合影和社区聚会，留下展会内外的面孔。 [原站资料](https://new.cypruscomiccon.org/gallery)

分级为 `suggestive`。

当前筛选面板为空。搜索仍接受旧请求传入的单项参数，以兼容既有预设。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，无该域名的扩展。依据[官方目录](https://new.cypruscomiccon.org/gallery)、[赛事相簿](https://new.cypruscomiccon.org/gallery/axel-clergeau-mcc-2026)和[其第二页](https://new.cypruscomiccon.org/gallery/axel-clergeau-mcc-2026?page=2)。

| 原站 | Koma |
| --- | --- |
| 目录按年份分组，卡片含相簿名、封面及照片数 | `browse` 选取对应题材、排除空相簿，按官网顺序每页六本 |
| 目录无独立检索接口 | `search` 按标题和年份，可同时倒序；旧请求仍可传入排序参数 |
| 详情 JSON-LD 提供照片总数，摘要只列前 12 张 | `get_manga` 取详情；`get_chapters` 按官网每屏 72 张生成阅读分段 |
| 灯箱接收该屏全部原图，用 `?page=N` 浏览下一批 | `get_pages` 只解析当屏 Flight 的 JSON 数据，按原序校验数量，末段按剩余数量终止 |
| 公开图来自主办方 CDN | `get_image_request` 校验新旧图库 HTTPS 路径，无账户或站外设置 |

验收可用 `Otaku Day` 检查三段共 169 张，再核对 2017 年 Cosplay Masquerade 的最后 5 张。
