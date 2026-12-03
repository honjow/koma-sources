# Das Hasenhaus

《Das Hasenhaus》是 J. C. Estrada 创作的西班牙语网络条漫，又名《La Casa de los Conejos》。故事围绕兔子 Hans、Greta 和仙女 Gaby 等角色展开。

## 移植前的源码对照

固定上游为 Keiyoushi `3d10cf18f29fa561364c51a82e153362402faee8` 和 Kotatsu `4d1e521aef7e4d9f41c65adda5e274509e93807c`，均无该源。Keiyoushi 的德语 Sandra und Woo 使用单作品卡，从 `#column a` 读取按站点结构组织的归档，阅读时从 `#comic img` 解析原图。其搜索返回空项，Das Hasenhaus 的本地标题和别名搜索来自官网作品身份。 [SandraAndWoo.kt](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/all/sandraandwoo/src/eu/kanade/tachiyomi/extension/all/sandraandwoo/SandraAndWoo.kt)

| 行为 | 官网与 Koma 调用 | 本源实现 |
| --- | --- | --- |
| 浏览和搜索 | `BrowseViewModel` 传栏目或文本查询，首屏游标为空。 | `browse` 提供一个作品卡，对原名及西语别名做大小写和重音归一化，首屏结束，无筛选、独立首页、登录和设置。 |
| 详情和封面 | `get_manga` 接收作品 ID，封面取官网 Acerca de 的作品图。 | 协商 `source_public_cover_user_agent_v1` 时返回完整图片请求头。旧调用走 `get_image_request`。 |
| 章节 | `SourceChapterListResolver` 在 `args.page` 传游标和每批上限，消费 SDK 的 `nextCursor`。 | `archive` 读完全部原站分组，按作品路径去重，再按西语刊载日期排序。六个已核实的同日桶按官网 Next 链排序，后来出现的同日条目保持归档 DOM 次序。游标保存全局位置与余下章表，每批默认和最多 100 条。 |
| 阅读 | `SourceChapterPageHydrator` 传章 ID，阅读器按页调用 `get_image_request`。 | `chapter:/comic/<slug>/` 定位正文，仅 `#comic img[src]` 进入页表。HTML、封面和正文图均使用经过实测的浏览器 UA。 |

[Acerca de](https://www.dashasenhaus.com/about/) · [Archivo de Tiras](https://www.dashasenhaus.com/archivo-de-tiras/) · [Comic RSS](https://www.dashasenhaus.com/comic/feed/)
