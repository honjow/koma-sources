# GANMA!（日语）

GANMA!日本原创漫画，代表作岛袋全优《腸よ鼻よ》。仅原站Web匿名公开话，不模拟App身份或购买。

## 移植前的源码对照

固定Keiyoushi 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3，src/ja/ganma/{Ganma.kt,Dto.kt,Filters.kt,build.gradle.kts}。上游name=GANMA!、lang=ja、versionId=1（versionCode2不是source版本）。MD5(`ganma!/ja/1`)前8字节大端清除符号位=`8045942616403978870`。

| 行为 | 固定上游 | Koma适配与消费 |
|---|---|---|
| 热门 | home持久GraphQL查询ranking.totalRanking，不分页 | 同真实35项排名，10项本地有序分页，p1/p2不重复 |
| 最新 | serialMagazinesByDayOfWeek、JST今日，after游标 | 只读host clock的本地星期，栏目明确“今日更新”；相同真实分页API，不借默认筛选改变榜单 |
| 筛选 | 星期/完结；非空词上游忽略筛选 | all使用关键词API；选排名、完结或星期时与q取交集，空结果窗口有界推进8页，保留真实游标，不谎称已到结尾 |
| 详情 | magazineDetail | 作者/description/isFinished/magazineTags/原封面完整投影 |
| 章节 | storyInfoList首次9999、原始由旧至新 | 原ID逐条保留，最新在前，readingOrder来自原数组位置；锁话标注且可隐藏 |
| 权限 | FreeStoryContentsAccessCondition/coins/isPurchased；部分App专属UA | 不模拟App专属UA；由匿名Web reader返回pageImages/error判定，拒绝变chapter_locked |
| 阅读 | magazineStoryForReader返回BaseURL+pageCount+签名、afterword | 一份API生成整章表和真实后记，不逐页请求；CDN带/无Referer双测 |
| 设置 | hide_locked默认false | 独立hide_locked_ganma，只读取请求settings，缺省/非true均不隐藏，不导入宿主设置函数；保留原readingOrder间隙 |

时间边界：宿主clock仅提供设备本地civil日期，无时区偏移，本源“今日”按设备本地星期而非冒称严格JST；用户可用星期筛选指定日本当天更新。只读clock不建立账号/私有会话，不写Cookie。最低App1.5.5沿已有WEBTOON clock契约。

身份：work为上游alias；Koma chapter为alias/storyUUID以便独立get_pages绑定作品。上游Mihon裸UUID章节依赖memo中的alias，不能单凭其旧章ID可靠重建，因此仅声明准确作品导入，不伪造chapter映射/同页进度承诺。

## Koma调用链与宿主边界

lib.rs固定SOURCE_INFO→runtime.rs导出SDK ABI→protocol.rs实现；port_support.rs是既有已验证工具的独立副本，没有修改任何旧源/共享模块。只读取HTTP状态与bodyText，不依赖响应headers。5语Catalog显式投影栏目/筛选/设置/错误；source_info零参为同一固定英文基准，元数据介绍保留简中/繁中/英/日/韩。

所有筛选都由search消费，get_filters协商source_filter_search_without_query_v1并返回useSearchForFilters=true，组scope=search；get_listings支持分页但supportsFilters=false，榜单忽略默认搜索筛选。没有独立首页，不伪造get_home。列表已知封面直接附Referer，不为每张封面额外请求详情。optional source:// mangaUrl当作无URL，不用于身份拼接。

get_pages只读取指定章的现成页表或该章元数据；不进入阅读器前批量扫描各页。get_image_request只处理指定图像并限制HTTPS原站CDN，不执行站点JS、访问私有数据或发送流量/购买/点赞写操作。POST仅只读查询。宿主导入调用直接返回错误时最多重试1次；已返回响应信封的网络错误、HTTP拒绝、429与解析错误原样传回，不循环重试，取消优先。

逐源原件、制作和包内双底实图核对见ASSET_SOURCES.md；最终包WASM全链原始请求/响应/日志、24次正文与6次封面直连字节/尺寸/格式/SHA证据在dist/wave-37/verification.json。未操作设备，主机预检和用户真机QA是独立验收。

## 真机设置兼容修正

正式宿主不提供设置读取导入，目录只消费请求JSON的 `settings.hide_locked_ganma`，仅布尔true启用隐藏；空对象或缺失值使用false。此次不改变作品/章节ID、目录顺序、锁定判定或页图协议。最终包检查WASM导入，并用空设置与true设置实网执行目录/阅读验证；证据见dist/wave-37/evidence/ganma-setting-fix。
