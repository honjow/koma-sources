# ManyLemons Cosplay Gallery

从伦敦漫展到盛装舞会，这位英国摄影师自二〇〇二年起记录角色扮演现场，既拍舞台亮相，也拍场边的即兴合影。 [原站资料](https://www.manylemons.co.uk/)

**v0.1.2 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

## 移植前的源码对照

在固定 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 未找到对应扩展。对照[摄影师官网](https://www.manylemons.co.uk/)及官网 [Piwigo 服务](https://www.manylemons.co.uk/ws.php)。

| Koma 操作 | 官网数据与映射 |
| --- | --- |
| 列表与搜索 | `pwg.categories.getList` 提供公开活动根相册、本地缩略图和最近更新时间。保留原站顺序或按最近上传排序，按相册名搜索，每页八条。排除 3D、个人拍摄及婚礼目录。 |
| 详情 | 按官网相册 ID 回查根相册，保留官方标题、描述及缩略图。 |
| 章节 | 读取所选公开相册的分类树，每个子相册按 32 张分段。章节 ID 带根相册、子相册及分段编号。 |
| 页表 | 校验子相册归属后，`pwg.categories.getImages` 只请求当前分段，使用 `element_url` 原图顺序。 |
| 图片请求 | 只接受同站 HTTPS 原图与画廊缩略图；限制为图片格式，排除非图片媒体。 |

以 AnimeCon 的两段与 MegaCon 的三段核对末段条数、相邻段落及页图顺序。

`src/runtime.rs` 负责把宿主 `get_listings`、`get_manga_list`、`search`、`get_manga`、`get_chapters`、`get_pages`、`get_image_request` 交给 `src/protocol.rs`。列表从 `args.page.cursor` 读取页码，默认第一页，空页与末页不再发游标。独立检索使用 `args.query` 和 `args.filters`。筛选与栏目提供五种界面语言，空词筛选由宿主能力门控。公开阅读无登录或账号设置，也没有独立首页接口。
