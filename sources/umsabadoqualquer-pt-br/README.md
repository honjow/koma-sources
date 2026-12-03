# Um Sábado Qualquer

**zh-Hans**

上帝刚开始创造世界，卡洛斯·鲁阿斯就让亚当、夏娃和达尔文轮番来添乱。创世笑话之外，他也画猫狗朝夕相处的趣事，以及《Mundo Avesso》中把日常常理翻个面的短篇。

**zh-Hant**

上帝才剛動手創造世界，卡洛斯・魯阿斯就讓亞當、夏娃和達爾文輪番來攪局。創世笑話之外，他也畫貓狗相處的趣事，以及《Mundo Avesso》裡把日常常理翻個面的短篇。

**en**

God has barely started creating the world before Adam, Eve and Darwin complicate things in Carlos Ruas’s strips. He also finds jokes in cats and dogs living together and turns everyday logic upside down in Mundo Avesso.

**ja**

神が世界をつくり始めたそばから、アダムやイヴ、ダーウィンが話をややこしくする。カルロス・ルアスは天地創造を笑いに変え、犬と猫が一緒に暮らす面白さや、日常の常識をひっくり返す『Mundo Avesso』も描く。

**ko**

신이 막 세상을 창조하기 시작하자 아담과 하와, 다윈이 차례로 끼어들어 일을 복잡하게 만든다. 카를루스 후아스는 창조 이야기로 농담을 건네고, 개와 고양이가 함께 사는 일상과 상식을 뒤집는 《Mundo Avesso》도 그린다.

## 移植前的源码对照

- 以官网三个漫画栏目及 WordPress REST 集合作为参考。`fixed_comic_catalogue.rs` 把三个原站栏目作为 Koma 作品，搜索匹配栏目名和作者名，允许省略重音。主系列与官网栏目的查询条件一致，排除 150、132 和 140；另外两部按 150、132 分别读取。
- `SourceChapterListResolver.ets` 的 `args.page.cursor` 由 `run_get_chapters` 消费。每批读 100 条，按原站发表日期从旧到新。同一轮分页使用固定的 WordPress 本地时间上界，游标保存栏目、REST 页和原始记录偏移。纯文字、纯视频和无法提取站内漫画图的帖子跳过，阅读位置仍按原始记录计算。2013 年的无标题导航图按原站 ID 排除，无标题正文沿用宿主的章节标题回退。短页或 WordPress 的特定越界错误结束分页，普通 HTTP 与传输失败保留错误。
- `SourceChapterPageHydrator.ets` 按章节 ID 调用 `run_get_pages`，用同一栏目条件查询单篇并重新提取 `content.rendered`。图片按正文顺序，优先原图和懒加载地址，将 Jetpack 的本站图片映射回原上传路径。封面和正文使用公开图片，无登录、筛选或设置。
- [Um Sábado Qualquer](https://www.umsabadoqualquer.com/tirinhas/um-sabado-qualquer/) · [Cães e Gatos](https://www.umsabadoqualquer.com/tirinhas/caes-e-gatos/) · [Mundo Avesso](https://www.umsabadoqualquer.com/tirinhas/mundo-avesso/)
