# 极速漫画

## 0.1.1 簡介與多語言顯示

極速漫畫兼收日本長篇漫畫與經典香港武俠漫畫，從戰國歷史讀到港式功夫江湖，想換口味很方便。

零參 `source_info` 固定使用以上基準簡介。支援在地化的宿主可從 `metadata.localization` 的 `source.description` 取得簡中、繁中、英文、日文及韓文文案。

参考 [Keiyoushi Jisu Manhua](https://github.com/keiyoushi/extensions-source/tree/f1d882a93ef34a33dc4f4467753ad5f99eab43f4/src/zh/jisumanhua) 与同一提交的 DM5 模板。

热门、更新与搜索使用桌面站，作品保留数值作品路径，章节保留站点的完整 `/ch…/` 路由。保留各组目录及顺序，区分原站下架和锁定。封面和正文各用所属页面的 Referer；章节需要动态地址时在请求单页时解析站点返回的图片数据。

章节评论用原站的 pagerdata，通过独立原站评论面板按页读取。
