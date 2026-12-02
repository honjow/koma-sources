# 0% Studio 漫畫書架

香港獨立漫畫書架，包括《三國演義》《聊齋志異》的改編和原創奇幻《星座宮神話》。只收錄書架中的公開漫畫，依志怪及戰鬥題材標示 `suggestive`。站內電影、專欄及會員功能不收錄。

## 移植前的源码对照

Keiyoushi 固定快照 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 未找到對應擴充或 Mihon ID。以 [官網漫畫書架](https://0studiohk.com/comic/) 及未登入公開讀頁為準，舊 madefrom.hk 目錄已遷至 0studiohk.com。

| Koma 調用 | 原站語義及實現 |
| --- | --- |
| `get_listings` / `get_manga_list` | `/comic/` 書架 HTML 的 `.ch-grid`，同一頁內去重行動版及桌面版的重複卡片。目錄每頁 8 部。 |
| `get_filters` / `search` | 舊搜尋請求仍可用書架顯示的「連載中」「不定期更新」與標題取交集。空結果無下一頁。 |
| `get_manga` / `get_chapters` | `?ch_series={id}` 的簡介及翻閱順序。從預設的全部章節保留原站章 ID 與順序，不從標題推定閱讀位置。 |
| `get_pages` | `?ch_episode={id}&ch_page=1` 一次讀取站方總頁數，生成有序且可穩定定位的同源頁地址。 |
| `get_image_request` | 只請求當前指定頁 HTML，從 `.ch-comic-image` 取得原站公開圖像。頁號須與 HTML 讀頁計數器相符。廣告、推薦圖及會員操作均不進入頁表。 |

`get_filters` 的篩選列表為空。欄目沿用原目錄，`search` 繼續處理關鍵詞和舊請求參數。

可用《星座宮神話》第 1 話及《三國演義》第 4 話驗證 6 頁順序、跨章與按需取頁。封面來自原站書架或作品詳情，無需先解析閱讀頁。
