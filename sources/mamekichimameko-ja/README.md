# まめきちまめこニートの日常

**zh-Hans**

狗狗小町和猫咪塔比、辛巴、梅洛时常抢了主角的戏。まめきちまめこ把自己和姐姐、家人及猫狗相处时的忙乱与笑料，画成一篇篇日记漫画。

**zh-Hant**

狗狗小町和貓咪塔比、辛巴、梅洛常常搶走主角的戲。まめきちまめこ把自己和姊姊、家人及貓狗相處時的手忙腳亂，畫成一篇篇有笑料的日記漫畫。

**en**

Komachi the dog and the cats Tabi, Simba and Melo often steal the scene. Mamekichi Mameko draws the small disasters and absurd moments of life with her sister, her family and her pets as diary comics.

**ja**

犬のこまちと猫のタビ、シンバ、メロが、しばしば主役をさらう。まめきちまめこが、姉や家族、犬猫たちとの暮らしで起きる小さな騒動を日記漫画に描く。

**ko**

강아지 고마치와 고양이 타비, 심바, 메로가 걸핏하면 주인공 자리를 빼앗는다. 마메키치 마메코는 언니와 가족, 반려동물과 지내며 겪는 소동과 웃음을 일기 만화로 그린다.

## 移植前的源码对照

- 以作者官网侧栏的 12 个主要漫画分类和 Livedoor 博客搜索作为参考。Koma 的栏目请求由 `run_get_listings` 返回官网名称，`run_get_manga_list` 与 `run_search` 解析归档卡片，通过 `args.page.cursor` 接续站方同一归档的 `rel=next`。分类列表保持官网顺序；宠物、家人排在前面。广告分类不单独接入。
- 原站每篇日记漫画是一个独立条目，Koma 列表以博客文章 ID 作为作品 ID，详情页每篇提供一个可读章节。`SourceChapterListResolver.ets` 进入详情时仅获取这一篇，分类归档则随列表翻页。列表会跳过无图和只有通用站点图的卡片。请求沿用官网桌面模板，保持归档卡片和文章正文结构一致。
- 详情、章节和阅读共用 `story`。从 `[itemprop=articleBody] .article-body-inner` 按顺序取作者自己的 Livedoor CDN PNG 漫画图片，排除指向商店或其他文章的配图、带告知标记的横幅和小装饰图。只有文字或无合格正文图时返回明确的章节不可用状态。`SourceChapterPageHydrator.ets` 调用 `run_get_pages` 获取这一篇的全部图片。
- [宠物归档](https://mamekichimameko.blog.jp/archives/cat_1244058.html) · [家人归档](https://mamekichimameko.blog.jp/archives/cat_1244029.html) · [博文搜索](https://mamekichimameko.blog.jp/search/%E7%8C%AB)
