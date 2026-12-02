# 巴哈姆特 GNN Cosplay 圖集

巴哈姆特記者走進開拓動漫祭和亞洲動漫創作展，拍下臺灣角色扮演者的服裝細節、道具與合影，留下展場裡的人情味。 [原站資料](https://gnn.gamer.com.tw/detail.php?sn=199695) [原站資料1](https://gnn.gamer.com.tw/detail.php?sn=310440)

書源版本 0.1.1。最低支援 Koma 1.5.5。僅讀公開 Cosplay 攝影，其中部分造型服裝有露膚，採 suggestive 與 nsfw=false。圖示來源見 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

## 移植前的源码对照

已檢查 [Keiyoushi 固定上游快照](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的 5,561 個 Kotlin 與 Gradle Kotlin 檔案。查無對應擴充，以下依官方匿名頁面與 CDN 行為移植。

| 行為 | 官方請求與結果 | Koma 介面 |
| --- | --- | --- |
| 發現與翻頁 | 官方 search_tag.php 的 cosplay 與開拓動漫祭標籤。依分頁連結，保留發佈順序。 | get_listings 提供最新圖集及開拓動漫祭。get_manga_list 依 args.page.cursor 取標籤頁。 |
| 搜尋與篩選 | 原站標籤頁橫跨不同新聞版面，只有歸屬於圖輯的標題與真實封面可進結果。 | search 支援繁中標題子字串與活動範圍交集，過濾後每次最多向後檢視三張原站標籤頁。以原站下一頁連結判斷短頁。 |
| 詳情、相冊與頁序 | detail.php?sn={id}，正文圖片是 .GN-lbox3B 中具名 gnnPIC 的相片，移除重新整理用的查詢字串並保留順序。 | get_manga 取 Open Graph 封面，必要時用首張正文照片。get_chapters 每報導一章，get_pages 返回整篇圖序。 |
| 圖片 | p2.bahamut.com.tw 的公開 /B/ 原圖。 | get_image_request 驗證來源與路徑，返回實圖地址。 |
| 登入、設定與首頁 | 公開相冊可匿名開啟。 | 不聲明登入、設定項或獨立首頁。 |
