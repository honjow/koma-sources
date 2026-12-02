# MangaBz

## 五語簡介

以中文譯本為主的日漫聚合站，從持續追更的長篇到可以一口氣讀完的單卷短篇，能找到節奏和篇幅各不相同的故事。 [原站资料](https://www.mangabz.com/manga-list/) [原站资料1](https://www.mangabz.com/manga-list-15-2-10/)

零參 `source_info` 固定使用繁中簡介，五語譯文由 `metadata.json` 提供。

独立源 `com.mangabz.koma`，主页 `https://www.mangabz.com`，API 0.2。提供原热门、最新、搜索、详情、目录和页面；既有源码图像/HTTP守卫与内容分级保持，不增加账户、自动重试或脚本执行。

原站题材、状态和排序组合只适用于漫画目录。Koma 的热门与最新栏目关闭漏斗，`get_filters` 返回空列表；`get_manga_list` 仍识别旧请求的目录组合，关键词与 ID 搜索沿用原路径。

## 首选镜像

支持 `mangabz_mirror_session_v1` 的宿主提供 `mangabz.com`、`xmanhua.com`、`yymanhua.com` 三个选项，默认保留 `www.mangabz.com`。列表、搜索、详情、目录、正文与网页入口使用所选站；验证和登录会话按站点 origin 隔离。旧宿主不显示和消费镜像设置，继续默认站。作品和章节仍使用原 `bz` 身份，切换镜像不迁移或删除阅读进度。

## 简繁语言

`showZhHantWebsite`（使用繁体中文）沿固定Keiyoushi `949dea252eb8e867b7b40834a26e13088764ff55` 的同名偏好。支持 `mangabz_language_cookie_v1` 的Host上，false/未配置默认简体 `mangabz_lang=2`，true繁体 `mangabz_lang=1`。默认从旧无语言Cookie改为明确简体，是本次已采用的差异。缺该能力的旧Host不展示此项，继续原无Cookie请求，不把旧验证会话下被覆盖的Cookie头冒设置生效。

源按每次请求的实际设置显式传参，不依赖全局残留状态。语言仅加到所选站的允许域及其子域，各站分别使用 `mangabz_lang`、`xmanhua_lang`、`yymanhua_lang`：热门/最新、普通和ID搜索、详情、目录、章节图片解析请求，以及相同域的图片描述；外部CDN、仿冒域及含用户信息的URL不带此Cookie。Host只把这一合法语言键值合并到同源验证会话，保原其它Cookie和UA；源不读取会话、不写WebCookieManager、不存明文凭据。

Koma新请求直接消费当前设置，不需要复制参考的重启要求。切换不主动重写库内作品标题、不删章、下载、图像缓存或读态。已保存设置值变化沿既有设置摘要按需重取页表；旧空设置摘要不会因Host新增默认而宣称已自动刷新，既有缓存合同保持。

## 身份与页面

作品和章节ID、原站顺序及真实页数编码保持。目录识别明确话/話/章和完整卷标签；资源cid、末尾页数或未知番外不推断为章节序号。原chapterNumber/volumeNumber、readingGroup、continuationEligible及日期未知语义不随简繁重组。正文仍按原完整公开图像列表解析，不发布截断结果或伪造URL，不拿单张图或构建通过代表整章、下载或整源可用。

## 图标与来源

当前512像素BZ几何重建及App原裁切/顺序不变；原官网符号、可编辑输入与权利说明见 [素材归属](ASSET_SOURCES.md)。原数据合同独立适配自Apache-2.0 Keiyoushi `1319949ca9bc456908196e3ba2d104e94182c5d6`；语言偏好及域限定Cookie消费者依据固定 `949dea252eb8e867b7b40834a26e13088764ff55` 的Mangabz.kt/Preferences.kt和core/network/Cookie.kt。现有许可不授予站点内容所有权。

搜索先解码请求中的 JSON 转义，再按既有站点请求规则编码用户输入；空查询、分页和其他已有行为保持不变。


## 2026-11-23 provider完整目录位置

目录成功结果改用typed SDK。保留站点原始倒序显示，readingOrder取完整平面
目录逆位置，不以话号、卷号或名称排序。实际官网10bz的305条同属一个目录：
开始阅读指向末项m2489第1卷；阅读器m2468第24卷的下一章是m2317第1–7话，
m2317的上一章又指回m2468。无编号的m2578阿斯普洛斯篇最終話和最新
m383306赤紅色的新生3也有原站相邻章。故旧版按标题卷/话合成的组不代表
provider版本分区；本次沿官网完整链连接，不把无编号项目误禁续。

只按业务cid合并重复项，不删不同ID同标题。保留原chapter:work:cid:pageCount
身份、标题、页数与数字元数据，以及语言Cookie、镜像、封禁和图片访问规则。
此结论适用于现有平面chapterlistload解析器；如站点增加真正独立版本栏目，
须以其栏目和阅读器边界重新分组，不能继续跨版本连接。固定上游949dea2的
MangabzTheme同样逐项消费原目录。依据为Koma审计目录中的
static-provider-bz-adjacency.json（原站响应摘要与5个阅读页邻章），候选检查
另记static-*；不以本机构建替代App普通路线验收。


## 2026-11-23 最终候选回归

候选版本0.1.17由最终.koma包内WASM的source_info与manifest一致读回。5部完整目录。
目录逐项核ID、标题、原显示顺序、元数据和完整位置；实际执行App现有投影、
章序、邻章函数及反向显示投影，get_pages代表回归独立记录。原件同响应回放
与最终包代表性真实HTTP均保留于Koma审计static-expanded/及static-final-packages.json。
这些结果不冒充设备安装、图片解码或普通App UI验收。
