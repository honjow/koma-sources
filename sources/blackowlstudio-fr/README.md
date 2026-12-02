# Black Owl Studio

法国创作搭档玛丽和马埃尔把魔兽世界的铠甲与塞尔达里的骷髅小子做成戏服，照片和制作记录都看得见手艺。 [原站资料](https://www.blackowlstudio.com/en/portfolio-cosplays/)

奇幻與戲服造型內容標記為 suggestive。

Koma 直接打开各栏目。`get_filters` 中的筛选项使用 `scope: "search"`，随关键词提交。

## 移植前的源码对照

- Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 Kotlin 與 Gradle 原始碼未找到這個網域。對照[法文 Cosplay 目錄](https://www.blackowlstudio.com/portfolio-cosplays/)及[作品相簿](https://www.blackowlstudio.com/portfolio/moniale/)。

| 官網行為 | Koma 對照 |
| --- | --- |
| Cosplay 目錄順序與縮圖 | `protocol.rs::browse` 僅讀 `.portfolio-grid` 內具官方圖片的作品。每頁 8 筆，游標源自 `args.page.cursor`。「最新」只向官網 WordPress REST 讀這批作品的發布日期，依日期倒序。 |
| 公開作品名稱 | 搜索直接對同一份目錄做不分大小寫的子字串匹配，並套用原站順序、倒序或發布日期。 |
| 單件作品詳細資料 | `details` 使用 `.portfolio-infos`，包含角色、系列與製作資料。 |
| 作品封面與 Fancybox 相簿 | `gallery` 先給主圖，再依網頁順序讀取相簿圖片，按 URL 去重。每件作品是一章，不讀旁邊的商店、文章或影片。 |
| 匿名公開圖片 | `image_request` 限定官網 `/wp-content/uploads/` 下的圖片。 |

建議真機覆核：目錄翻到第 2 頁，搜索 `Skull Kid`，再從封面滑到相簿末頁。
