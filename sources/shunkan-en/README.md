# Shunkan Photography

Frank Duenzl’s three-part Superheroes & Cosplay portfolio, from San Diego Comic-Con to street and studio portraits in Tokyo.

## 移植前的源码对照

固定 [Keiyoushi 上游](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 中未发现 `shunkan.org` 适配。对照 [第一册](https://www.shunkan.org/superheroes.html)、[第二册](https://www.shunkan.org/Cosplay.html)、[第三册](https://www.shunkan.org/SDCC.html) 的原站栏目导航和灯箱。未声明 Mihon 映射。

| 官站行为 | Koma 调用与适配 |
| --- | --- |
| 导航列出了三册固定图集，每册提供首张缩略图 | `get_listings` 按原站顺序提供三册直达栏目。宿主将 `args.listingId` 传给 `get_manga_list`，每个栏目只返回对应图集，无分页和筛选。旧 `archive` 请求仍返回原有的 2 + 1 分页 |
| 原站没有独立检索入口，图集中有题名和摄影说明 | `search` 对相册题名与公开图注做字面检索，只在输入关键词且标题未匹配时读取对应图集。`get_filters` 返回空列表，已保存的搜索请求仍可使用原有按卷与倒序参数 |
| 图集内 `li.work-item a.work-lightbox-link` 直接链接高清图 | `details` 写入摄影者和图注，`chapters` 按册返回一章，`reader` 保留站方灯箱项目顺序 |
| 大图及缩略图 URL 独立公开 | `image_request` 只接受官站这两个图片目录，不包括其他题材作品集、外链或预约服务 |

三册均为固定摄影作品集，故目录没有另设热门或最新栏。
