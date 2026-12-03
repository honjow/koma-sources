# みつばの

`com.hatopop.ja.koma` · `ja` · 0.1.0 · Koma 1.5.5+

[日文目录](https://hatopop.com/syoyu/) · [作者站](https://hatopop.com/) · [授权英文版梗概](https://crossinfworld.com/little_hero.html)

## 移植前的源码对照

Stage A 在 Kotatsu 与 Keiyoushi 的固定提交树核对作品名、域名和目录名，未找到该作者站的独立扩展。实现以作者站 `#s1` 的漫画目录、viewer HTML 和同站 [阅读脚本](https://hatopop.com/syoyu/comic/viewer/comic-lh.js?ver=20191014) 为上游依据。

| 行为 | Koma 调用 | 源内实现 |
| --- | --- | --- |
| 浏览与详情 | [BrowseViewModel] 的栏目、搜索及详情 | 一个作品条目，按作者站名、日文作品名或英文译名匹配。详情封面取目录首话的原站章图。 |
| 章表与顺序 | [SourceChapterListResolver] 从空游标请求 | `runtime.rs` 只读取漫画目录的 viewer 链接。正篇与番外各自按官网顺序续读，一批结束，共 15 话正篇、6 话番外。草图、试玩及小说有独立入口。 |
| 页表与图片 | [SourceChapterPageHydrator] 传入章节 ID，[ReaderPageSourceAdapter] 传入单页 URL | `viewer.rs` 用 `act` 绑定当前章节，用 `startP..=MAXpage` 构造同目录 JPEG。番外 `ex4` 从 `ex4_000.jpg` 到 `ex4_005.jpg`。页表不读取 JPEG，图片解析直接返回图链。 |
| 登录与设置 | 标准匿名 HTTP 调用 | 无登录、筛选或专属设置。HTTP 或 viewer 字段错误沿 SDK 错误合同返回。 |

通用入口见 [single_work_source.rs](../single_work_source.rs)，站点解析见 [runtime.rs](src/runtime.rs)，图标原件见 [ASSET_SOURCES.md](ASSET_SOURCES.md)。

[BrowseViewModel]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/viewmodel/BrowseViewModel.ets
[SourceChapterListResolver]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterListResolver.ets
[SourceChapterPageHydrator]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/SourceChapterPageHydrator.ets
[ReaderPageSourceAdapter]: https://github.com/honjow/Koma/blob/master/entry/src/main/ets/model/ReaderPageSourceAdapter.ets

## 五语简介

### zh-Hans

异世界的人以职分相称，五年级女孩 Sawa 放学后被一道强光卷入那里，只能以“黎明勇者”的身份行动。她和从者、短剑、女骑士联手阻止女巫的黑雾吞没世界，也寻找回家的路，わかさ在个人站刊载的原创奇幻长篇包含 15 话正篇和 6 话番外。

### zh-Hant

放學路上一陣強光，把小學五年級的 Sawa 帶到一個以職分稱呼彼此的世界，在那裡她得以「黎明勇者」的身分行動。為了找到回家的路，她和從者、短劍、女騎士一同抵抗女巫的黑霧，わかさ在個人網站刊載的原創奇幻長篇收錄本篇 15 話、番外 6 話。

### en

To get home, fifth-grader Sawa must answer to “Dawn Hero” in a world where people go by their roles, after a flash of light sweeps her there on her way home from school. She joins Servant, Dagger and Lady Knight to stop a witch’s black fog from swallowing that world in Wakasa’s original fantasy, posted on the artist’s site in 15 main episodes and six extras.

### ja

魔女の黒い霧が迫る異世界へ、放課後のまばゆい光にさらわれた小学5年生のサワは、互いを役割で呼び合うその地で「黎明の勇者」として振る舞うことになる。従者、小剣、女騎士とともに霧を食い止め、元の世界への帰り道を探す、わかさの個人サイト連載の創作ファンタジーで、本編15話と番外編6話を収録。

### ko

‘새벽의 용사’라는 호칭을 얻은 초등학교 5학년 사와는 하굣길에 강한 빛에 휩쓸려, 서로를 이름 대신 역할로 부르는 세계에 떨어졌다. 수행원, 단검, 여성 기사와 함께 마녀의 검은 안개를 막고 집으로 돌아갈 길을 찾는 이야기로, 와카사의 개인 사이트에 연재된 창작 판타지 본편 15화와 외전 6화를 담았다.
