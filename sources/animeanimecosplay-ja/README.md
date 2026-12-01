# アニメ！アニメ！ コスプレ

The cosplay editorial archive from Anime! Anime!, including Asian convention photographs and portrait features. Public photo galleries include revealing convention costumes, so the source is classified `suggestive`.

## 移植前的源码对照

No corresponding adapter was found in the pinned Keiyoushi snapshot `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`. The reference is the [official cosplay archive](https://animeanime.jp/category/news/cosplay/latest/), its article HTML, and the corresponding image-viewer pages. The archive and identifiers belong to Anime! Anime!.

| Koma operation | Site behavior and source mapping |
| --- | --- |
| Listings / list | Read the native chronological archive using its `page` and next link. Cards use the publisher's thumbnail. |
| Search / filters | The default empty search continues the archive. The keyword and “galleries with a photo count” filter use the first five pages of the cosplay archive, preserve category scope, and paginate the matching results. Missing and empty selection values both select all. |
| Detail / chapters | Read the scoped article. One story is one chapter, with a count based on actual gallery links. |
| Pages / image request | Deduplicate the quick thumbnail strip and the full gallery by same-article image ID, preserving original order. Resolve the publisher's viewer images through `/imgs/zoom/{id}.jpg`. For a story with only a lead image, use the publication's original editorial lead as a single page. |

No account, preferences, or separate app home sections are required. The source exposes only public photos already supplied by the publisher.
