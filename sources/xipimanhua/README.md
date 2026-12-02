# 嬉皮漫畫

## 站点简介

嬉皮的书库混合国漫和韩漫，热门里既有《一人之下》，也有《剑尊归来》《某天成为魔神》这类韩国武侠条漫。

## 0.1.1 簡介與多語言顯示

嬉皮漫畫的韓漫、國漫與日漫書庫，涵蓋穿越、玄幻、復仇、冒險與武俠等題材。

零參 `source_info` 固定使用以上基準簡介；`metadata.localization` 僅新增 `source.description` 的繁中、簡中與英文文案，供支援的宿主顯示。

参考 [Keiyoushi Xipi Manhua](https://github.com/keiyoushi/extensions-source/tree/f1d882a93ef34a33dc4f4467753ad5f99eab43f4/src/zh/xipimanhua)。`get_manga_list → list` 将原列表的地区、类型、连载状态与新上架排序映射到独立栏目。关键词和站内链接走原来入口。关键词搜索合并同作品的别名索引。作品保留原始 mid。

章节保留完整 hid，解码其中的所属作品和章节身份再请求页表。复用网页的页表排列和占位条目剔除规则。线路 1 和线路 2 继续使用站点默认 CDN，并兼容线路 9 的图床变体。该源限速沿用上游 API 的每秒四次。

本次版本 0.1.6 的简介参考[站点资料](https://m.hipmh.com/)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。
