# Ruslan Fetistov

费季斯托夫把角色扮演拍成电影剧照，用戏剧化布光与后期特效延伸服装和道具，让游戏与奇幻角色仿佛走进自己的故事。 [原站资料](https://fetistov.com/en/cosplay-art-photo/) [原站资料1](https://fetistov.com/en/about/)

## 移植前的源码对照

固定 [Keiyoushi 上游](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 中未发现 `fetistov.com` 扩展。直接对照 [官站艺术摄影集](https://fetistov.com/en/cosplay-art-photo/) 的 HTML、筛选器和灯箱数据。未声明 Mihon 映射。

| 官站行为 | Koma 调用与适配 |
| --- | --- |
| 公开 `data-art-photo-data` 存档含照片、作品、角色、出镜者和构图方向 | `archive` 按原生 fandom 聚合作品，取原生 WEBP 缩略图；`browse` 每页 9 个作品，以实际筛选后长度决定游标 |
| 官站检索作品、角色、出镜者，并支持构图方向筛选 | `search` 对相同搜索字段及构图取交集，保留关键词搜索的构图筛选和倒序；无匹配时结束分页 |
| 公共图集内有稳定的角色及照片 slug，灯箱按刊载顺序显示 | `details` 写入角色与出镜者，`chapters` 依据角色 slug 划分图组，`reader` 在同组内保留官网顺序，直接提取 `fullscreen` |
| 艺术摄影集的图片可直连，活动档案另有外站链接 | `image_request` 只访问官站公开图片目录。商业约拍、展会外链和画册销售没有纳入 |

暂无可比较的独立热榜。目录及筛选只对官方艺术摄影集生效。
