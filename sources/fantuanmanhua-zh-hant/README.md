# 飯糰漫畫

繁體中文原創漫畫。收錄《奶奶回來了！》《要不要考慮喜歡我》等公開章節。平台也刊載恐怖、成人向戀愛與付費作品，因此包分級為 `suggestive`。本源只提供原站標記為匿名免費的章節。作品頁有完整版和會員說明時，以站上公布的權益為準。

| 操作 | 原站對照與 Koma 行為 |
| --- | --- |
| 排行／更新 | 官網的 `/cartoon/rank/{page}` 與 `/cartoon/update/{page}` 獨立取頁。每上游頁分至多兩個畫面，每頁 12 張卡片，封面直接用卡片的站方圖床 URL。 |
| 搜尋／篩選 | `/cartoon/search?query=…` 的漫畫結果可與卡片的連載狀態相交。只選狀態時用官網分類的 `vip=free` 與 `finish=serial/finished`。空列表終止翻頁。 |
| 詳情 | `/cartoon/{id}` 的標題、作者、標籤、簡介、封面和狀態。 |
| 章節 | 作品頁發出的匿名表單請求 `POST /ApiChapter/CartoonChapterList`。保留上游順序及識別碼，僅列出免費可讀話。顯示順序可反轉，續讀順序不變。 |
| 頁表／圖片 | 同一公共章節接口核對匿名權限與 `piccount`。按此數量生成頁身份。閱讀器每次只從 `/cartoon/{work}/{chapter}/{n}` 的首個 `img.cartoon_detail_img` 取指定頁，不掃描整話。封面直接下載。 |

固定對照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 `src/zh`、`src/all` 目錄與本站網頁，無同站擴展或可復用 Mihon ID。協議以 [原站說明](https://earl123.com/about)、[作品樣本](https://earl123.com/cartoon/6589) 及公開頁面腳本為據。Koma 的 `get_manga_list`、`search`、`get_manga`、`get_chapters`、`get_pages`、`get_image_request` 依上表映射。普通請求不讀 HTTP 響應頭。

真機用「要不要考慮喜歡我」打開第 1 話，檢查第 4→5 張及末張，然後切至第 2 話。切換連載狀態核對空詞篩選和搜尋交集。
