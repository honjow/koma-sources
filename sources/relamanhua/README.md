# 熱辣漫畫

## 0.1.1 簡介與多語言顯示

熱辣漫畫收錄戀愛、冒險、奇幻、校園等題材。普通瀏覽為免費作品，搜尋亦可能列出付費作品，其鎖定預覽不等於完整正文。

零參 `source_info` 固定使用以上基準簡介；`metadata.localization` 僅新增 `source.description` 的繁中、簡中與英文文案，供支援的宿主顯示。

参考 [Keiyoushi Relamanhua](https://github.com/keiyoushi/extensions-source/tree/f1d882a93ef34a33dc4f4467753ad5f99eab43f4/src/zh/relamanhua)。`get_manga_list → list` 通过 `comics` 的 `theme` 和 `free_type=1` 打开免费题材；关键词继续走独立 `search/comic`，搜索结果可能有原站付费作品。

详情以站点 `path_word` 识别，章节以作品及 UUID 识别。逐分组分页取全目录，每组保留自己的阅读顺序；付费锁定的预览不作为完整正文。作品网页链接及直接输入原站链接的搜索沿用站点现行桌面和移动路由。

本次版本 0.1.4 的简介参考[站点资料](https://www.manga2024.com/filter)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。
