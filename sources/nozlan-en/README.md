# NoZLan

从荷兰与比利时的漫展现场，到以单个角色为主角的摄影专题，既能回看同好聚会，也能细看服装和道具。 [原站资料](https://www.nozlan.com/cosplay)

**v0.1.2 栏目与搜索。** 栏目直接进入原目录。相册类别和国家仅在关键词搜索中组合使用，沿用搜索的原有参数。

Cosplay photography from the Netherlands and Belgium, including event albums from Abunai! and Dutch Comic Con and themed shoots. This source covers the team's two public archives. It excludes member profiles and privately submitted albums. Some costume photography warrants a conservative `suggestive` rating.

## Upstream comparison

The pinned Keiyoushi tree `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` contains no matching extension or Mihon source ID. The reference is the first-party [conventions archive](https://www.nozlan.com/cosplay) and [themed gallery archive](https://www.nozlan.com/galleries).

| Koma operation | Provider behavior and implementation |
| --- | --- |
| `get_listings` / `get_manga_list` | One listing for each archive. Use the site's published card order and cover URLs, eight entries per Koma page. |
| `get_filters` / `search` | Filter the available archive cards by title, archive and the published country marker. The country constraint applies to conventions. The site's global search also includes member content and is outside this source's scope. |
| `get_manga` / `get_chapters` | Read the title, description and cover on the album's first page. A native album page forms one chapter. The archive pager publishes chapter bounds and keeps numbering stable. |
| `get_pages` / `get_image_request` | Fetch only the requested native album page. Use `[data-lightbox] a.tile[data-full]` and original order, without avatars, profile links or cover thumbnails in the reader. Image URLs stay on the publisher CDN. |
| Login and settings | Reading uses public HTML and images. Account linking, identification, editing and uploads are outside the source. |

Check Ibaricon 2026 across native pages, Winter DCC 2019 and the Saber gallery. A provider HTTP error remains a site error. The unnumbered Cosplay Gala 2016 URL returned HTTP 500 during probing while other albums and its numbered second page returned 200.
