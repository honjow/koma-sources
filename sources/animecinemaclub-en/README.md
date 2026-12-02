# Anime Cinema Club

摄影师克里斯托弗·庞为动漫电影社拍下《未麻的部屋》放映夜，也把北加州樱花节的角色扮装游行收入镜头。 [原站资料](https://www.animecinemaclub.com/photographer)

展会和电影主题戏服内容标记为 suggestive。

Koma 直接打开各栏目。`get_filters` 中的筛选项使用 `scope: "search"`，随关键词提交。

## 移植前的源码对照

Keiyoushi 固定提交 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 无该域名的 Kotlin 或 Gradle 实现。使用 [Anime Cinema Club 摄影页](https://www.animecinemaclub.com/photographer)提供的原站灯箱标识和大图链接。

| 原站 | Koma 检查点 |
|---|---|
| 放映夜及摄影作品 | get_listings 保留两个主题。search 可筛选主题，按作品标题与照片说明搜索。 |
| 放映夜分组 | chapters 按 Screening、Cosplay、After-Party 顺序返回三章。精选作品是一章。 |
| 灯箱大图 | galleries 读取 data-gallery、data-gallery-title、data-full 和 data-alt；reader 沿用同组文件的显示顺序。 |
| 公开托管范围 | 仅收录主站直接提供的照片。get_image_request 限制同站摄影路径，无需外部图库、付款或登录。 |

真机可搜索 Perfect Blue，分别打开 Screening、Cosplay 和 After-Party；也可搜索 CarrierCon 核对精选作品。
