# 漫蛙漫画

## 0.1.1 簡介與多語言顯示

漫蛙漫畫（manwacn.cc）的榜單以韓漫為主，可以找到 BL、GL 和 TL 連載。同一部作品有時會分開列出台版和其他譯本。

零參 `source_info` 固定使用以上基準簡介；`metadata.localization` 僅新增 `source.description` 的繁中、簡中與英文文案，供支援的宿主顯示。

目录和搜索沿用上游的分类与搜索接口及其分页。`get_manga_list → list` 将新作、连载状态、地区和每周更新日发给原站 `/api/cate/`。`search` 仍用 `/api/search` 的标题、作者、标签字段。原有内容频道继续通过源设置选择。详情、章节、相关作品及分页页图沿用官网接口。当前域名 manwacn.cc 来自官网地址页 mwmw.cc，已验证其 check 接口。上游自动选择域名的逻辑暂待接入。保留官网作品数字 ID、章节路径、频道、台版去重及缺图占位过滤。

图片路径以 /en_images/ 开头时，封面和阅读页交给随包字节处理器。作品评论读取官网 /api/comments 的默认时间顺序。

237 调试宿主已从常规浏览入口显示《一拳超人原作版》首章首图。官网同话页表证实首图走加密路径，页面显示 1/17。作品评论面板显示了官网返回的评论。源包要求 Koma 1.5.5 或以上，以使用随包图片还原。

[上游固定模块](https://github.com/keiyoushi/extensions-source/tree/f1d882a93ef34a33dc4f4467753ad5f99eab43f4/src/zh/manwamanhua)

本次版本 0.1.4 的简介参考[站点资料](https://manwacn.cc/)。宿主按栏目 ID 恢复浏览位置，普通栏目请求不携带筛选；搜索筛选仅用于有关键词的入口。
