# Nijio Photography

捷克摄影师以电影感灯光与特效妆容拍角色肖像，把森林、地牢等实景化成角色的世界，定格施法与出招的瞬间。 [原站资料](https://www.nijiophotography.com/portfolio.php)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。照片方向和排序仅在关键词搜索中组合使用，沿用搜索的原有参数。

## 移植前的源码对照

[Keiyoushi 固定版本](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 未发现此站。以 [官网作品集](https://www.nijiophotography.com/portfolio.php) 的 HTML 和公开灯箱为参考。

| 原站行为 | Koma 适配 |
| --- | --- |
| 公共页面提供图片、标题及灯箱顺序 | `browse` 保留原站顺序，每页 9 个。相同角色且共享文件名前缀的组照聚为一册，其他照片保持独立 |
| 官站没有检索或原生分页 | `search` 对标题和原 ALT 文本做匹配，可按尺寸判定横竖构图，支持倒序，空页终止 |
| 第一方灯箱提供 JPEG 原图，卡片有 WebP 可用 | `details` 读取图注，`chapters` 返回各摄影册的页数，`reader` 保留原图与组内图序 |
| 私人约拍、订单、客户相册与公开摄影集分开 | `image_request` 限定公开摄影集目录，无预约、登录或付费调用 |

只收录公开作品集。目录包含部分成熟服装造型，分级为 `suggestive`。
