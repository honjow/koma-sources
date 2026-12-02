# ACGNIP 港漫

香港漫畫平台，從鄭健和在《封神紀》裡重寫古代神話，到華小二用港漫的拳腳與線條畫出《拳皇14》的格鬥世界。 [原站资料](https://www.acgn.hk/list)

本源對接網站漫畫區，格鬥及成熟情節的整體分級為 suggestive。

Koma 直接打开各栏目。`get_filters` 中的筛选项使用 `scope: "search"`，随关键词提交。

## 移植前的源码对照

Keiyoushi 固定參照 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，未找到 ACGNIP 的公開擴充或 Mihon ID。以 [原站漫畫列表](https://www.acgn.hk/list) 的訪客路徑為準。

| Koma 調用 | 原站語義及實現 |
| --- | --- |
| `get_listings` / `get_manga_list` | `protocol.rs::catalogue_page` 讀 `/list?page=N`，站方每頁 20 部。只取漫畫卡片，封面沿用卡片原有 HTTPS 圖鏈。空頁終止。 |
| `get_filters` / `search` | 直接在公開漫畫列表按標題及站方的連載狀態取交集。搜尋以 12 條分頁。站內綜合新聞、小說和評論均不收錄。 |
| `get_manga` / `get_chapters` | `/detail/{id}` 提供書名、作者、封面與簡介。`/chapters/{id}` 的完整公開目錄按原站由早至晚順序輸出。 |
| `get_pages` / `get_image_request` | 用章 ID 開啟公開 `/chapter/{id}/`，讀取 `.ac-images` 中的簽名 JPEG 連結。首批用 `src`，延遲頁用 `data-original`，不收佔位圖。保留原有頁序並原樣轉交站方簽名。若簽名過期，重新進章可刷新站方頁表。 |
| 登入 / 設定 | 頁面打賞、收藏和登入功能不在收錄範圍。沒有憑據或額外設定。 |

可用「封神紀」「拳皇14」核對搜尋、完整章序與首末頁。Keiyoushi 未發現可核對的身份規則，作品與章分別沿用固定站方 ID。
