# Ichigokitty Cosplay

同一位角色扮演者在镜头前变换造型，从福音战士的鲜明配色到偶像大师的舞台服，能看出演绎不同角色的巧思。 [原站资料](https://www.ichigokitty.com/gallery.html)

部分成熟造型採 `suggestive` 分級。

## 移植前的源码对照

固定 Keiyoushi 快照 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 未发现此站扩展。按个人官网的 Weebly 画廊 HTML 适配。

| 行为 | 官网与 Koma |
| --- | --- |
| 首页和目录 | 未发布独立精选相册目录，get_home 返回 unsupported。get_listings 直接进入角色摄影档案。 |
| 分页 | get_manga_list 使用官网相册 DOM ID。空相册不投影，作品沿官网排布。args.page.cursor 每页 12 条，末页无游标。 |
| 搜索与筛选 | search 按官网服装标题查找。排序参数缺省或空字符串返回原序，倒序只改变目录排序。 |
| 详情与读图 | 每个有原图的 Weebly 相册对应一个作品与一章。get_manga 封面来自首张原图。get_pages 保留灯箱原图和顺序。get_image_request 只接受官网静态相片路径。 |
| 登录与设置 | 不依赖登录或设置。 |
