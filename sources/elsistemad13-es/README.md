# El Sistema D13

[官方站点](https://www.elsistemad13.com/)

## 书源简介

西班牙漫画家 Joan Tretze 自 2009 年起创作的西班牙语短篇条漫《El Sistema D13》，围绕桌面角色扮演游戏、网络文化与日常生活幽默创作，并包含作者自画像与打破第四面墙题材。
- **zh-Hant**　Joan Tretze 自 2009 年起把自己也畫進這部西班牙語短篇連載。桌上角色扮演、網路生活和人情往來都能變成笑料，角色偶爾還會想起自己活在漫畫裡。
- **en**　Joan Tretze has drawn himself into this Spanish comic strip since 2009. Tabletop role-playing, life online and relationships fuel the jokes, and the characters sometimes realize they are in a comic.
- **ja**　ジョアン・トレッツェが2009年から自分自身も登場人物として描いてきたスペイン語の短編連載。TRPGやネット、人付き合いを笑いに変え、登場人物が自分たちは漫画の中にいると気づくことも。
- **ko**　조안 트레체가 2009년부터 자기 자신도 등장시켜 온 스페인어 연재만화다. 테이블 롤플레잉과 인터넷 생활, 인간관계에서 웃음을 끌어내며, 등장인물들이 자신이 만화 속에 있다는 사실을 깨닫기도 한다.

## 移植前的源码对照

参考上游为 2026-12-03 核对的作者 ComicPress 归档与单话页。仓库参照固定在 `f10ab96dce2d77ad2c2359536a62dc69f55e7a4e`，对照 `linuxhispano-tira-es`、`zerocalcare-it` 和 `author_comic_archive.rs` 的一部作品映射、保留连载身份及独立章 ID。D13 原站运行 WordPress 3.5.1，常见公开 REST 路径返回 404，查询参数式路径返回 HTML 首页。

| 原站行为 | Koma 调用与源内处理 |
| --- | --- |
| 官网有一部连载，档案按新到旧排列 | `get_manga_list`、`get_manga` 维持固定作品 ID。年份筛选显示该年档案最新一话作预览，作品仍打开同一个完整目录。 [作品介绍](https://www.elsistemad13.com/somos/) · [归档](https://www.elsistemad13.com/category/comic/) |
| WordPress 搜索混合漫画与作者博客 | `search` 搜索作品和作者名，章节关键词查询 `/?s=` 并从漫画命中取标题。当前页没有漫画命中时，也查本地档案的章节标题。 [搜索示例](https://www.elsistemad13.com/?s=dados) |
| 网站分页 195 页，含两条真实漫画的旧式例外链接 | `SourceChapterListResolver.ets` 会跟进全部章表游标，因此 `get_chapters` 用一次完整有序响应返回目录。包内保存 1,941 条原站 ID、标题、年份，实时读取档案头并按第一条重合永久链接接到历史部分。刷新最多探六页，找不到重合链接时返回目录错误，以便更新快照。 [档案首页](https://www.elsistemad13.com/category/comic/) · [第 195 页](https://www.elsistemad13.com/category/comic/page/195/) |
| 真实画页来自 `#comic img`，旧 HTML 仍给出本站 HTTP 图片地址 | `SourceChapterPageHydrator.ets` 读取对应章 ID，`get_pages` 按 DOM 顺序取画页。永久链接和同站图片统一到 `https://www.elsistemad13.com/`。 [首话](https://www.elsistemad13.com/comic/webcomic-01-manifiestate-2/) · [旧路径样本](https://www.elsistemad13.com/uncategorized/425-puntiaguda/) |

快照来自连续归档页的 `table.archive-table`，收集其中的永久链接、标题和年份，并按原始顺序去重校验。既有历史删除或补录需重新生成快照。断点合并与正文提取见 [runtime.rs](src/runtime.rs) 和 [provider.rs](src/provider.rs)。

站点请求显式传桌面 UA、Accept 及原站 Referer。零参 `source_info` 固定返回英文基准，包内展示数据保留五语。调用 `koma_source_info_localized` 可传语言参数。源使用匿名请求。
