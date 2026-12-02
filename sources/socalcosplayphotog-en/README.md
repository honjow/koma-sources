# SoCal Cosplay Photog

[官方目錄](https://socalcosplayphotog.com/featuredcosplayer/)。攝影者 JC 的 Anime Expo 現場影像和 Featured Cosplayer 人物攝影。

書源版本 0.1.1。最低支援 Koma 1.5.5。僅讀公開 Cosplay 攝影，其中部分造型服裝有露膚，採 suggestive 與 nsfw=false。圖示來源見 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

## 移植前的源码对照

已檢查 [Keiyoushi 固定上游快照](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3) 的 5,561 個 Kotlin 與 Gradle Kotlin 檔案。查無對應擴充，以下依官方匿名頁面與 CDN 行為移植。

| 行為 | 官方請求與結果 | Koma 介面 |
| --- | --- | --- |
| 發現與翻頁 | 攝影網站的 /featuredcosplayer/ 連到公開人物文章，另有 /anime-expo/ 的 FooGallery 現場攝影。 | get_listings 提供公開相冊。get_manga_list 按目錄每頁六個候選，依來源索引位置前進。 |
| 搜尋與篩選 | WordPress posts 與 pages 分開供應人物文章與展會靜態頁。分頁以目錄長度判斷。將三條已確認的重定向換成目前的文章代號。缺圖與受保護條目跳過。 | search 在官網可見人物名稱和展會名中查找，沿用原站順序，並相容舊搜尋請求的倒序參數。 |
| 詳情、相冊與頁序 | 人物文章讀取 WordPress REST content.rendered，展會相冊取 FooGallery 的原圖連結。 | get_manga 以首張真實照片為封面。get_chapters 每相冊一章，get_pages 保留文章或 FooGallery 的原本圖序。 |
| 圖片 | 站點的 /featured/、/wp-content/uploads/ 及攝影者 photostakenbyjc.com 的 /plinks/1featcosplayers/ 公開真實圖片。忽略縮略圖快取及社群內嵌。 | get_image_request 驗證來源與路徑，返回實圖地址。 |
| 登入、設定與首頁 | 公開相冊可匿名開啟。 | 不聲明登入、設定項或獨立首頁。 |

`get_filters` 的篩選列表為空。欄目沿用原目錄，`search` 繼續處理關鍵詞和舊請求參數。

圖示取自攝影者 JC 的同名攝影官網，其網址也由 [Anime Expo 報導](https://socalcosplayphotog.com/anime-expo/) 連出。
