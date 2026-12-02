# Copper

少年科珀和会说话又有些胆小的狗弗雷德作伴，从日常闲聊走进喷气背包和陌生风景组成的彩色短篇冒险。 [原站资料](https://www.boltcityproductions.com/copper)

出版方阅读指南将同名合集面向 11–13 岁。 [Scholastic 阅读指南](https://clubs.scholastic.com/on/demandware.static/-/Sites-rco-us-Library/default/pdfs/2022-23_PDP/Graphic-Novel-Discussion-Guide-2018.pdf)

当前筛选面板为空。搜索仍接受旧请求传入的单项参数，以兼容既有预设。

## 移植前的源码对照

Keiyoushi 固定版本 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 的完整树中未找到 Copper 独立扩展。Hiveworks 的目录发现与此画廊无对应入口。依照作者官网和仓内 The Tea Dragon Society 的单作品调用方式实现。

| 行为 | 官网、宿主与实现 |
| --- | --- |
| 目录、详情、搜索 | 单作。browse 按标题、作者和简介匹配。可按原站未标明状态过滤。空结果没有下一页。 |
| 章节 | chapters 读取 /copper 作品页中的画廊节点；保留作者编号，从最早条漫开始。单图分隔为独立条目，可切换显示顺序。编号 1 的篇名依据作者说明。 |
| 阅读 | reader 用同一画廊匹配指定编号，返回该条正文的整幅原图。get_image_request 校验 HTTPS 和本站的 CDN 内容目录。 |
| 封面 | 页面上方公开原图直链为单作封面。画廊中重复的同编号版本只作为正文。 |

真机可搜 Copper、Kazu Kibuishi 或 Fred。核对 01 Rocket Pack Fantasy、较早的 GIF 原图和 44 Mountain，切换倒序后保持实际续读顺序。
