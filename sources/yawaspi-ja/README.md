# やわらかスピリッツ / Yawaraka Spirits

小学館（Shogakukan）官方网络漫画，收录原站公开的连载、过往作品及短篇目录。代表作《異世界失格》，作者为野田宏、若松卓宏。排除明确成人题材标记；收费单行本外链不当作免费章节。

## 移植前的源码对照

先检索固定 [Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的完整目录以及 Koma 已有域名。该快照中**没有**匹配 yawaspi 的源定义，所以本源是针对第一方公开 HTML 的新适配器，**不虚构 Mihon sourceId 或上游 Kotlin 模块**。比较了其他日本官方候选的阅读契约后选择本网站；最终以实际官网 HTML 和 SDK 调用链为实现依据。

| 项目 | 官网实际结构 | 本源 |
|---|---|---|
| 身份 | やわらかスピリッツ，ja，https://yawaspi.com | com.yawaspi.ja.koma，ja，0.1.0 |
| 目录 | /series/ 的编辑部排列，无人气排名字段 | listingId=popular，显示名“连载目录”，每页 12 项，不虚构排行 |
| 最新 | 首页 newrelease__info | 按首页最新更新先后映射实际连载作品 |
| 筛选 | /series/、/completion/、/shortstory/ | 连载中、过往作品、短篇；与标题关键词取交集 |
| 详情 | page__header / page__message | 标题、原作/作画作者、真实简介，出版社和目录标签 |
| 状态 | 所属连载 / 过往 / 短篇目录 | ongoing / completed |
| 章节 | page__read 内同作品 comic/*.html 链接 | 去重，仅公开原站阅读话，跳过书店及收费外链 |
| 正文 | page__detail__vertical 的顺序 img | 完整当前话页表，排除下一话缩略图及推荐封面 |

作品 ID 为官网路径 slug，章节 ID 为 `/slug/comic/file.html`；不与既有 GigaViewer 源混用 ID，也不需要拼块处理器。不同目录范围来自原站而非根据内容猜测题材。

## 页表与图片预载

`get_pages` 校验目录归属后只请求当前话 HTML；该文档已包含完整正文图片表，无需逐页解析，也不跟随下一话。`get_image_request` 只验证对应 HTTPS JPG/PNG/WebP URL 并附 Referer，不预载其他图片。图片域名严格限制 yawaspi.com/cdn.yawaspi.com。

## Koma 调用链与运行边界

`koma_source_exports!` → 本源 `runtime.rs` → `protocol.rs`；SDK 接管本地化 `info`、分组章节、HTTP 与 HTML。`port_support.rs` 是仓内已验证公共协议工具的本源副本，未更改既有共享模块或已上线书源。所有网络判断仅使用 HTTP 状态与正文，不读取响应头。生产最低版本为 1.5.5。

热门/目录与最新栏目均禁用浏览筛选；搜索负责关键词与筛选的交集。`get_filters` 根据 `source_filter_search_without_query_v1` 协商无关键词提交，筛选项作用域为 `search`，元数据同时声明 `useSearchForFilters`。五语名称、简介、栏目、筛选、章节与错误使用同一元数据目录，零参数 `SOURCE_INFO` 为英文基准。

官方图标保持原生尺寸和官方配色，不从低清 favicon 放大，不删除品牌中的白色。见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。真实最终包 WASM 联调、图片及素材复审记录位于 `dist/wave-35/verification.json` 和仓库根 `wave35_sol_report.md`；设备验收另行进行。
