# 漫界（MetaManga）

台灣原創漫畫平台，包含《玄筆錄》等連載，以及比賽和自由投稿的短篇。作品可能由作者使用 AI 輔助製作。此源只收錄站方標記為 `teenager` 或 `young_adult` 的公開項目，分級為 `suggestive`。作品若有贊助入口，匿名閱讀仍以官方公開接口實際返回的權限為準。

## 移植前的原站對照

Keiyoushi 固定參照 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，查無本平台或可復用 Mihon ID。以下以漫界官網公開閱讀路徑及其前端 API 請求為準。

| Koma 操作 | 原站請求與結果 |
| --- | --- |
| `get_manga_list` | `GET /api/v1/comics?page=…&page_size=12`。正整數游標沿用站方頁序，分類、分級直接讀取 API 欄位。封面 URL 來自原站卡片資料。 |
| `get_filters`、`search` | 公開 `comic-categories` 字典提供題材。空詞使用作品 API，非空詞改用 `/api/v1/comics/search?keyword=…`。題材及刊載形式可與關鍵字交集，空結果終止翻頁。 |
| `get_manga`、`get_chapters` | 詳情 `/api/v1/comics/{id}`。連載使用 `/comics/{id}/chapters` 公開分頁及站方閱讀順序。短篇的修訂版獨立列出，無跨版本續讀。 |
| `get_pages` | 先核對作品年齡標記，再用 `/api/v1/chapters/{id}` 或 `/api/v1/comic-versions/{id}`。用站方頁號排序並保留原圖。 |
| `get_image_request` | 僅接受站方 `img.metamanga.ai` 公開漫畫圖像路徑，不附登入憑據。 |

真機可測《玄筆錄》第一話→第二話，以及《重來一次，我還是會遇見你》的 V1。站方欄位在缺資訊、權限拒絕或分級不符時按規則終止。
