# Dragon Con Photos · Adventures in Atlanta

Independent coverage of Dragon Con in Atlanta by Liz and John Attaway. This source reads the convention photo galleries included in the site's public Detours index, with a `safe` rating for that collection.

## 移植前的源码对照

Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` has no matching extension. This port follows the public [Detours index](https://adventuresinatlanta.com/detours/) and WordPress gallery markup.

| Host operation | Upstream behavior and mapping |
| --- | --- |
| Browse, filter and search | Read cover, date and permalink from articles explicitly titled Dragon Con galleries. Display three per page, and search the title and date. The oldest-first choice reverses the site's descending order. |
| Details and chapters | A permalink slug identifies an article. Each article is one chapter with its actual reader image count. |
| Pages and image requests | Read the post body's `.wp-block-gallery` figures in DOM order. Prefer the original file link, then use the figure image when no original is linked. Scope downloads to the site's HTTPS uploads directory and deduplicate nested figures. |
| Login and settings | Public articles use ordinary HTTP GETs. No account, settings or emulated ranking. |

`runtime.rs` dispatches the host operations and localizes the listing and sorting labels. The 2025 and 2026 galleries cover both tall and landscape photographs.
