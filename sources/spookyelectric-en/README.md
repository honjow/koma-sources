# SpookyElectric

SpookyElectric's public cosplay photo archive includes convention sets, themed photo shoots and some mature costume styling. The Koma rating is suggestive. The source covers photo albums listed under the site's cosplay index. [Official archive](https://epii.info/anime/)

## 移植前的源码对照

The pinned Keiyoushi snapshot 8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3 has no adapter for this host among its 5,453 Kotlin and Gradle files. The public HTML archive and photo groups define the routes below.

| Behavior | Website and Koma |
| --- | --- |
| Discovery | get_listings exposes the official index. get_home returns unsupported because no separate manga homepage is published. |
| Browse | get_manga_list projects the archive's direct links, skips in-album fragment links, preserves site order and reads args.page.cursor in groups of 12. Index covers resolve on demand to the album's real first photo. |
| Search and filters | `search` matches album titles and still honors the optional year on existing requests. A missing year searches the full archive. |
| Detail and chapters | get_manga uses the header title and event date. get_chapters preserves the website's ordered photo groups and their anchor IDs. When an older album has multiple groups without anchors, the published group order supplies the ID. |
| Reading | get_pages extracts the full photo links of the selected group in DOM order. get_image_request resolves the index cover or accepts a same-host photo under the cosplay directory. |
| Login and settings | The linked images and galleries require no login or source setting. |

`get_filters` returns an empty schema. The archive keeps its regular listing, and `search` still handles titles and the legacy year argument.
