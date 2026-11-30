# 開心家庭網絡・連環漫畫

香港家庭議會在官網公開的繁體中文家庭短篇。每則連環漫畫各是一部作品、一章，封面及正文取自官網圖庫。分級為 `safe`，收錄範圍限定於官網連環漫畫專欄。

## 移植前的源码对照

固定參考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`。該版本 Kotlin 來源及模組設定無此網域，以[官網漫畫目錄](https://www.familycouncil.gov.hk/tc/but_family/comic_strips.html)及同頁的 PrettyPhoto 連結為協議依據。

| 官網行為 | Koma 呼叫及對應實作 |
| --- | --- |
| `.comic_strips_div` 含各篇封面、標題、日期與完整圖組 | `get_listings` 只提供連環漫畫；`get_manga_list` → `browse` 按日期新到舊，依 `args.page.cursor` 每頁 8 篇 |
| 官網目錄為單頁，無依關鍵字或日期排序的請求 | `get_filters` 在宿主支援時開放空詞排序；`search` 可依標題或日期比對，再套用由舊到新的排序 |
| `prettyPhoto[gallery…]` 識別圖組，單圖舊篇從 `c{id}_1.jpg` 識別；各 `href` 就是正文 | `get_manga` 與 `get_chapters` 以圖組 ID 區分作品；`get_pages` 依原順序去除重複連結；`get_image_request` 校驗第一方 HTTPS 圖檔路徑 |
| 目錄和原圖皆可匿名瀏覽 | 不發送登入請求，不讀取站點帳號 |

本地核對可搜尋「媽Mi節」，開啟《媽Mi節快樂》後查看第 1、末頁，再測試空詞反向排序和分頁末尾。
