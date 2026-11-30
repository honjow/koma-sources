# 书源目录

本目录收录 Koma 的全部书源。每个子目录是一个独立的 Rust/WASM 源，源 ID、名称、版本与描述由 `SOURCE_INFO` 常量定义（多数在 `src/lib.rs`；kiutaku/xiutaku 共用 `sources/taku_gallery.rs`，simplyhentai-zh 用 `INFO_JSON` 常量），`metadata.json` 承载登录、章节顺序等运行时元数据。构建入口是仓库根的 `build.sh`，CI 会编译全部源并逐个校验元数据后打包发布。

下表按类别列出全部源，各类别按名称排序。"备注"来自各源 `SOURCE_INFO.description` 与 README，标注了内容分级、登录要求、收录边界等需要留意的点。

## 官方 IP / 游戏漫画

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="flamecomics/icon.png" width="24" alt=""> | flamecomics | Flame Comics | 英语图像漫画，人气和最新目录；排除纯小说及成人标记。 |
| <img src="theduckwebcomics/icon.png" width="24" alt=""> | theduckwebcomics | The Duck（全年龄漫画） | 固定 Everyone 分级的原创漫画目录，近期更新与完整按需页表。 |
| <img src="yawaspi-ja/icon.png" width="24" alt=""> | yawaspi-ja | やわらかスピリッツ | 小学館官方连载、过往作品和短篇；仅原站公开阅读话。 |
| <img src="hivetoons/icon.png" width="24" alt=""> | hivetoons | Hive Toon | 英语动作、奇幻与武侠韩漫；按原站人气、更新、题材与状态组织。 |
| <img src="mangabox-ja/icon.png" width="24" alt=""> | mangabox-ja | MangaBox | 日本官方原创漫画平台；仅公开非成人漫画话，复用随包XOR还原。 |
| <img src="mangareadorg/icon.png" width="24" alt=""> | mangareadorg | MangaRead.org | 英语漫画与韩漫目录；排除成人标记、色情题材及纯小说。 |
| <img src="ganma-ja/icon.png" width="24" alt=""> | ganma-ja | GANMA! | 日本原创漫画，公开话、人气榜与星期更新。 |
| <img src="voyceme/icon.png" width="24" alt=""> | voyceme | Voyce.Me Originals | 英语平台原创漫画，保守遵循访客阅读范围。 |
| <img src="webcomics-en/icon.png" width="24" alt=""> | webcomics-en | WebComics | 英语动作、奇幻、喜剧与科幻精选，公开章节。 |
| <img src="mangameets-ja/icon.png" width="24" alt=""> | mangameets-ja | マンガMeets | 集英社原创投稿漫画，提供周榜、最近更新与公开阅读。 |
| <img src="webkomph/icon.png" width="24" alt=""> | webkomph | WebKom | 菲律宾独立网络漫画平台，支持多题材浏览与公开章节。 |
| <img src="daysneo-ja/icon.png" width="24" alt=""> | daysneo-ja | DAYS NEO | 日本编辑与创作者漫画投稿平台，支持榜单、多维筛选与公开章节。 |
| <img src="jumprookie-ja/icon.png" width="24" alt=""> | jumprookie-ja | 少年 Jump Rookie! | 集英社公开原创投稿漫画平台，支持热门、最新、分类筛选与公开章节。 |
| <img src="namicomi-bg/icon.png" width="24" alt=""> | namicomi-bg | NamiComi（保加利亚语） | NamiComi 保加利亚语全年龄漫画分区，支持状态筛选与公开章节。 |
| <img src="mangashinchan-ja/icon.png" width="24" alt=""> | mangashinchan-ja | 漫画蜡笔小新（官方） | 双叶社官方《蜡笔小新》漫画平台，按日更新公开免费话（含 SpeedBinb 拼图还原）。 |
| <img src="comicessay-ja/icon.png" width="24" alt=""> | comicessay-ja | Comic Essay 剧场 | KADOKAWA 官方生活题材网络漫画平台，支持多分类、更新窗口与公开阅读。 |
| <img src="namicomi-hu/icon.png" width="24" alt=""> | namicomi-hu | NamiComi（匈牙利语） | NamiComi 匈牙利语全年龄漫画分区，支持状态筛选与公开章节。 |
| <img src="comicnettai-ja/icon.png" width="24" alt=""> | comicnettai-ja | COMIC熱帯 | 光文社官方网络漫画平台，公开漫画与精选连载（支持 Publus 拼图还原）。 |
| <img src="comicpolaris-ja/icon.png" width="24" alt=""> | comicpolaris-ja | COMICポラリス | Flex Comix 官方漫画平台，保留品牌内公开免费话（支持 ptimg 拼图还原）。 |
| <img src="namicomi-es-419/icon.png" width="24" alt=""> | namicomi-es-419 | NamiComi（拉美西班牙语） | NamiComi 拉美西语全年龄漫画分区，支持状态筛选与公开章节。 |
| <img src="zerosumonline-ja/icon.png" width="24" alt=""> | zerosumonline-ja | ゼロサムオンライン | 一迅社官方漫画平台，收录公开免费话及完整作品目录。 |
| <img src="swordscomic-en/icon.png" width="24" alt=""> | swordscomic-en | Swords Comic | Matthew Wills 原创奇幻搞笑短漫官方完整归档。 |
| <img src="dbmultiverse-en/icon.png" width="24" alt=""> | dbmultiverse-en | Dragon Ball Multiverse（英语） | DB Multiverse 官方英语主线与彩色版公开章节。 |
| <img src="saizensen-ja/icon.png" width="24" alt=""> | saizensen-ja | 最前线漫画 | 星海社最前線漫画公开区作品与免费章节（不含 Twi4）。 |
| <img src="schlockmercenary-en/icon.png" width="24" alt=""> | schlockmercenary-en | Schlock Mercenary | Howard Tayler 完结科幻喜剧二十卷日刊官方档案。 |
| <img src="foxtrot-en/icon.png" width="24" alt=""> | foxtrot-en | FoxTrot | Bill Amend 官方每日/周日漫画归档与年份筛选。 |
| <img src="namesake-en/icon.png" width="24" alt=""> | namesake-en | Namesake | Isabelle Melançon 与 Megan Lavey-Heaton 奇幻童话漫官方完整公开档案。 |
| <img src="poorlydrawnlines-en/icon.png" width="24" alt=""> | poorlydrawnlines-en | Poorly Drawn Lines | Reza Farazmand 官方荒诞四格漫画完整公开档案与年份筛选。 |
| <img src="buttersafe-en/icon.png" width="24" alt=""> | buttersafe-en | Buttersafe | Alex Culang 与 Raynato Castro 荒诞短漫官方公开档案与年份筛选。 |
| <img src="riceboy-en/icon.png" width="24" alt=""> | riceboy-en | Rice-Boy.com | Evan Dahm 官网四部奇幻长篇（Rice Boy / Order of Tales / Vattu / 3rd Voice）官方公开档案。 |
| <img src="badmachinery-en/icon.png" width="24" alt=""> | badmachinery-en | Bad Machinery | John Allison 经典探案长篇 21 部公开故事及原作者附言归档。 |
| <img src="savagechickens-en/icon.png" width="24" alt=""> | savagechickens-en | Savage Chickens | Doug Savage 经典便笺幽默短漫公开归档（排除新闻/非全年龄内容），支持年份与分类筛选。 |
| <img src="litterboxcomics-en/icon.png" width="24" alt=""> | litterboxcomics-en | Litterbox Comics | Francesca 家庭育儿与宠物日常讽刺短漫公开归档，支持标题搜索与分类筛选。 |
| <img src="monkeyuser-en/icon.png" width="24" alt=""> | monkeyuser-en | MonkeyUser | 程序员与工程日常幽默条漫官方公开归档，支持标题与标签检索。 |
| <img src="docrat-en/icon.png" width="24" alt=""> | docrat-en | Doctor Cat | 神经科医生猫幽默四格连载全量公开归档，支持标题搜索与年份筛选。 |
| <img src="gunnerkrigg-en/icon.png" width="24" alt=""> | gunnerkrigg-en | Gunnerkrigg Court | Tom Siddell 奇幻科幻长篇全量官方公开连载（103 章），支持章节排序与连载状态筛选。 |
| <img src="sleeplessdomain-en/icon.png" width="24" alt=""> | sleeplessdomain-en | Sleepless Domain | Mary Cagle 魔法少女悬疑长篇官方公开连载（含插话与完整章节列表）。 |
| <img src="turnoff-en/icon.png" width="24" alt=""> | turnoff-en | turnoff.us | Daniel Stori 程序员与系统开发短篇漫官方公开归档，支持空词多排序与关键词搜索。 |
| <img src="loadingartist-en/icon.png" width="24" alt=""> | loadingartist-en | Loading Artist | Gregor Czaykowski 公开幽默条漫归档（581 篇，直链缩略图），支持空词排序与关键词搜索。 |
| <img src="birdandmoon-en/icon.png" width="24" alt=""> | birdandmoon-en | Bird and Moon | Rosemary Mosco 自然与动物科普漫画公开归档（176 篇，含多图篇），支持排序与搜索。 |
| <img src="cucumberquest-en/icon.png" width="24" alt=""> | cucumberquest-en | Cucumber Quest | Gigi D.G. 奇幻冒险长篇全量官方公开连载（10 段 851 页，按需解析），支持状态筛选与章节排序。 |
| <img src="exocomics-en/icon.png" width="24" alt=""> | exocomics-en | Extra Ordinary | Li Chen 幽默日常短篇漫公开归档（773 篇，直链缩略图），支持正倒序切换与关键词检索。 |
| <img src="kiwiblitz-en/icon.png" width="24" alt=""> | kiwiblitz-en | Kiwi Blitz | Mary Cagle 科幻冒险长篇全量官方公开连载（27 个 Track），支持状态筛选与章节排序。 |
| <img src="phdcomics-en/icon.png" width="24" alt=""> | phdcomics-en | PHD Comics | Jorge Cham 经典校园与学术生活讽刺条漫归档（1997–2018 年 22 个年度章节）。 |
| <img src="harpygee-en/icon.png" width="24" alt=""> | harpygee-en | Harpy Gee | Brianne Drouhard 全彩奇幻冒险漫画全量官方归档（8 章 913 页），支持状态筛选与章节排序。 |
| <img src="diggercomic-en/icon.png" width="24" alt=""> | diggercomic-en | Digger | Ursula Vernon 雨果奖奇幻冒险长篇全量官方归档（12 章 770 页），支持状态筛选与章节排序。 |
| <img src="zenpencils-en/icon.png" width="24" alt=""> | zenpencils-en | Zen Pencils | Gavin Aung Than 名言插画漫画归档（217 篇非成人条漫），支持关键词检索与顺序切换。 |
| <img src="wormworldsaga-en/icon.png" width="24" alt=""> | wormworldsaga-en | The Wormworld Saga | Daniel Lieske 全彩长篇数字绘本连载官网正篇（14 章 2481 张有序切图），支持检索与章序切换。 |
| <img src="teadragonsociety-en/icon.png" width="24" alt=""> | teadragonsociety-en | The Tea Dragon Society | K. O'Neill 奇幻温情全年龄网漫初代故事全集（4 章 50 页），支持筛选、排序与续读。 |
| <img src="atomicrobo-en/icon.png" width="24" alt=""> | atomicrobo-en | Atomic Robo | Tesladyne 科幻冒险正传系列归档（17 卷 93 期），支持多列表分页、状态筛选与章节排序。 |
| <img src="copper-en/icon.png" width="24" alt=""> | copper-en | Copper | Kazu Kibuishi 全彩幻想小男孩与小狗画廊故事（44 篇完整归档），支持检索与章序切换。 |
| <img src="scurry-en/icon.png" width="24" alt=""> | scurry-en | Scurry | Mac Smith 动物末日冒险全彩长篇官网正篇（291 贴含 10 个 Episode 开篇），支持多图序阅读。 |
| <img src="superherogirl-en/icon.png" width="24" alt=""> | superherogirl-en | The Adventures of Superhero Girl | Faith Erin Hicks 艾斯纳奖全年龄黑白幽默超级英雄四格归档（100 篇）。 |
| <img src="ozyandmillie-en/icon.png" width="24" alt=""> | ozyandmillie-en | Ozy and Millie | Dana Simpson 经典全年龄动物幽默条漫全量官网归档（1998–2008 年 11 个年度 2231 篇）。 |
| <img src="monsterpulse-en/icon.png" width="24" alt=""> | monsterpulse-en | Monster Pulse | Magnolia Porter Siddell 奇幻少年连载正篇全集（40 章 1428 页），支持检索与章序切换。 |
| <img src="checkplease-en/icon.png" width="24" alt=""> | checkplease-en | Check, Please! | Ngozi Ukazu 大学冰球与烘焙青春网漫四学年公开正篇（96 帖），支持检索与续读。 |
| <img src="thepropertyofhate-en/icon.png" width="24" alt=""> | thepropertyofhate-en | The Property of Hate | Sarah Jolley 原创奇幻手绘网漫全量正篇（35 章 669 页），支持检索与章序切换。 |
| <img src="journeyupstream-en/icon.png" width="24" alt=""> | journeyupstream-en | Journey Upstream | Kiki / Jeyrol 狼群奇幻水彩网漫全量正篇（47 个更新批次 258 页），支持检索与续读。 |
| <img src="standstillstaysilent-en/icon.png" width="24" alt=""> | standstillstaysilent-en | Stand Still. Stay Silent | Minna Sundberg 北欧末日奇幻网漫两部完整正篇（40 章 1534 页），支持检索与完结筛选。 |
| <img src="lackadaisy-en/icon.png" width="24" alt=""> | lackadaisy-en | Lackadaisy | Tracy J. Butler 禁酒令时期猫拟人犯罪剧情漫画公开三卷正篇（3 卷 174 页），支持检索与跨卷续读。 |
| <img src="sakana-en/icon.png" width="24" alt=""> | sakana-en | Sakana | Mad Rupert 筑地鱼市日常幽默网漫公开主线（3 卷首与 26 章共 680 页），支持检索与章序切换。 |
| <img src="blindsprings-en/icon.png" width="24" alt=""> | blindsprings-en | Blindsprings | Kadi Fedoruk 森林精灵奇幻全彩网漫公开正篇及二部序章（9 单元 405 页），支持检索与跨章续读。 |
| <img src="daughterofthelilies-en/icon.png" width="24" alt=""> | daughterofthelilies-en | Daughter of the Lilies | Meg Syverud 与 Jessica “Yoko” Weaver 西幻奇幻网漫两部正篇（15 单元 424 页），支持检索与章序切换。 |
| <img src="strays-en/icon.png" width="24" alt=""> | strays-en | Strays | Samantha Whitten 与 Stacey Pefferkorn 奇幻冒险网漫三卷及尾声全集（19 单元 400 页），支持检索与完结筛选。 |
| <img src="thegamercat-en/icon.png" width="24" alt=""> | thegamercat-en | The GaMERCaT | Samantha Whitten 游戏日常条漫公开全集（311 篇），支持检索与零冗余跨篇预载。 |
| <img src="witchy-en/icon.png" width="24" alt=""> | witchy-en | Witchy | Ariel Slamet Ries 奇幻成长网漫公开六章正篇（6 章 417 页），支持检索与跨章续读。 |
| <img src="housepets-en/icon.png" width="24" alt=""> | housepets-en | Housepets! | Rick Griffin 拟人宠物日常幽默长篇条漫官方静态归档全集（2034 篇），支持检索与续读。 |
| <img src="howtobeawerewolf-en/icon.png" width="24" alt=""> | howtobeawerewolf-en | How to Be a Werewolf | Shawn Lenore 狼人奇幻冒险网漫正篇及番外（15 单元 1102 页），支持检索与跨章续读。 |
| <img src="fantuanmanhua-zh-hant/icon.png" width="24" alt=""> | fantuanmanhua-zh-hant | 飯糰漫畫 | 繁体中文原创漫画，收录免费公开连载与完结作品（如《奶奶回來了！》《要不要考慮喜歡我》），支持排名、更新、检索与连载状态筛选。 |
| <img src="propsops-th/icon.png" width="24" alt=""> | propsops-th | Props&Ops Cosplay Site | 泰国漫展与舞台 Cosplay 真人摄影档案（含 Maruya 等历年活动），支持活动/摄影者检索与年份筛选。 |
| <img src="comocosplay-ja/icon.png" width="24" alt=""> | comocosplay-ja | ComoCosplay | 日本 Cosplayer こも 的公开真人 Cosplay 摄影档案，支持角色检索与作品分类筛选。 |
| <img src="metamanga-zh-hant/icon.png" width="24" alt=""> | metamanga-zh-hant | 漫界 | 繁体中文原创漫画，收录站方公开青少年与青年向连载及短篇版本，支持题材与形式筛选。 |
| <img src="acosta-ja/icon.png" width="24" alt=""> | acosta-ja | acosta! | 日本 acosta! 官方漫展活动真人摄影档案，按摄影师分组收录新旧活动照片，支持地区筛选与检索。 |
| <img src="cosplaymode-ja/icon.png" width="24" alt=""> | cosplaymode-ja | COSPLAY MODE | 日本 COSPLAY MODE 官方 Snap 活动摄影栏目，收录漫展 Cosplay 真人照片，支持年份筛选与检索。 |
| <img src="acgnip-zh-hant/icon.png" width="24" alt=""> | acgnip-zh-hant | ACGNIP | 繁体中文港漫连载站（收录《封神紀》《拳皇14》等公开漫画），支持连载状态筛选与检索。 |
| <img src="zerostudio-zh-hant/icon.png" width="24" alt=""> | zerostudio-zh-hant | 0% Studio 漫畫書架 | 繁体中文公开漫画书架（收录《星座宮神話》《三國演義》等），按页解析原图，支持状态筛选与检索。 |
| <img src="nozlan-en/icon.png" width="24" alt=""> | nozlan-en | NoZLan | 真人漫展与专题 Cosplay 摄影档案（含 Ibaricon 等多分页活动），支持栏目与国家筛选及检索。 |
| <img src="tatamicomic-zh/icon.png" width="24" alt=""> | tatamicomic-zh | 四畳半漫画馆 | 简体中文翻译组漫画站（收录连载汉化与短篇作品，如《在梦见小镇相见吧》《Levius》），支持栏目检索。 |
| <img src="chinacos-ja/icon.png" width="24" alt=""> | chinacos-ja | 中華コスプレ大会 | 日本燕赵园官方中华风 Cosplay 大会摄影图库，支持历届与区域大会筛选及分页浏览。 |
| <img src="manylemons-en/icon.png" width="24" alt=""> | manylemons-en | ManyLemons | 英国漫展活动公开真人摄影档案（收录 AnimeCon、MegaCon 等多分组活动），支持排序切换与检索。 |
| <img src="tntb-comics-zh-hant/icon.png" width="24" alt=""> | tntb-comics-zh-hant | 臺南財稅漫畫展 | 繁体中文官方税务宣导漫画展归档，收录113–114年社会组与高中职组四格与主题漫画。 |
| <img src="worldcosplaysummit-ja/icon.png" width="24" alt=""> | worldcosplaysummit-ja | 世界コスプレサミット公式アーカイブ | 世界 Cosplay Summit 官网公开历史档案，收录 2016–2018 年百支参赛代表队真人摄影。 |
| <img src="dragonconphotos-en/icon.png" width="24" alt=""> | dragonconphotos-en | Dragon Con Photos · Adventures in Atlanta | Dragon Con 专题真人 Cosplay 现场摄影档案，收录 2023–2026 年高清图文画廊。 |
| <img src="familycouncil-zh-hant/icon.png" width="24" alt=""> | familycouncil-zh-hant | 開心家庭網絡・連環漫畫 | 繁体中文香港家庭议会公开连环漫画，收录36篇家庭生活图文短篇，支持排序与搜索。 |
| <img src="cospix-en/icon.png" width="24" alt=""> | cospix-en | Cospix | Cosplay 社区公开相簿摄影档案，支持稳定目录浏览、站内检索与高清照片阅读。 |
| <img src="g33khq-cosplay-en/icon.png" width="24" alt=""> | g33khq-cosplay-en | G33K-HQ Cosplay Galleries | 欧美漫展专题 Cosplay 真人现场摄影档案（收录 Fanime、GalaxyCon 等高清图文图集）。 |
| <img src="ipteencomic-zh-hans/icon.png" width="24" alt=""> | ipteencomic-zh-hans | 知识产权Teen地・漫画系列 | 简体中文香港知识产权署官方漫画系列，收录76篇教育漫画，支持三系列筛选与检索。 |
| <img src="plusultraphotos-en/icon.png" width="24" alt=""> | plusultraphotos-en | Plus Ultra Event Photos | 欧美漫展专题摄影与官方派对图库（Awesome Con、AnimeNYC 等多摄影师分章高清写真）。 |
| <img src="upcomingconsphotos-en/icon.png" width="24" alt=""> | upcomingconsphotos-en | UpcomingCons Convention Photos | 漫展公开活动摄影图库（收录 Anime Midwest、Meta Con 等现场图集）。 |
| <img src="bh3/icon.png" width="24" alt=""> | bh3 | 崩坏3 IP站 | 《崩坏3》IP站的官方漫画，按独立故事篇章收录。 |
| <img src="fgo-zh/icon.png" width="24" alt=""> | fgo-zh | 从漫画了解！Fate/Grand Order | 仅收录第一系列 |
| <img src="huanta-zh/icon.webp" width="24" alt=""> | huanta-zh | 幻塔官方中文漫画 | 每篇保留完整原图，评级未确认 |
| <img src="bns-zh-hant/icon.png" width="24" alt=""> | bns-zh-hant | 劍靈官方繁中漫畫 | 官方站繁中漫画阅读单元 |
| <img src="soc-zh/icon.png" width="24" alt=""> | soc-zh | 铃兰之剑中文・官方漫画 | TapTap 发布，单作品分级未确认 |
| <img src="magireco-zh/icon.png" width="24" alt=""> | magireco-zh | 魔法纪录官方漫画 | 第一季漫画，来自官方站 |
| <img src="protectors-zh/icon.png" width="24" alt=""> | protectors-zh | 那些需要守护的中文・官方漫画 | 收录 5 篇有官方发布标记的漫画 |
| <img src="majsoul-zh/icon.png" width="24" alt=""> | majsoul-zh | 雀魂官方漫画 | 每条官方记录一张原图 |
| <img src="digimonweb-zh/icon.png" width="24" alt=""> | digimonweb-zh | 数码宝贝官网 | 数码宝贝官网公开的中文漫画 |
| <img src="terrahistoricus/icon.png" width="24" alt=""> | terrahistoricus | 泰拉记事社 | 泰拉记事社 — 明日方舟官方漫画平台 |
| <img src="honorofkings-zh/icon.webp" width="24" alt=""> | honorofkings-zh | 王者荣耀世界观漫画 | 官网世界观体验站，保留原作者 |
| <img src="bluearchive-zh/icon.png" width="24" alt=""> | bluearchive-zh | 蔚蓝档案官方漫画 | Yostar 官方四格漫画 |
| <img src="onmyoji-zh/icon.png" width="24" alt=""> | onmyoji-zh | 阴阳师漫画屋 | 官方栏目与同人作者作品 |
| <img src="lol-zh/icon.png" width="24" alt=""> | lol-zh | 英雄联盟官方漫画 | 六个已核对系列；原站图片合同变更须重审 |
| <img src="genshin-zh/icon.png" width="24" alt=""> | genshin-zh | 原神官方漫画 | miHoYo 官网公开中文漫画 |
| <img src="pgr-zh/icon.webp" width="24" alt=""> | pgr-zh | 战双帕弥什官方漫画 | 保留接口实际作者字段 |
| <img src="dota2-zh/icon.png" width="24" alt=""> | dota2-zh | DOTA2官方漫画 | 官方 DOTA2 中国站漫画 |

## 漫画平台 / 聚合站

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="comicgardo-ja/icon.png" width="24" alt=""> | comicgardo-ja | Comic Gardo | Overlap 官方漫画，含轻小说改编、选集及完结作品；公开话使用随包瓦片还原。 |
| <img src="comiczenon-ja/icon.png" width="24" alt=""> | comiczenon-ja | Comic Zenon / ゼノンプラス | Coamix 官方漫画，含短篇、漫画奖与题材合集；保留锁定、下架规则。 |
| <img src="ichicomi-ja/icon.png" width="24" alt=""> | ichicomi-ja | 一迅プラス / Ichijin Plus | 一迅社官方漫画，按编辑部及题材整理；仅原站公开话，随包瓦片还原。 |
| <img src="comicogyaaa-ja/icon.png" width="24" alt=""> | comicogyaaa-ja | COMIC OGYAAA!! | 日本官方漫画，按原站栏目分类；公开话随包瓦片还原。 |
| <img src="feelweb-ja/icon.png" width="24" alt=""> | feelweb-ja | FEEL web | 日本官方漫画，按原站栏目分类；公开话随包瓦片还原。 |
| <img src="ourfeel-ja/icon.png" width="24" alt=""> | ourfeel-ja | OUR FEEL | 日本官方漫画，按原站栏目分类；公开话随包瓦片还原。 |
| <img src="comicearthstar-ja/icon.png" width="24" alt=""> | comicearthstar-ja | Comic Earth Star | Earth Star 官方漫画，含连载、完结及读切；仅原站公开话，随包瓦片还原。 |
| <img src="comicaction-ja/icon.png" width="24" alt=""> | comicaction-ja | webアクション | 双叶社官方连载、短篇与限时活动；公开话复用 GigaViewer 随包瓦片还原，付费话保留锁定。 |
| <img src="magcomi-ja/icon.png" width="24" alt=""> | magcomi-ja | MAGCOMI | MAG Garden 官方漫画，含连载、短篇、漫画奖与题材合集；遵循匿名公开范围。 |
| <img src="comictrail-ja/icon.png" width="24" alt=""> | comictrail-ja | Comic Trail | 芳文社官方漫画，按连载中、完结、短篇整理；锁定话保留限制。 |
| <img src="kuragebunch-ja/icon.png" width="24" alt=""> | kuragebunch-ja | くらげバンチ | 新潮社官方连载、短篇与 KANATA；提供原站题材筛选，付费话保留锁定。 |
| <img src="mangapill-en/icon.png" width="24" alt=""> | mangapill-en | Mangapill | 英语漫画、短篇、同人及英语原创作品；完整题材多选、类型和状态筛选，原站已停止收录韩漫。 |
| <img src="nicovideoseiga-ja/icon.png" width="24" alt=""> | nicovideoseiga-ja | ニコニコ漫画 | 日本出版社官方连载与用户投稿；只读公开话，锁定/收费/下架话保留限制。 |
| <img src="mangataro-en/icon.png" width="24" alt=""> | mangataro-en | MangaTaro | 英语日漫、韩漫和国漫；按题材、类型、连载状态分类，正文不含小说。 |
| <img src="jiuermanhua/icon.png" width="24" alt=""> | jiuermanhua | 92漫画 | 92漫画收录连载分话、单行本及其他分组作品，书目按少年、少女、青年等读者分类整理。 |
| <img src="ikmmh-zh/icon.png" width="24" alt=""> | ikmmh-zh | 爱看漫 | 爱看漫的中文漫画连载，按站内分类组织；部分地区受原站访问限制。 |
| <img src="baozimh/icon.png" width="24" alt=""> | baozimh | 包子漫画 | 收录国漫及日本、韩国、欧美漫画，按地区、题材和连载状态分类。 |
| <img src="bikamanhua/icon.png" width="24" alt=""> | bikamanhua | 哔咔漫画（同名站） | bikamanhua.com 的漫画书库，按题材、人气与更新整理作品。这是同名网页站，与 Picacomic 账号服务不同。 |
| <img src="bilimanga/icon.png" width="24" alt=""> | bilimanga | 哔哩漫画 | 哔哩漫画（bilimanga.net）收录日本、韩国、港台、欧美与大陆漫画，涵盖奇幻冒险、校园恋爱及悬疑惊悚等题材。 |
| <img src="dongmanmanhua/icon.png" width="24" alt=""> | dongmanmanhua | 咚漫 | 咚漫的简体中文连载漫画，按星期安排更新。本源阅读范围限原站公开章节。 |
| <img src="dm5/icon.png" width="24" alt=""> | dm5 | 动漫屋 | 动漫屋（DM5）的原创漫画与日本漫画，涵盖热血、冒险、奇幻及恋爱等题材。付费章节依原站权限开放。 |
| <img src="acgn/icon.png" width="24" alt=""> | acgn | 動漫戲說 | 动漫戏说收录连载漫画、单行本与画集，题材包含冒险、科幻、恋爱及推理。 |
| <img src="dumanwu/icon.png" width="24" alt=""> | dumanwu | 读漫屋 | 读漫屋收录都市、玄幻、冒险、恋爱及古风等题材漫画，书库包含连载与完结作品。 |
| <img src="guazimanhua/icon.png" width="24" alt=""> | guazimanhua | 瓜子漫画 | 提供国漫连载，设有玄幻、都市、恋爱和古风等分类。 |
| <img src="happymh/icon.png" width="24" alt=""> | happymh | 嗨皮漫画 | 当前订阅标为暂不可用 |
| <img src="kanman/icon.png" width="24" alt=""> | kanman | 看漫画 | 看漫画收录热血、冒险、玄幻、恋爱及古风等题材的连载作品。可读免费章节，付费锁定章节保留原站标记。 |
| <img src="copymanga/icon.png" width="24" alt=""> | copymanga | 拷贝漫画 | 拷贝漫画的繁体中文漫画书库，保留各作品原站分组的分话目录，可切换简体显示书目文字。 |
| <img src="kuaikan/icon.png" width="24" alt=""> | kuaikan | 快看漫画 | 快看的国漫、韩漫与日漫，涵盖恋爱、古风、奇幻、悬疑及热血等题材。正文限免费章节，付费与会员内容请在原站使用。 |
| <img src="sixmh/icon.png" width="24" alt=""> | sixmh | 六漫画 | 六漫画的中文连载漫画，包含《全职法师》等作品，按分话目录收录。 |
| <img src="manben/icon.png" width="24" alt=""> | manben | 漫本 | 漫本收录港台、日韩、大陆及欧美漫画，包含搞笑、奇幻、热血、科幻与恋爱等题材，并区分少年、少女及青年向作品。 |
| <img src="mh160/icon.png" width="24" alt=""> | mh160 | 漫画160 | 漫画160的国漫与日漫连载，包含《斗破苍穹》《海贼王》等作品。 |
| <img src="mh1234/icon.png" width="24" alt=""> | mh1234 | 漫画1234 | 漫画1234收录国漫、日漫、韩漫、欧美及同人漫画，包含热血冒险、恋爱日常与四格等作品。 |
| <img src="manhuagui/icon.png" width="24" alt=""> | manhuagui | 漫画柜 | 收录国产、日韩及欧美漫画的中文漫画站。本源使用普通公开目录，不包含隐藏目录。 |
| <img src="manhuaren/icon.png" width="24" alt=""> | manhuaren | 漫画人 | 漫画人的漫画连载与单行本。部分章节需付费，部分作品受原站访问限制。 |
| <img src="manhuashe/icon.png" width="24" alt=""> | manhuashe | 漫画社 | 漫画社收录热血、玄幻、都市与冒险等题材漫画，兼有连载及完结作品。 |
| <img src="manhuawu/icon.png" width="24" alt=""> | manhuawu | 漫画屋 | 漫画屋收录日本、港台、韩国及欧美漫画，包含连载与完结作品。 |
| <img src="mangaxiaosi-zh/icon.png" width="24" alt=""> | mangaxiaosi-zh | 漫小肆 | 漫小肆的成人韩漫与都市漫画，按作品分话连载，并按题材、地区及进度分类。 |
| <img src="miaoqu/icon.png" width="24" alt=""> | miaoqu | 喵趣漫画 | 与六漫画共享目录 |
| <img src="nnhanman-zh/icon.png" width="24" alt=""> | nnhanman-zh | 鸟鸟韩漫 | 鸟鸟韩漫的中文成人韩漫，按分话连载收录，设有原站排行榜。 |
| <img src="rumanhua/icon.png" width="24" alt=""> | rumanhua | 如漫画 | 如漫画收录都市、玄幻、冒险、恋爱、穿越与古风等题材，兼有连载及完结漫画。 |
| <img src="cartoon18-zh/icon.png" width="24" alt=""> | cartoon18-zh | 色漫网 | 成人漫画站Cartoon18（色漫网）。可选择简体或繁体网站界面，漫画保留作品原语言。 |
| <img src="tencentcomics/icon.png" width="24" alt=""> | tencentcomics | 腾讯动漫 | 腾讯动漫的在线漫画，包含国漫连载。本源仅提供原站明确标为免费的章节。 |
| <img src="woaimanhua/icon.png" width="24" alt=""> | woaimanhua | 我爱漫画 | 我爱漫画收录国漫、日漫、韩漫及欧美漫画，包含恋爱、校园、古风、奇幻等题材。付费章节保留锁定状态。 |
| <img src="comicabc/icon.png" width="24" alt=""> | comicabc | 无限动漫 | 無限動漫（8comic）的连载漫画栏目。本源只收录漫画，动画内容不在范围内。 |
| <img src="manhuadui/icon.png" width="24" alt=""> | manhuadui | 优酷漫画 | 优酷漫画的中文连载漫画，保留同一作品的不同版本。本源提供原站公开免费章节。 |
| <img src="zaimanhua/icon.png" width="24" alt=""> | zaimanhua | 再漫画 | 再漫画收录日韩、港台、大陆及欧美漫画，涵盖冒险、恋爱与科幻等题材。部分章节受原站账号或等级限制。 |
| <img src="comicfury-zh/icon.png" width="24" alt=""> | comicfury-zh | Comic Fury | 由创作者自行发布网络漫画的平台。本源选择中文作品，并可选择显示作者随页附言。 |
| <img src="dbmultiverse-zh/icon.png" width="24" alt=""> | dbmultiverse-zh | DB Multiverse | 以《龙珠Z》为基础的网络漫画，本源连接官网中文入口；部分章节保留外文对白。 |
| <img src="globalcomix-zh-hans/icon.ico" width="24" alt=""> | globalcomix-zh-hans | GlobalComix | GlobalComix 汇集出版社与独立创作者的数字漫画，此入口选取中文内容。正文限原站开放的免费页面。 |
| <img src="goda/icon.png" width="24" alt=""> | goda | GoDa漫画 | G站漫画的中文连载作品，涵盖玄幻、言情、都市等站内分类。 |
| <img src="komiic/icon.png" width="24" alt=""> | komiic | Komiic | 中文漫画站，提供分话、分卷目录及读者、AI 推荐榜。图片访问有站点额度限制，可在源设置中登录账号。 |
| <img src="webtoons_zh_hant/icon.png" width="24" alt=""> | webtoons_zh_hant | LINE WEBTOON（繁体中文） | LINE WEBTOON 的繁体中文漫画，包含 Originals 连载与 CANVAS 创作者作品，阅读范围以此语言入口公开的章节为准。 |
| <img src="mangapluscreators-en/icon.png" width="24" alt=""> | mangapluscreators-en | MANGA Plus Creators | 集英社官方英文创作者目录 |
| <img src="mangaball-zh/icon.png" width="24" alt=""> | mangaball-zh | MangaBall | MangaBall 的中文章节书库，同一作品可能有不同翻译组发布的章节。收录范围以章节语言为准，书名不一定是中文。 |
| <img src="mangabz/icon.png" width="24" alt=""> | mangabz | MangaBz | Mangabz 的漫画书库涵盖热血、校园、冒险、恋爱及科幻，兼有分话与卷本；书目文字可切换简繁显示。 |
| <img src="mangadex/icon.png" width="24" alt=""> | mangadex | MangaDex | 收录多语言版本的漫画平台。本源可选择章节语言，默认英语；外站阅读章节不在范围内。 |
| <img src="mangadex-zh-hant/icon.png" width="24" alt=""> | mangadex-zh-hant | MangaDex（繁体中文） | MangaDex站内标记为繁体中文的漫画章节版本。只收录站内托管章节，不包含外站阅读链接。 |
| <img src="mangadex-zh-hans/icon.png" width="24" alt=""> | mangadex-zh-hans | MangaDex（简体中文） | MangaDex站内标记为简体中文的漫画章节版本。只收录站内托管章节，不包含外站阅读链接。 |
| <img src="mycomic/icon.png" width="24" alt=""> | mycomic | MYCOMIC | MYCOMIC 收录日漫、韩漫、国漫与欧美漫画的中文版本，兼有分话、卷本与番外；书目界面可选简体或繁体中文。 |
| <img src="namicomi-zh-hant/icon.png" width="24" alt=""> | namicomi-zh-hant | NamiComi（繁体中文） | NamiComi 是漫画创作者发表作品的平台，此入口收录繁体中文章节。正文限匿名开放内容，显示锁定章节不代表已取得付费权限。 |
| <img src="namicomi-zh-hans/icon.png" width="24" alt=""> | namicomi-zh-hans | NamiComi（简体中文） | NamiComi 是漫画创作者发表作品的平台，此入口收录简体中文章节。正文限匿名开放内容，显示锁定章节不代表已取得付费权限。 |
| <img src="tapastic/icon.png" width="24" alt=""> | tapastic | Tapas | Tapas 的英文漫画连载，包含平台与创作者社区作品。此入口不含小说，付费章节与排期限制依原站状态。 |
| <img src="utifa/icon.png" width="24" alt=""> | utifa | Utifa | Utifa 的中文漫画书库，包含《龙珠完全版》《魔导少年》等卷本作品；此入口不含同站小说与影音内容。 |
| <img src="webtoons/icon.png" width="24" alt=""> | webtoons | WEBTOON（英语） | 英文 WEBTOON 与 CANVAS 浏览、搜索、阅读 |
| <img src="xcomic-zh-hant/icon.png" width="24" alt=""> | xcomic-zh-hant | XCOMIC（繁体中文） | 漫画与译本平台XCOMIC。本源收录公开的繁体中文章节，保留同作品的不同发布版本。 |
| <img src="xcomic-zh/icon.png" width="24" alt=""> | xcomic-zh | XCOMIC（中文） | 漫画与译本平台XCOMIC。本源收录公开的简体中文章节，保留同作品的不同发布版本。 |
| <img src="zerobyw/icon.png" width="24" alt=""> | zerobyw | zero搬运网 | Zero搬运网的漫画资源，包含中文翻译与机翻版本；部分章节需登录或VIP权限。 |

## 成人内容源

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="everiaclub/icon.webp" width="24" alt=""> | everiaclub | Everia.club | 日本写真杂志、韩国和泰国写真、华人写真和角色扮演，支持整册多页合并。 |
| <img src="misskon/icon.png" width="24" alt=""> | misskon | MissKon | 亚洲写真图集，提供浏览量榜单、分类与标签，合并原站公开相册子页。 |
| <img src="foamgirl/icon.png" width="24" alt=""> | foamgirl | FoamGirl | 亚洲写真与角色扮演图集，支持官网分类、标签和搜索，按整册合并公开相册子页。 |
| <img src="meitulu/icon.png" width="24" alt=""> | meitulu | 美图录 | 真人写真，标记 NSFW；按模特、机构、标签归档，完整合并套图分页。 |
| <img src="junmeitu/icon.png" width="24" alt=""> | junmeitu | 俊美图 | NSFW 真人写真，按模特、机构和主题归档；同套图全部分页合为一章。 |
| <img src="jjcos/icon.png" width="24" alt=""> | jjcos | JJCOS | 角色扮演图集与日韩写真，按分类和标签浏览公开相册。 |
| <img src="fourkhd/icon.png" width="24" alt=""> | fourkhd | 4KHD | 韩国杂志与摄影机构写真、华人写真和角色扮演，读取原站相册大图。 |
| <img src="idolgravureprincessdate/icon.ico" width="24" alt=""> | idolgravureprincessdate | Idol.gravureprincess.date | 日本偶像和声优的旧刊写真档案，可按团体及杂志标签查找。 |
| <img src="3hentai-zh/icon.png" width="24" alt=""> | 3hentai-zh | 3Hentai | 3Hentai 的中文漫画图集，标示作者、社团、角色与题材标签，每册图集可连续阅读。 |
| <img src="jiulingmanhua/icon.png" width="24" alt=""> | jiulingmanhua | 90漫画网 | 90漫画网收录日本、韩国、国漫、港台及欧美漫画，题材包含恋爱、校园、冒险与科幻，兼有连载及完结作品。 |
| <img src="yiqiqimanhua/icon.png" width="24" alt=""> | yiqiqimanhua | 177漫画 | 177漫画收录中文与日文成人漫画、全彩 CG 图集，包含纯图无字画集；每篇图集整册阅读。 |
| <img src="bakamh/icon.png" width="24" alt=""> | bakamh | 巴卡漫画 | 需 Koma 1.6.1；已通过237阅读、跨章及整章下载验收 |
| <img src="picacomic/icon.png" width="24" alt=""> | picacomic | 哔咔漫画 | 哔咔漫画的分集漫画书库，以站内分类、题材标签及人气榜整理作品。浏览与阅读均需登录 Picacomic 账号。 |
| <img src="budingmanhua/icon.png" width="24" alt=""> | budingmanhua | 布丁漫画 | 布丁漫画收录国漫、日漫与韩漫，题材包含恋爱、校园、玄幻、热血与日常生活。 |
| <img src="jisumanhua/icon.png" width="24" alt=""> | jisumanhua | 极速漫画 | 极速漫画的原创与日本漫画，包含热血冒险、奇幻、恋爱及校园等题材；原站锁定或下架章节依其状态保留。 |
| <img src="jinmantiantang/icon.png" width="24" alt=""> | jinmantiantang | 禁漫天堂 | 禁漫天堂（JM）的漫画与分集图集，按站内分类及标签整理。此入口提供匿名公开内容，账号收藏与签到请在原站使用。 |
| <img src="longjm/icon.png" width="24" alt=""> | longjm | 龙禁漫 | 中文成人连载漫画，设有新书、最近更新、热搜和周、月排行榜。 |
| <img src="dogemanga/icon.png" width="24" alt=""> | dogemanga | 漫画狗 | 漫画狗收录分话连载与单行本，同一作品可有多个版本；分话与卷本各自保留原站目录。 |
| <img src="manhuamanga/icon.png" width="24" alt=""> | manhuamanga | 漫画manga | 漫画manga（mh03.com）的中文漫画书库，收录《一人之下》等分话连载，并按题材整理连载及完结作品。 |
| <img src="manwamanhua/icon.png" width="24" alt=""> | manwamanhua | 漫蛙漫画 | 漫蛙收录韩漫、日漫、国漫与台漫，设有一般向、BL、GL 及 TL 等作品分类。 |
| <img src="ikanmh/icon.png" width="24" alt=""> | ikanmh | 漫小肆韩漫 | 漫小肆韩漫的漫画书库，地区分类包含韩国、日本与台湾，作品依题材及连载进度整理。 |
| <img src="miwumh/icon.png" width="24" alt=""> | miwumh | 迷雾漫画 | 收录中文翻译的韩漫，设有 BL、GL、全年龄及英文栏目。登录后可查看连载和完结作品。 |
| <img src="mikagogo/icon.png" width="24" alt=""> | mikagogo | 米卡插画 | 米卡插画收录插画、画师图集、画册、壁纸与 COSPLAY 相册。此入口阅读公开图集，会员或积分下载的高清文件由原站提供。 |
| <img src="relamanhua/icon.png" width="24" alt=""> | relamanhua | 热辣漫画 | 热辣漫画收录恋爱、冒险、奇幻、校园等题材。普通浏览为免费作品，搜索亦可能列出付费作品，其锁定预览不等于完整正文。 |
| <img src="roumanwu/icon.png" width="24" alt=""> | roumanwu | 肉漫屋 | 肉漫屋收录韩国漫画，包含剧情、现代奇幻等分类，兼有连载与完结作品。 |
| <img src="hentaiclub/icon.png" width="24" alt=""> | hentaiclub | 绅士会所 | 绅士俱乐部的漫画图集，按题材标签整理，并分为 R-15 与 R-18 分类；每部图集整册阅读。 |
| <img src="wnacg/icon.png" width="24" alt=""> | wnacg | 紳士漫畫 | WNACG 收录同人志、单行本、CG 与写真／Cosplay 图集，包含中文、日文及英文分类。部分内容需在原站登录。 |
| <img src="xipimanhua/icon.png" width="24" alt=""> | xipimanhua | 嬉皮漫画 | 嬉皮漫画的韩漫、国漫与日漫书库，涵盖穿越、玄幻、复仇、冒险与武侠等题材。 |
| <img src="xsnvshen/icon.png" width="24" alt=""> | xsnvshen | 秀色女神 | 秀色女神的模特写真相册，可按模特、服饰、风格、地区与拍摄机构寻找图集。 |
| <img src="asmhentai-zh/icon.png" width="24" alt=""> | asmhentai-zh | AsmHentai | 成人漫画与同人志图集站。本源按站内中文标记筛选作品，可按标签查找。 |
| <img src="buondua/icon.png" width="24" alt=""> | buondua | Buon Dua | 公开相册，含成人内容 |
| <img src="cosplaytele/icon.png" width="24" alt=""> | cosplaytele | CosplayTele | 公开相册，含成人内容 |
| <img src="hcomic-zh/icon.png" width="24" alt=""> | hcomic-zh | H-Comic | 中文成人漫画图集，包含全彩作品；可按标签挑选，或浏览随机目录。 |
| <img src="hanman18/icon.png" width="24" alt=""> | hanman18 | HANMAN18 | 成人漫画站HANMAN18，收录分话连载的作品，也有真人漫画。 |
| <img src="hentaifox-zh/icon.png" width="24" alt=""> | hentaifox-zh | HentaiFox | 中文成人漫画与同人志。榜单和随机结果可含其他语言，收藏需原站登录。 |
| <img src="hentaihand-zh/icon.png" width="24" alt=""> | hentaihand-zh | HentaiHand | 按单册图集收录的中文成人漫画。可按标签筛选作品，区分热门与最近上传。 |
| <img src="kiutaku/icon.png" width="24" alt=""> | kiutaku | Kiutaku | Kiutaku 的多语言图集，包含成人内容；每册按原站页次编排，标签与相关图集可协助寻找相近作品。 |
| <img src="nhentaito-zh/icon.png" width="24" alt=""> | nhentaito-zh | NHentai.to | NHentai.to 的中文漫画图集，作品标示作者与题材标签，每册图集作为一部完整作品阅读。 |
| <img src="nhentaixxx-zh/icon.png" width="24" alt=""> | nhentaixxx-zh | NHentai.xxx | NHentai.xxx 的中文漫画图集，作品标示作者与题材标签，每册图集作为一部完整作品阅读。 |
| <img src="noyacg/icon.webp" width="24" alt=""> | noyacg | NoyAcg | NoyAcg 是漫画与同人志社区，书目分全年龄、成人及综合范围。受保护内容需要在原站登录，是否可读依网站与账号状态而定。 |
| <img src="simplyhentai-zh/icon.png" width="24" alt=""> | simplyhentai-zh | Simply Hentai | 以单册图集收录的成人漫画站。本源选择中文作品，搜索可排除指定标签。 |
| <img src="tibiucomics/icon.png" width="24" alt=""> | tibiucomics | TIBIU漫画 | TIBIU 的 BL 向漫画书库，收录连载及完结作品，阅读范围限原站公开章节。 |
| <img src="xiutaku/icon.png" width="24" alt=""> | xiutaku | Xiutaku | Xiutaku 的多语言图集，包含成人内容；各册保留题材标签、发布日期与原站分页编排。 |


## 作者专栏 / 独立站点

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="weicomic-ronshaonien/icon.png" width="24" alt=""> | weicomic-ronshaonien | 創漫繁中・隆少年 | ULTIMATE 原创繁中漫画 |
| <img src="fjumonkey-zh-hant/icon.jpg" width="24" alt=""> | fjumonkey-zh-hant | 輔大猴・四格漫畫 | 作者部落格四格，依原栏目分页 |
| <img src="namepara-zh-hant/icon.png" width="24" alt=""> | namepara-zh-hant | 菇菇官方四格漫畫 | namepara 官方繁中四格 |
| <img src="scitechvista-zh-hant/icon.jpg" width="24" alt=""> | scitechvista-zh-hant | 科技大觀園・科普漫畫大賽 | 科普漫画大赛作品 |
| <img src="oldmasterq-zh-hant/icon.png" width="24" alt=""> | oldmasterq-zh-hant | 老夫子繁中・授權關聯站 | 独立运营的繁中条漫 |
| <img src="people2-marked-zh-hant/icon.jpg" width="24" alt=""> | people2-marked-zh-hant | 人2 漫畫標記圖文 | 仅收录作者明确标记为漫画的图文 |
| <img src="hko-weather-family-zh-hant/icon.png" width="24" alt=""> | hko-weather-family-zh-hant | 天氣家族漫畫廊・精選六期 | 港天文台《談天說地》，第77–82期 |
| <img src="immark-zh-hant/icon.webp" width="24" alt=""> | immark-zh-hant | 我是馬克・圖文並靠《今周刊》 | 作者部落格图文 |
| <img src="laya-zh-hant/icon.jpg" width="24" alt=""> | laya-zh-hant | 醫院也瘋狂 | 雷亞醫師與兩元老師的精選藝廊 |
| <img src="mixflavor-life-zh-hant/icon.jpg" width="24" alt=""> | mixflavor-life-zh-hant | 綜合口味・生活小漫畫 | 依原分类分页，不收开箱/食文 |
| <img src="tipo-ipmini-zh-hant/icon.jpg" width="24" alt=""> | tipo-ipmini-zh-hant | IP手札mini! 官方直達專欄 | 仅收录可直达专栏的作品 |
| <img src="pixiv-zh/icon.png" width="24" alt=""> | pixiv-zh | pixiv | pixiv 创作者公开发表的全年龄漫画，包含独立作品与系列。此入口不收录成人、私人或仅限登录可见的作品，正文语言不限中文。 |
| <img src="xkcd-zh/icon.webp" width="24" alt=""> | xkcd-zh | xkcd | 围绕数学、语言和讽刺幽默的xkcd中文译作。本源不收录互动及动画作品。 |

## API / 杂志 / 视频类

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="internetarchive/icon.png" width="24" alt=""> | internetarchive | Internet Archive | 互联网档案馆的公开扫描件，包括绘本、历史杂志、老漫画和艺术画册。 |
| <img src="iqiyi/icon.png" width="24" alt=""> | iqiyi | 爱奇艺叭嗒 | 爱奇艺叭嗒的漫画频道，包含恋爱、奇幻、悬疑与冒险等题材。付费章节仍需原站授权。 |
| <img src="tongli/icon.jpg" width="24" alt=""> | tongli | 東立 | 東立电子书的漫画书库，按卷册与连载话数收录；部分内容需付费或受地区限制。 |
| <img src="zazhimi/icon.png" width="24" alt=""> | zazhimi | 杂志迷 | 日本时尚杂志阅读来源，涵盖服饰、美妆、美发与居家生活等分类，按刊物期号收录。 |
| <img src="cmanhua/icon.png" width="24" alt=""> | cmanhua | CManhua | CManhua 的中文连载漫画书库，包含欧美漫画；长篇作品保留原站分段编排的目录。 |

## 韩文、日文及多语言原站

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="navercomic-ko/icon.png" width="24" alt=""> | navercomic-ko | Naver Webtoon | Naver 韩国官方条漫，涵盖按星期连载的正式作品与两级创作者投稿。 |
| <img src="peppercarrot/icon.png" width="24" alt=""> | peppercarrot | Pepper&Carrot | David Revoy 的多语言开放版权奇幻漫画，另有短篇和 11 个官方艺术档案。 |
| <img src="shonenjumpplus-ja/icon.png" width="24" alt=""> | shonenjumpplus-ja | 少年ジャンプ＋ | 集英社官方日文连载和短篇，正文限匿名公开话。 |
| <img src="tonarinoyoungjump-ja/icon.png" width="24" alt=""> | tonarinoyoungjump-ja | となりのヤングジャンプ | 集英社连载、短篇和客串刊载，支持公开话及 GigaViewer 去扰。 |
| <img src="comicdays-ja/icon.png" width="24" alt=""> | comicdays-ja | コミックDAYS | 讲谈社连载、排行、限免和杂志分话，支持公开话及 GigaViewer 去扰。 |
| <img src="sundaywebevery-ja/icon.png" width="24" alt=""> | sundaywebevery-ja | サンデーうぇぶり | 小学馆《名侦探柯南》等连载、短篇和夜 Sunday 公开话。 |
| <img src="ganganonline-ja/icon.png" width="24" alt=""> | ganganonline-ja | ガンガンONLINE | Square Enix 官方漫画杂志，含连载、完结、Gangan pixiv 和 GA，公开话可匿名阅读。 |
| <img src="kadocomi-ja/icon.png" width="24" alt=""> | kadocomi-ja | カドコミ | 角川多个漫画厂牌的连载与公开话，包内还原官网正文图。 |
| <img src="magazinepocket-ja/icon.png" width="24" alt=""> | magazinepocket-ja | マガポケ | 讲谈社官方连载及平台原创，阅读限官网公开话，包内还原像素顺序。 |
| <img src="twi4-ja/icon.png" width="24" alt=""> | twi4-ja | Twi4 | 星海社「最前線」的日文四格连载，收录《トモちゃんは女の子！》等作品。 |

## 英文原站

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="globalcomix-en/icon.ico" width="24" alt=""> | globalcomix-en | GlobalComix | 收录出版社与独立创作者的英文数字漫画，正文限原站公开的免费页。 |
| <img src="globalcomix-fr/icon.png" width="24" alt=""> | globalcomix-fr | GlobalComix | 法语独立创作漫画，仅读匿名免费内容；NSFW。 |
| <img src="namicomi-en/icon.png" width="24" alt=""> | namicomi-en | NamiComi | 原创漫画平台的英文目录，正文限匿名可读章节。 |
| <img src="namicomi-es/icon.png" width="24" alt=""> | namicomi-es | NamiComi | 西语原创漫画章节，独立语言身份，匿名公开阅读。 |
| <img src="webtoons-id/icon.png" width="24" alt=""> | webtoons-id | WEBTOON（印尼语） | 印尼语 ORIGINALS 与 CANVAS，原站公开章节。 |
| <img src="webtoons-th/icon.png" width="24" alt=""> | webtoons-th | WEBTOON（泰语） | 泰语 ORIGINALS 与 CANVAS，原站公开章节。 |
| <img src="namicomi-fr/icon.png" width="24" alt=""> | namicomi-fr | NamiComi | 法语章节，独立语言身份，匿名公开阅读。 |
| <img src="namicomi-ja/icon.png" width="24" alt=""> | namicomi-ja | NamiComi | 日语章节，独立语言身份，匿名公开阅读。 |
| <img src="namicomi-de/icon.png" width="24" alt=""> | namicomi-de | NamiComi | 德语章节，独立语言身份，匿名公开阅读。 |
| <img src="namicomi-it/icon.png" width="24" alt=""> | namicomi-it | NamiComi | 意大利语章节，独立语言身份，匿名公开阅读。 |
| <img src="webtoons-fr/icon.png" width="24" alt=""> | webtoons-fr | WEBTOON（法语） | 法语 ORIGINALS 与 CANVAS，原站公开章节。 |
| <img src="webtoons-de/icon.png" width="24" alt=""> | webtoons-de | WEBTOON（德语） | 德语 ORIGINALS 与 CANVAS，原站公开章节。 |
| <img src="namicomi-pt-br/icon.png" width="24" alt=""> | namicomi-pt-br | NamiComi | 巴西葡萄牙语章节，独立语言身份，匿名公开阅读。 |
| <img src="webtoons-es/icon.png" width="24" alt=""> | webtoons-es | WEBTOON（西班牙语） | 西语 ORIGINALS 与 CANVAS，保留公开阅读和原站目录顺序。 |
| <img src="dynasty-en/icon.png" width="24" alt=""> | dynasty-en | Dynasty Scans | 英文系列、选集、刊物及同人志，支持作者和标签筛选，含成人内容。 |
| <img src="weebcentral-en/icon.png" width="24" alt=""> | weebcentral-en | Weeb Central | 汇集英文日漫、韩漫和华语漫画，包括《王者天下》等长篇连载。 |
| <img src="xkcd-en/icon.webp" width="24" alt=""> | xkcd-en | xkcd | 兰德尔·门罗的英文原作，可按单本、年份或年月浏览。 |
| <img src="comicfury-en/icon.png" width="24" alt=""> | comicfury-en | Comic Fury (English) | 创作者自行发布的英文网漫，部分作品有作者附言。 |
| <img src="smbc-en/icon.png" width="24" alt=""> | smbc-en | Saturday Morning Breakfast Comics | 扎克·韦纳史密斯的英文科普与生活短篇漫画，部分有红按钮彩蛋。 |
| <img src="questionablecontent-en/icon.png" width="24" alt=""> | questionablecontent-en | Questionable Content | Jeph Jacques 自 2003 年连载的英文网漫，收录官方漫画归档，可显示作者附注。 |
| <img src="commitstrip-en/icon.png" width="24" alt=""> | commitstrip-en | CommitStrip | 程序员日常英文短漫，支持官网英文搜索及年度归档。 |

## 法语及西班牙语原站

| 图标 | ID | 名称 | 说明 |
|------|----|------|------|
| <img src="aralosbd-fr/icon.png" width="24" alt=""> | aralosbd-fr | AralosBD | 法语原创与翻译漫画，按原站标签筛选，可阅读公开章节。 |
| <img src="leercapitulo-es/icon.png" width="24" alt=""> | leercapitulo-es | LeerCapitulo | 西班牙语漫画站，提供类型、题材、主题与连载状态筛选。 |

## 俄语原站

| 图标 | 目录 | 名称 | 备注 |
|---|---|---|---|
| <img src="acomics-ru/icon.png" width="24" alt=""> | acomics-ru | AComics | 俄语独立网漫平台，刊登原创连载和译作。 |

## 非源目录（不参与构建）

| 目录 | 说明 |
|---|---|
| example-demo | 教学演示源，用 JSONPlaceholder API，非真实漫画源 |
| gigaviewer.rs | GigaViewer GraphQL、产品目录和公开阅读协议共享模块 |
| gigaviewer_browse.rs | GigaViewer 连载分组、题材筛选和栏目分页共享模块 |
| wp_gallery.rs | WordPress 写真源共用的 REST 作品字段、翻页和图片提取 |
| photo_gallery.rs | 写真文章到 Koma 单册、章节和页表的共同映射 |
| taku_gallery.rs | 单文件参考实现，非标准源目录结构 |
| xcomic_java_regex.rs | 单文件参考实现，非标准源目录结构 |

## 需注意

- **繁中源**：目录名带 `-zh-hant` 后缀的是繁体中文源，`-zh-hans` 是简体，`-zh` 默认简中。
- **登录要求**：`picacomic`（账号登录）、`wnacg`（部分内容）、`tapastic`（源 web 会话）等需要凭据，其余多为匿名可读。
- **内容分级**：成人源已单独归类；标注"分级未确认/以实际内容为准"的源，单作品分级以站点实际内容为准，源级不做强保证。
- **版本**：各源在 `SOURCE_INFO`（或 `Cargo.toml`）中独立维护版本号，发布由 CI 统一打包为 `sources-<sha>` 标签，不要求跨源版本一致。本目录表不展示版本号，避免其随迭代快速过时。
