# Humor Me

**zh-Hans**

高中生 Charlie 一边打工一边独自照顾弟弟 Lucian，却被明星 James 错当成跟踪他的男孩。动画师 Marvin 把这场误会画成一部带着喜剧节奏的青春连载。

**zh-Hant**

高中生 Charlie 一邊打工一邊獨自照顧弟弟 Lucian，卻被明星 James 誤以為是跟蹤他的男孩。動畫師 Marvin 把這場誤會畫成一部節奏明快的青春喜劇。

**en**

High-schooler Charlie juggles school, a job and raising her little brother Lucian, until celebrity James mistakes her for a boy who’s been stalking him. Animator Marvin turns the mix-up into a coming-of-age comedy.

**ja**

高校生のチャーリーはアルバイトをしながら幼い弟ルシアンを一人で育てている。そんな彼女を有名人のジェームズが自分につきまとう少年と勘違いする。アニメーターのマーヴィンが描く、すれ違いから始まる青春コメディ。

**ko**

고등학생 찰리는 아르바이트를 하며 어린 동생 루시안을 홀로 돌본다. 유명인 제임스가 그런 찰리를 자신을 따라다니는 남자애로 오해하면서, 애니메이터 마빈의 청춘 코미디가 시작된다.

## 移植前的源码对照

- 参考实现为官网作者归档和匿名 WordPress `comic` REST 集合，依据 Wave 92 Stage A 留存的记录与 Stage B 实网请求。官网仅有一部主连载。Koma 的搜索与作品列表调用 `run_search` 和 `run_get_manga_list`，以作品名或作者名匹配。详情入口 `run_get_manga` 返回第一卷原封面与法语官网链接。
- Koma 的 `SourceChapterListResolver.ets` 将作品 ID 和首游标传给 `run_get_chapters`。集合按公开 ID 升序、每批 100 条读到末页，只接受 `/fr/comic/`。`order::slot` 以作者归档的第 1、10、17、22 章分卷，依次保留卷封、章封、正文及章末附页，第 4 卷序章保留原站回顾。第 14 章第 3 页保留 WordPress ID 和错拼原链接，显示标题修正。两篇休更消息从阅读顺序中移除。第 23 章以 REST 为准。
- Koma 的 `SourceChapterPageHydrator.ets` 使用章节 ID 调用 `run_get_pages`，一次读取该条目的 `content.rendered`，按 DOM 顺序返回移动端正文切片。`run_get_image_request` 校验同站官方图片地址，无登录、筛选或设置。
- [法语作者归档](https://humormecomic.com/fr/archive-2/) · [公开 REST 集合](https://humormecomic.com/wp-json/wp/v2/comic?per_page=100&orderby=id&order=asc&_fields=id,link,slug,title)
