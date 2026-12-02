# 阿盧EPC

台灣漫畫家阿盧EPC的原創試閱。讀《詇虎為患》裡多年不見的竹馬重新同住，也看《樓下的姊姊》裡小鄰居如何把漫畫家姊姊逗得團團轉。部分為成人向。 [官網](https://aruepc.github.io/aruepc_officesite/)

## 移植前的源码对照

Keiyoushi 固定快照 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 的 5,453 份 Kotlin 與 Gradle 檔中沒有對應源。官網的 COMIC 試閱區和靜態頁為行為依據。

| 行為 | 官網到 Koma |
| --- | --- |
| 發現 | 官網為單頁作者檔案，無獨立漫畫首頁。get_listings 提供總覽、BL、GL 試閱，get_home 回傳 unsupported。 |
| 分頁篩選 | get_manga_list 從官網 COMIC 作品卡取封面、標題與同站試閱網址，忽略外站購買。args.page.cursor 每頁 10 件，末頁結束游標。 |
| 搜尋 | search 按作品名或作者及 BL / GL 作品卡標籤搜尋。分類未傳或為空字串皆顯示全部。 |
| 詳情 | get_manga 投影作者寫的作品簡介、封面與站方原標籤。 |
| 章節 | get_chapters 每部只提供一章公開試閱。整卷頁數指該試閱章公開的實際頁數。 |
| 閱讀 | get_pages 只採當前試閱頁 main 內的作品圖片，保持順序，排除購買指引。get_image_request 僅讀作者官網指定圖片目錄。 |
| 登入與設定 | 公開內容無需登入、購買或設定。 |

## v0.1.2 站点依据与浏览入口

[作者官網](https://aruepc.github.io/aruepc_officesite/) 的 COMIC 區可核對《詇虎為患》與《樓下的姊姊》情節及各卷試閱。試閱、BL、GL 直接進入各欄目，來源回傳空篩選。
