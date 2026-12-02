# Props&Ops Cosplay Site

泰国角色扮演圈的多年现场记录，从漫展比赛的舞台表演到场边合影，还能看到社群早年专门拍下的手作道具。 [原站资料](https://propsops.com/gallery/all/)

**v0.1.1 栏目与搜索。** 栏目直接进入原目录。关键词入口沿原实现处理，get_filters 返回空列表。

泰國 Cosplay 展會攝影檔案，收錄 Maruya 等漫展的現場紀錄和競賽照片。只收錄 [官網公開活動照片](https://propsops.com/gallery/all/)。網站另有私人攝影、影音與社群區，均不在此源收錄範圍。分級為 `safe`，依據 [站方的公開活動檔案定位](https://propsops.com/about) 和實查樣本，原站未另行發布年齡級別。

| 操作 | 原站對照與 Koma 行為 |
| --- | --- |
| 檔案／搜尋 | 保留 `/gallery/all/` 官網的活動排列。從職人名及活動名稱搜尋，可與年份相交。每頁 10 張卡片，封面由活動列表直出。原站沒有可核實的熱門排序。 |
| 詳情 | 活動頁標題、活動日期與攝影者資料。舊版活動資料缺項時省略。 |
| 章節 | 官網以主頁或 `loadpageN` 對應的 `setN.php` 呈現活動照片。每個公開分組成為一話，原組順序用來續讀。 |
| 頁表／圖片 | 按 HTML 中 `a.lightbox[href]` 連到站方的 JPEG/PNG/WebP/GIF 的順序給出原圖，排除縮圖、影片與站外嵌入。每個分組只讀一份文件。 |

固定對照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的候選目錄及 [Maruya 47 官方頁](https://propsops.com/gallery/2026/maruya47/)。上游無本站擴展或 Mihon ID。Koma 的 `search` 接收年份及游標，`get_chapters` 與 `get_pages` 分別處理分組與單組圖表；`get_image_request` 只放行站方活動原圖。普通請求不讀 HTTP 響應頭。

真機查「Maruya」+「2026」，打開 #47 的四組照片，再驗證 Happy Full Day 舊式未分組相冊。
