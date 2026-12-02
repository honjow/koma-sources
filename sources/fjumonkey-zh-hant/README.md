# 輔大猴・四格漫畫

## 站点简介

輔大猴用四格記下台灣生活裡的小尷尬和臨時冒出的怪點子。短短幾格就抖出包袱，讀起來像朋友在講自己今天又碰到什麼怪事。

简介资料见[原站](https://fjumonkey.pixnet.net/blog)。

作者原部落格「[專欄]四格漫畫」：https://fjumonkey.pixnet.net/blog/categories/1708975 。僅這個個人漫畫分類，按實際next逐頁瀏覽，不掃6頁、不把頁數乘每頁數當總量。每post獨立作品、一個完整閱讀單元，原標題不改；chapterNumber/volumeNumber=null，readingGroup=該作品MID，continuationEligible=false。Holly Plus標題中的59等數字不作全源章序。作者自署「輔大猴部落格」，正式作品評級/連載狀態/usage unknown。

source ID `com.fjumonkey.pixnet.zh-hant.koma`，0.1.4，ABI0.2，zh-Hant。能力為search/listings/mangaList/detail/chapters/pages/imageRequest；不提供home/filter/settings/credentials。short postID保原字符串，最多24位正數字，不經f64/usize；MID=`fjumonkey:zh-hant:post:<post>`、CID=`fjumonkeyread:zh-hant:post:<post>`、PID=`fjumonkeypage:zh-hant:post:<post>:<0-based ordinal>`，只有本地ordinal/頁計數轉整數。

目錄限定主`#article-area > #article-box > div.article[id]`，逐項原ID/data-article-link/h2 URL/標題/個人分類/直接img封面一致，按post去重。兩頁各12原身份已核，合併24；24作品只有14個不同cover URI，原49/48及47至39共11篇共享同一封面，合法保留所有作品。原next完整URI作cursor，驗可見當前頁、back/next連續；canonical/og只鎖原分類基礎URL（page2原站不含query）。本次實站六頁共63篇，末頁3篇及無下一頁已對照。

正文圖片可保留原頁明確提供的 `?v=` 加十位數字版本參數；完整URL仍由同一文章正文位置精確校驗，不接受任意查詢或跨作品圖片，目錄封面格式不變。

詳情主div.article無id、li.title無data-link，不探不存在屬性；核唯一主article、h2原URL/標題、canonical/og、meta author、PIXNET name/blog_id/post_id/AdultWarning=false。目錄原Person graph與詳情原BlogPosting分開驗；詳情核其author引用、url/@id/mainEntityOfPage/headline/articleSection/isPartOf/inLanguage及原datePublished，無合成graph。comscore/part與歸屬無關不鎖。共用成人模板不代表已啟用門檻，亦不推全站評級。

本次原詳情的`article-content-inner > img[src]`為直接img，沒有p包裝。圖片只收主正文全部img且原URI為作者HTTPS媒體合法形式，拒外域/未聲明的query/子目錄/重複圖/嵌入播放器或未知圖片樹。首《夏日玩水須知》原5JPEG完整保序：400×308標題P1、四幅600×380正文；不刪題字、邊框、版權，不裁四格、不轉碼/縮放。正文附文「⊕ 夏日玩水須知」「更多輔大猴四格漫畫...」、原Tag及原舊href都放詳情description的原文附記/原文連結；只保存文字，舊wretch連結不跟隨，不作現今目錄。原HTML父樹另保；不聲稱Reader圖片頁已排印原HTML文字。JSON-LD image1不是全篇。

**圖片兩個角色刻意不同：**

- MID封面（App實際pageId=MID且獨立mangaUrl與post一致）：只接受精確`http://pic.pimg.tw/fjumonkey/<10digits>-<positive digits>.jpg`或`https://pimg.1px.tw/fjumonkey/<10digits>-<positive digits>.jpg`兩種原聲明scheme/host/作者路徑，無query/任意子目錄/憑據；原樣返回URL、標準Firefox UA與該post Referer，0 metadata GET。前者對應目錄封面，後者可對應原詳情封面；不互相轉換、不稱alias或原體相同。此角色信任先前catalog/detail元數據配對，**不獨立重新驗證post→cover映射**；另一篇同作者合法媒體URI在MID/owner一致時也能被接受。這是明確的封面邊界，不誤報為正文歸屬檢查或安全阻塞。共享封面合法。
- PID正文：post/ordinal/mangaUrl一致，每次1 GET重新核該post主DOM、頁數、完整bodyURI逐字及ordinal，未在原DOM的同作者URI也拒絕。原媒體檔名不帶post，不用basename/HTTP別名推正文身份，不能套MID封面的較寬邊界。無pageId或chapterID作pageId拒絕。

每個正常metadata GET為SDK現有標準UA/原文章或分類Referer。圖片計畫明確標準Firefox UA/原post Referer，沒有登入/憑據/重試或URL重寫。get_listings 0 HTTP、browse每頁1 GET、detail/chapters/pages各1 GET、MID封面0 GET、PID正文計畫各1 GET。實際圖片位元組由App圖片層另外讀。公開封面已核同一地址和原Referer及UA。宿主宣告 `source_public_cover_user_agent_v1` 時，瀏覽、搜尋及詳情一併回傳原圖片請求頭，省去每張封面的 WASM 呼叫。舊宿主的圖片計畫及正文歸屬校驗沿原路徑。

2026-10-20圖標補交付：原header的30×30角色小圖未分發。Root實讀官方公司頁 `https://fjumonkey.cyberbiz.co/pages/about-us`，其明確將 `https://www.facebook.com/fjumonkeystore` 列為創辦人圖文創作粉絲頁；該頁og:title與og:image:alt均為「輔大猴 www.fjumonkey.com」，og:image明確聲明圖片ID `131077268_226348175528512_6961070914697872382_n.jpg`。本版採匿名200取得的完整720×720 JPEG原件（50149B），檔名icon.jpg，沒有轉碼、放大、描摹、裁切或加遮罩；原圖黃底、紅猴、文字與腳下橢圓均保留。這是官方認可作者標識，不是平台通用圖。原App槽尺寸與布局保持；197經普通文件選擇器導入0.1.1成功，Root已親看源包管理與Browse兩處原圖，完整紅猴標識清晰可辨；保留啟用狀態及索引URL。只驗本次圖標安裝／呈現，不擴大為正文、下載或cold。

只用凍結兩頁/首詳情做實際production Cpp HtmlHost+Lexbor/Wasmtime回放：兩頁24身份/next、共享封面未折疊、首詳情/一章/5頁、兩類封面與5正文計畫、有限非法參數與明示synthetic malformed HTML、真實ABI；各operation句柄末0只是資源關閉，並非0圖片。封面明示信任邊界也有一項獨立合成請求可接受的回放，不能把它改稱owner拒絕。無新live請求，不跑後頁/其它正文或舊源矩陣。

原68合同、page2補14、URI角色糾正5均保留；舊原REPORT的「首封面/正文完整URI相同」誤句已由獨立correction明確更正，不覆寫原凍結。源限制HTML<1MiB、每頁≤24項、每篇≤64圖、JSON深度≤64；結構不符明確拒絕，不猜URI回退。其餘23篇/後4頁/未來目錄/離線/Native unknown。原素材不隨包分發。

獨立clone `/private/tmp/Koma-sources-fjumonkey-zh-hant-20261015`，base `d5ee46d9821c40c2931161517d27027671e6f0c9`；交付證據 `/private/tmp/koma-fjumonkey-zh-hant-implementation-20261015`。保護全部舊凍結及主WIP，不改App/Kit/SDK/runner原件，不設備/commit/push/release。Root審完整diff/原合同後負責普通197驗收。


## 237 0.1.1 首篇普通正文（2026-10-23）

普通系统选择器首次导入正式0.1.1，登记64→65只新增本源，原64条完整记录及相对顺序保持。普通Browse显示12本，首篇《Holly Plus 59 - 夏日玩水須知》详情1章；开始阅读实际显示标题1/5，正常下一页显示完整绿狮老师提醒玩水安全的叙事图2/5，文字、人物与原版权行完整可见，无加载层。自然Back后详情立即显示继续第2/5页；持久会话精确绑定post38769301、正文ordinal1、pageIndex=1、totalPages=5、progressRatio=0.4、completed=false，原全部其他阅读对象保持。只接受本篇标题和首张叙事正文、自然返回及读态，不外推其余三正文、其他作品、全分页、下载或cold。

原件沿Koma既有237 category-membership的`fjumonkey011-native237-{gate,imported,browse,detail,title-reader,body,return}-001`与`fjumonkey011-native237-restored-anchor-002`；body/return保留完整原图、布局和命令回执，return另有reader.json。最终Browse原M组喵趣锚点、65项登记、10000ms/AWAKE、本轮传包与两scratch不存在均读回，租约已释放、哈希关闭。仅保留正常新装源及自然读态，未改源/App代码、版本、图标、偏好或新增下载。

## 分類搜索

搜索限定原「[專欄]四格漫畫」分類，以q及獨立數字游標重建查詢；站方next連結省略q，不能直接作下一次搜索。保原作者、分類、作品ID與標題。2026-10-28生產WASM真站「四格」首頁、次頁及第6末頁成功，隨機無匹配為空，JSON雙引號正確編碼；首項38769301與原目錄ID/標題一致，詳情和頁表成功。公開包及Native另驗。

0.1.3验证范围：30篇真实详情中24篇原正常的详情/目录/页表完整响应不变，6篇版本参数失败恢复；10篇不同作品实际正文图已核（标题卡另留并补中部正文，不充作品数）。237普通导入后，《雪中送炭》1/2原题字与2/2漫画正文、《夏日玩水須知》1/5原题字与5/5漫画均已亲审，稳定ID和标题读回不变。只记录两部具名首尾Native范围，不冒30部逐一实机；原三个源包、注册及阅读/搜索数据已逐字节恢复，电源与租约已恢复。

作品评论复用痞客邦公开文章留言。按原站页码加载顶层公开留言。
