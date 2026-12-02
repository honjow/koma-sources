# 高灘地四格漫畫

新北市把辰光橋的約會、五股濕地的候鳥和樹林沐心池的小魚畫成四格。跟著簡筆角色閒逛，也能認識家門口的河濱生態。 [原站資料](https://www.hrcm.ntpc.gov.tw/Service/Publications/Comic)

分級為 `safe`，官網每組兩頁合為一張完整原圖。上述內容可在「漫畫1-2」及「漫畫15-16」找到。

## 移植前的源码对照

固定參考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，未找到此網域擴充。協議以[官網四格漫畫的檔案下載區](https://www.hrcm.ntpc.gov.tw/Service/Publications/Comic)為準。

| 原站 | Koma |
| --- | --- |
| 檔案下載區按原生頁碼標示，單頁列出所有附件 | `browse` 按原順序每頁八組，使用 `args.page.cursor` |
| 原站無此欄目單獨的搜尋及排序 | `search` 比對標題和頁碼，輸入關鍵詞後可反轉順序 |
| 每個附件為一張直接下載的 JPEG | `get_manga` 和 `get_chapters` 讀公開目錄；`get_pages` 以同一官網附件路徑還原一張原圖，不向目錄重送請求 |
| 目錄及圖片為匿名公開內容 | 不使用帳號或外部設定 |

驗收可搜尋「19-20」，再核對第二頁與最後一張「漫畫31-32」。
