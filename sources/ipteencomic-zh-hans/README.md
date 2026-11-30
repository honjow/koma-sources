# 知识产权Teen地・漫画系列

收录香港知识产权署教育网站的简体中文漫画栏目，包括知识产权入门到孙子兵法系列。原站面向青少年与教学用途，分级为 `safe`。

## 移植前的源码对照

固定参考 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`，对应域名无扩展。以[简中漫画页](https://www.ip-kids.gov.hk/sc/comics/index.html)加载的 `vaildUrl.js` 及 [知识产权署的漫画数据](https://www.ipd.gov.hk/filemanager/ipd/Comic/sc/list_Comic_267.js)为准。

| 原站 | Koma |
| --- | --- |
| `global.js` 从 `category` 分组，按 `comic` 数组内的顺序排列同一组的漫画 | `get_manga_list` 和 `search` → `catalog`，只解析数据数组。默认依原站系列分组，每页 12 篇，最后一页不发游标 |
| 原站以三个系列分组，无独立漫画检索接口 | `get_filters` 在宿主支持时开放空词分类和倒序。可按标题及系列关键词查找，再取分类交集 |
| 卡片的 `url` 同时用于原图缩略显示及点击展开，目录没有独立漫画详情页 | `details` 返回作者与系列，使用上传目录编号为作品 ID，目录恢复到所属系列锚点 |
| 每条是一段完整漫画图 | `get_chapters` 对应一章，`get_pages` 返回第一方原图，`get_image_request` 只接受简中漫画 HTTPS 上传路径 |
| 简中目录及正文均可匿名读取 | 不使用账号及外部设置 |

本地验证建议搜索「兵法」并选第三系列，检查无匹配交集及末页。
