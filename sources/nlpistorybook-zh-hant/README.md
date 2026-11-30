# 圓夢繪本

國立公共資訊圖書館的公開中文原創繪本選集。只收錄已確認繁體中文文字與插圖同頁呈現的版本，保留官網單頁閱覽順序。

## 移植前的源码对照

- Keiyoushi 固定提交 `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` 的 Kotlin 與 Gradle 原始碼未找到這個網域。以[館方首頁](https://storybook.nlpi.edu.tw/)、[書目](https://storybook.nlpi.edu.tw/book-single.aspx?BookNO=261)、[閱讀器](https://storybook.nlpi.edu.tw/playbook2.aspx?NO=261)及[公開頁序](https://storybook.nlpi.edu.tw/json/261.json)為協定依據。
- 收錄範圍為官網首頁策展中 11 冊已核驗的中文繪本。中文文字需另合成圖層的繪本不納入選集，省去正文漏字。首頁的搜尋表單把檢索詞存於 ASP.NET 工作階段。本源對同一批公開書展資料作不分大小寫的書名包含搜索，換頁無需工作階段。
- 圖書館定位、兒童閱讀資源與作品內容均符合全年齡。參見[圖書館說明](https://www.nlpi.edu.tw/DigitalCollection/ByTopic/DigitalMedia041Copy.htm)。

| 官網行為 | Koma 對照 |
| --- | --- |
| 社會情緒學習、上架時間、首頁策展 | `runtime.rs` 接 `get_listings`，`protocol.rs::browse` 讀相應策展區塊。上架時間取自館方書目，上架同日保留原站順序。按 `args.page.cursor` 每頁 8 筆，先篩選與去重，最後決定游標。 |
| 首頁封面與書名 | 書名搜索可疊加書展篩選。封面直接使用 `upload/cover/` 的圖檔。 |
| 單冊書目 | `details` 讀書名、著者、主題、適讀年齡與簡介。 |
| 官網單頁閱覽 | `book_manifest` 按閱讀器指向的 JSON，保留 `pages[].img` 原序，跳過跨頁排版中無圖的格子。單冊是一章。朗讀與翻頁音效可在原站使用。 |
| 公開圖片、無帳號 | `image_request` 僅接受官網的封面與繪本圖片位址。 |

建議真機覆核：社會情緒學習翻頁與原創之星篩選、上架時間切換、`會說話的洞` 搜索及由首頁讀到末頁。
