# cosplay.photo

Fabrice Fiorucci 的公開角色扮演攝影作品集。收錄官網公開的作品集及一期雜誌封面輪播，適合依原站順序閱覽成套照片。造型照含戲服與戰鬥題材，標記 suggestive。

## 移植前的源码对照

- Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 Kotlin 與 Gradle 原始碼未找到這個網域。對照[官網](https://cosplay.photo/)首頁輪播、[作品集](https://cosplay.photo/portfolio)的公開 HTML 及[燈箱程式](https://cosplay.photo/assets/comics/portfolio.js?v=20261027b)。

| 官網行為 | Koma 對照 |
| --- | --- |
| 作品集精選及首頁封面輪播 | `get_listings` 對應原站「Coups de cœur」及封面區。欄目只有一頁，無下一頁。 |
| 作品集標題和圖片描述 | `protocol.rs::browse` 搜索原文標題與圖片替代文字，可搭配範圍篩選。從 HTML 直接取得真圖封面。 |
| 作品集燈箱 | `gallery` 依 DOM 順序還原 `jpg` 備選圖。作品集是一章，章內依燈箱順序。 |
| 首頁雜誌封面 | 從 `#cp-carousel-slides` 解析 `src` 及 `data-src`，順序一致，封面是一個獨立作品。 |
| 匿名公開閱讀 | `image_request` 限官網兩個公開素材目錄。下單、活動取件碼和付費原檔都留在原站。 |

建議真機覆核：搜索 `Rey` 或 `Tintin`，開啟 `Le portfolio` 後跳到末頁，再切回首頁雜誌封面。
