# WebComics 英语精选

WebComics英语动作、奇幻、喜剧与科幻精选，代表作God-Tier Assassin: I Am the Shadow。只读图像漫画与匿名免费话，不读取小说或明确成人标签，不取WebView tk，不尝试付费解锁。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3，src/all/webcomics/{Webcomics.kt,Dto.kt,build.gradle.kts}。上游name=Webcomics/lang=en/versionId=2；MD5(`webcomics/en/2`)前8字节大端清除符号位=5830834696627804450。API lang请求头为0，是出站语言，不是响应headers依赖。

| 行为 | 固定上游 | Koma适配与消费 |
|---|---|---|
| 热门/最新 | /en/genres/all/all/hottest或newest/N | 固定精选默认action；热门Hottest，Latest对应原站Newest新作品，栏目如实“最新作品”，不伪称最近章节更新 |
| 空词筛选 | genre/status/sort进入路径 | 真实action/fantasy/comedy/sci-fi与all/ongoing/completed组合，按官网Nuxt bookList/pagination解平铺；无执行JS |
| 有词搜索 | API book/search、上游忽略筛选 | 关键词API后与category取交集；选状态时只对候选读取真实info复核，不忽略已有筛选。未暴露无效的“带词排序”选项 |
| 详情 | API book/info | 真实作者、状态、description、category，无用空字段不补造 |
| 章节 | book/chapter/list(page1,size9999,desc) | 完整业务ID保留，返回最新在前，readingOrder按完整provider数组；若仍有next拒绝截断并返回result_too_large |
| 阅读 | book/chapter/detail，code1000成功、1208锁定 | 完整当前章images，code1208立即chapter_locked，不提取Token重试；is_pay先拒绝 |
| 页图 | base_url+images.url，mangaina.com | 公共HTTPS原WebP，部分服务MIME误报image/png，以实际魔数和Pillow为准；不逐页获取HTML |

公开范围固定包含动作、奇幻、喜剧和科幻，禁止直接ID逃过详情的题材/成人校验。Keyword搜索只根据已选genre/status做交集；未提供忽略关键词的假题材筛选或不可验证的排序组合。

身份：work保留上游裸24hex book_id；Koma chapter=book_id/chapter_id，读取前从公开当前目录确认index/归属。上游裸章ID依赖memo里的bookId/index，无法仅通过旧章ID完整恢复，因此本版仅声明真实作品Mihon导入，不捏造旧章节映射。

## Koma调用链与宿主边界

lib.rs固定SOURCE_INFO→runtime.rs导出SDK ABI→protocol.rs实现；port_support.rs是既有已验证工具的独立副本，没有修改任何旧源/共享模块。只读取HTTP状态与bodyText，不依赖响应headers。5语Catalog显式投影栏目/筛选/设置/错误；source_info零参为同一固定英文基准，元数据介绍保留简中/繁中/英/日/韩。

所有筛选都由search消费，get_filters协商source_filter_search_without_query_v1并返回useSearchForFilters=true，组scope=search；get_listings支持分页但supportsFilters=false，榜单忽略默认搜索筛选。没有独立首页，不伪造get_home。列表已知封面直接附Referer，不为每张封面额外请求详情。optional source:// mangaUrl当作无URL，不用于身份拼接。

get_pages只读取指定章的现成页表或该章元数据；不进入阅读器前批量扫描各页。get_image_request只处理指定图像并限制HTTPS原站CDN，不执行站点JS、访问私有数据或发送流量/购买/点赞写操作。POST仅只读查询。宿主导入调用直接返回错误时最多重试1次；已返回响应信封的网络错误、HTTP拒绝、429与解析错误原样传回，不循环重试，取消优先。

逐源原件、制作和包内双底实图核对见ASSET_SOURCES.md；最终包WASM全链原始请求/响应/日志、24次正文与6次封面直连字节/尺寸/格式/SHA证据在dist/wave-37/verification.json。未操作设备，主机预检和用户真机QA是独立验收。
