# Voyce.Me Originals

原创企划让漫画创作者把热血打斗与超自然设定搬上全彩长卷，夸张的动作分镜和鲜明的人物造型让冲突迅速升温。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3，src/en/voyceme/{VoyceMe.kt,Dto.kt,Queries.kt,build.gradle.kts}。上游source.name=VoyceMe、lang=en，显式sourceId=4815322300278778429，优先显式ID，不根据extension显示名重新计算。原site frontend _app/GraphQL与实际完整阅读再次核对。

| 行为 | 固定上游 | Koma适配与消费 |
|---|---|---|
| 热门/最新 | Hasura voyce_series、types2/4、views_counts desc_nulls_last/updated_at desc，10项offset | 同参数，并以id打破排序同分；固定is_original=1，排除删除/隐藏/锁定/成人题材 |
| 搜索 | title ilike；无过滤器 | 同关键词+实际genre4/15/6与status在同一个where中取交集，排序同样真实生效 |
| 详情 | title/author.username/HTML实体description/status/genres | nickname为空回退username；双重解析实体HTML，不把&lt;p&gt;当正文；状态按真实枚举 |
| 目录 | created_at倒序，旧实现按name去重 | 真实created_at+id顺序、按业务ID去重，保留同名不同条目；位置基于完整目录，不按标题数字猜 |
| 阅读 | voyce_chapter_images按sort_order | 验证作品归属、公开发布/无活动locks/非exclusive/访客范围，再取完整单章图片数组 |
| 页图 | CloudFront相对path + Referer | HTTPS直连原图，get_image_request零额外请求，无加扰/AVIF，不添加观看计数或读取其他私有表 |
| 账户 | 上游不提供登录 | 本源同样没有登录、解锁、作者私有字段、计费或会话API |

本版收窄到Originals与公开访客范围，不能通过清空筛选关闭。固定完整作品目录，但超出访客范围显式标记，不将锁话图片提取当验证成功。Mihon作品路径/series/slug映射为Koma的slug。旧Mihon章节含#comic片段，当前manifest路径规则不接受#，未在未验证宿主片段归一化的情况下声明章节导入，也不冒称旧页进度可衔接；新目录章ID为slug/id，站方图片顺序保持。

## Koma调用链与宿主边界

lib.rs固定SOURCE_INFO→runtime.rs导出SDK ABI→protocol.rs实现；port_support.rs是既有已验证工具的独立副本，没有修改任何旧源/共享模块。只读取HTTP状态与bodyText，不依赖响应headers。5语Catalog显式投影栏目/筛选/设置/错误；source_info零参为同一固定英文基准，元数据介绍保留简中/繁中/英/日/韩。

`get_filters` 返回 `useSearchForFilters: false`，题材、状态和排序只在有关键词时由宿主以 `scope: search` 展示。`get_listings` 的热门和最新栏目仍支持分页，各自使用原有排序。旧的空词请求继续由 `search` 处理。没有独立首页，不伪造get_home。列表已知封面直接附Referer，不为每张封面额外请求详情。optional source:// mangaUrl当作无URL，不用于身份拼接。

get_pages只读取指定章的现成页表或该章元数据；不进入阅读器前批量扫描各页。get_image_request只处理指定图像并限制HTTPS原站CDN，不执行站点JS、访问私有数据或发送流量/购买/点赞写操作。POST仅只读查询。宿主导入调用直接返回错误时最多重试1次；已返回响应信封的网络错误、HTTP拒绝、429与解析错误原样传回，不循环重试，取消优先。

逐源原件、制作和包内双底实图核对见ASSET_SOURCES.md；最终包WASM全链原始请求/响应/日志、24次正文与6次封面直连字节/尺寸/格式/SHA证据在dist/wave-37/verification.json。未操作设备，主机预检和用户真机QA是独立验收。
