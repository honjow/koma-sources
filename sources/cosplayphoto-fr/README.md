# cosplay.photo

法國蔚藍海岸攝影師用漫畫封面構圖拍角色扮演，把展會遇到的人物、親手縫製的衣服和打磨過的道具定格成肖像。 [原站资料](https://cosplay.photo/)

分級為 `suggestive`。

当前筛选面板为空。搜索仍接受旧请求传入的单项参数，以兼容既有预设。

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
