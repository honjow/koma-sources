# 漫小肆韓漫

## 0.1.2 簡介與多語言顯示

漫小肆韓漫的漫畫書庫，地區分類包含韓國、日本與台灣，作品依題材及連載進度整理。

零參 `source_info` 固定使用以上基準簡介；`metadata.localization` 僅新增 `source.description` 的繁中、簡中與英文文案，供支援的宿主顯示。

独立源 `com.ikanmh.koma`。按用户决定沿用 Keiyoushi 的独立移动端扩展和 Mihon 源 ID `8826152585666516354`。站点身份参考 [原移植](https://github.com/keiyoushi/extensions-source/pull/20221) 与 [镜像验证](https://github.com/keiyoushi/extensions-source/pull/20903)。

| 功能 | 上游与 Koma |
| --- | --- |
| 热门与分类 | `get_manga_list → list` 继续沿选中镜像的 `/booklist/`，把地区、连载状态和常用原站标签对应到 `area`、`end`、`tag`。`/search?keyword=…` 是独立入口。原站同品牌公开首页可用于核对选材。源配置的三个镜像未能通过网页检索复核，栏目路由沿固定上游和现有解析。 |
| 最新 | `getLatestUpdates` 请求 `/update`。首屏省略页号，末页由按钮决定。 |
| 搜索 | `/search?keyword=`，首屏一次性结果；文字搜索独立于分类筛选。作品和章节的站内链接由所选镜像定位。 |
| 详情和目录 | 读取同一个 `/book/{id}` 文档。目录从旧到新改为新到旧，整书更新时间仅赋给最新章，只有站点的明确话号参与编号。 |
| 正文 | 对应 `#cp_img img[data-original]`，保留目录和图片的站点顺序。 |
| 设置 | 同时支持 ikanmh.xyz、ikanmh.cc、www.jjmhw12.top。默认 ikanmh.xyz。 |

上游固定于 8947c372cd87f546a0b80cb0e4b0a5a8add5ef88。本机对照了实际热门、最新、搜索和详情的两种响应。站点按文档 User-Agent 切换模板，三个已声明域名共用上游移动版解析，原生文档请求明确使用移动浏览器 UA。素材取自官网原件。

官网两个移动端域名的存档在同一详情地址也返回桌面模板。按已取回的两份实物兼容详情和目录，保留上游移动模板为首选。

237（Koma 1.5.4）在书源管理同时列出漫小肆 0.1.10 和漫小肆韩漫 0.1.0；独立移动源的热门、搜索、封面、详情、7 章目录和阅读首图验证通过。默认入口读到 1/292，另两处入口在主机验证目录可访问。

## 0.1.3 原站作品评论

宿主声明 `source_comments_v1` 后，`get_comments` 使用所选镜像的作品详情页，读取原站显示的只读评论，保留站方顺序；移动及桌面模板分别解析，作品 ID 与页面内 `book_id` 一致才接受。站方没有提供可用评论 ID，点赞控件的 ID 会重复，因此使用作者、日期和正文生成列表身份，并区分完全相同的重复行。

2026-11-24 实际页面的评论列表直接嵌在 HTML 中；移动页的 `999+` 是固定标签，桌面页分页栏为空且隐藏，`comment.js` 仅提交评论，`index.js` 未提供评论续页。当前不返回续页游标，也不声明章节评论。网站未来增加分页时须重新核对请求与停止条件，不能根据标签推测。

本機驗證：0.1.3 WASM 實際讀取預設站 `/book/1262`、`/book/1007`、`/book/1054`、`/book/1103`，分別取得 1、1、5、0 條；1262 在另外兩個已設定鏡像均取得同一條。拒絕章節作用域、續頁游標及未協商能力。桌面模板已核對原站 HTML，WASM 桌面分支與 App 真機入口尚未驗證。

本次版本 0.1.5 的简介参考[漫小肆公开首页](https://www.jjmhw.cc/)，栏目映射参考[固定上游源码](https://raw.githubusercontent.com/keiyoushi/extensions-source/8947c372cd87f546a0b80cb0e4b0a5a8add5ef88/src/zh/ikanmh/src/eu/kanade/tachiyomi/extension/zh/ikanmh/Ikanmh.kt)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。
