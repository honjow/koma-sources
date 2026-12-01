# マンガノ

Japanese creator-published comics. This adapter exposes only anonymous, fully viewable free episodes. Manga-no also carries works with violence or mature themes, so this source is classified `suggestive`.

## Upstream comparison

Reference [Keiyoushi MangaNo](https://github.com/keiyoushi/extensions-source/tree/8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3/src/ja/mangano). The upstream extension posts GraphQL with an authorization token. The same endpoint rejected a direct anonymous query. This adapter reads the normalized Apollo state published in the public website HTML and uses no token, credentials or account.

| Operation | Protocol |
| --- | --- |
| Popular / Latest | Homepage recommendations and rankings, or new episode works and new works, respectively. Each finite snapshot is deduplicated before slicing into pages of ten. |
| Search / filter | Title or author within the public homepage snapshot. `日常` and `ファンタジー` use public tag pages, including for empty-query requests. Search within a tag is limited to the works included in its HTML snapshot. |
| Detail | `/works/{id}`; title, description, author and available tags come from the site's work record. |
| Chapters | Public work episode edges, in source order. A chapter must be public, unsold and fully viewable without a fan or pay gate. |
| Page list and image | `/episodes/{id}`; complete ordered public page edges and the official CDN URL template. The reader checks the viewable and total page counts and uses each page's declared dimensions. |

Mihon imports map bare upstream work and episode IDs to `mangano:{id}` and `mangano-ep:{id}`. No custom Home is advertised. The host opens Popular first.
