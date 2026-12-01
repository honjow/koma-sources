# 阿布熊 Abukuma

WÜNAU 的阿布熊與鵝吉繁體中文故事，包括《雨天過後》《耶穌關門》。只收錄站方明確標記為漫畫且匿名完整公開的作品。站點也有插畫、製作札記與動畫，這些內容不進入書源。[官網](https://wunau.com/abukuma)

## 移植前的源码对照

Keiyoushi 固定快照 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 的 5,453 份 Kotlin 與 Gradle 檔中沒有對應源。以官網 Framer 公開 HTML 與 Cloudflare Images 作品內容為依據。

| 行為 | 官網到 Koma |
| --- | --- |
| 首頁與發現 | get_home 對應官網精選作品區的漫畫部分。get_listings 提供精選與全部漫畫。 |
| 列表及分頁 | get_manga_list 從標記作品卡取分類、標題、封面與網址，只保留漫畫。對不同裝置的重複卡片按作品 ID 去重。讀取 args.page.cursor 後按每頁 12 件切分。 |
| 搜尋篩選 | 原站沒有漫畫搜尋。search 在完整漫畫目錄匹配作品名及作者。缺少排序或空字串保留原順序，可反向搜尋。 |
| 詳情章節 | get_manga 取原站 h1 與第一頁漫畫作為詳情封面。每部短篇一章，get_chapters 從作品內容求取頁數。 |
| 正文及圖請求 | get_pages 只取站方「內容」區內依序列出的作品圖，維持所有公開頁。get_image_request 只接受指定的漫畫圖片 CDN 路徑與 Framer 封面格式。 |
| 登入與設定 | 不需登入或設定。 |
