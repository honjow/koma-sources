# BaoBua

Browse portraits of Vietnamese entertainers and cosplay by local creators on BaoBua, or switch things up with Xiuren shoots and other Asian photo sets. Includes adult content. An original post maps to one chapter.

## Upstream comparison

Reference [Keiyoushi BaoBua](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/all/baobua) and the current public site.

| Operation | Protocol |
| --- | --- |
| Popular | `/?page=1` and subsequent native Next links. Web page totals are not inferred from response headers. |
| Search and category | Native `/search?q=…&page=…` and `/category/{Asia,Cosplay}?page=…`. The upstream API has no category-and-keyword route. Combined search intersects titles in the first three pages of the selected category. Empty default and absent category both mean all. |
| Detail and chapter | Original `/spot/{token}.html`, with title, cover and tags from page metadata. No independent Latest ranking or Home is advertised by this adapter. |
| Page list and image | In-post picture selector and same-post gallery pages, preserving original order and ignoring video and related-post markup. The official HTML supplies the original CDN host inside its WordPress proxy URLs. The adapter uses proven origin paths and supports direct Blogger images. |

The source uses only public GET and HTML. Mihon imports map the upstream relative `/spot/{token}.html` to `bao:{token}` and `bao-gallery:{token}`.

## v0.1.2 website evidence and browsing

The [site index](https://baobua.net/) shows Vietnamese entertainers and Xiuren sets, and the [Cosplay archive](https://baobua.net/category/Cosplay) shows local shoots. The seven existing listings open directly. The archive has no native category-and-keyword search, so the source returns an empty filter schema.
