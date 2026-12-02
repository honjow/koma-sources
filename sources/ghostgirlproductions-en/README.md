# GhostGirl Productions

惠特妮庫里既拍角色扮演者的近距離肖像，也在動漫展捕捉比賽登臺的瞬間，服裝細節與舞臺氣勢各有看頭。 [原站資料](https://www.ghostgirlproductions.com/portfolio) [原站資料1](https://www.ghostgirlproductions.com/event-portfolio)

書源版本 0.1.1。最低支援 Koma 1.5.5。僅讀公開 Cosplay 攝影，其中部分造型服裝有露膚，採 suggestive 與 nsfw=false。圖示來源見 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

## 移植前的源码对照

已檢查 [Keiyoushi 固定上游快照](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的 5,561 個 Kotlin 與 Gradle Kotlin 檔案。查無對應擴充，以下依官方匿名頁面與 CDN 行為移植。

| 行為 | 官方請求與結果 | Koma 介面 |
| --- | --- | --- |
| 發現與翻頁 | 官方 /portfolio 的 Cosplay 與 Cosplay Competitions 卡片。目錄提供原生照片封面，兩本作品集中在一頁。 | get_listings 提供一個公開相冊欄目。get_manga_list 對外頁游標結束於第 1 頁。 |
| 搜尋與篩選 | 官網作品集無熱門榜及發布日期排序。 | search 對標題、活動名稱與說明做比對，可選原站順序或倒序。關鍵詞 Otakon 命中比賽作品集。 |
| 詳情、相冊與頁序 | 官方 /cosplay-photography 與 /event-portfolio 頁面的照片 slideshow。部分網站 SEO 標題與作品集卡片名稱不同，以卡片為準。 | get_manga 取首張照片縮圖。get_chapters 每作品集一章，get_pages 跳過重複的縮略圖軌。 |
| 圖片 | images.squarespace-cdn.com 上該攝影者的公開資產。封面請求官方 750w 顯示規格，正文取原圖。 | get_image_request 驗證來源與路徑，返回實圖地址。 |
| 登入、設定與首頁 | 公開相冊可匿名開啟。 | 不聲明登入、設定項或獨立首頁。 |
