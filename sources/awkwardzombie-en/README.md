# Awkward Zombie

凯蒂·蒂德里奇创作的英语短篇网络漫画，以电子游戏的规则、人物和玩家行为为题材。 [作者官网](https://www.awkwardzombie.com/about)

## 移植前的源码对照

[Keiyoushi Hiveworks 固定版本](https://github.com/keiyoushi/extensions-source/blob/3d10cf18f29fa561364c51a82e153362402faee8/src/en/hiveworks/src/eu/kanade/tachiyomi/extension/en/hiveworks/Hiveworks.kt)从合作方目录发现作品，另为本作品处理作者站 `.archive-line`，并用 `#cc-comicbody img` 读取正文。Koma 独立源直接从作者站进入，参考 Strays 的归档与阅读分离结构。

| 宿主入口 | 原站与书源行为 |
| --- | --- |
| `get_listings`、`get_manga_list` | “全部短篇”直接展示独立作品，“按游戏浏览”直接展示作者站分组游戏。同一归档按 `args.page.cursor` 在本地切片。 |
| `search` | 在完整归档匹配篇名、游戏名，返回匹配的游戏分组和独立短篇，无结果时结束。 |
| `get_manga`、`get_chapters` | 独立篇对应一个章节，游戏作品按原站归档顺序从旧到新阅读。两个入口共用原站篇目标识。 |
| `get_pages`、`get_image_request` | 确认所选篇在公开归档，再从正文容器读取原图。封面使用 Hiveworks 正式系列卡图。 |

站方归档没有人气榜或服务端搜索。无账号、设置或筛选入口。 [原站归档](https://www.awkwardzombie.com/comic/archive/) [正式系列卡图](https://hiveworkscomics.com/frontboxes/hubbox_AWKWARD%20ZOMBIE.png)
