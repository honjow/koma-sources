# Dragon Con Photos · Adventures in Atlanta

Atlanta’s local events publication follows Dragon Con with its camera, from the big downtown cosplay parade to the bustle of fans meeting inside the convention. [原站资料](https://adventuresinatlanta.com/dragon-con-2024-photo-gallery/) [游行专题](https://adventuresinatlanta.com/tag/dragon-con-parade/)

Photo coverage by Liz and John Attaway. Content rating: `safe`.

当前筛选面板为空。搜索仍接受旧请求传入的单项参数，以兼容既有预设。

## 移植前的源码对照

Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` has no matching extension. This port follows the public [Detours index](https://adventuresinatlanta.com/detours/) and WordPress gallery markup.

| Host operation | Upstream behavior and mapping |
| --- | --- |
| Browse, filter and search | Read cover, date and permalink from articles explicitly titled Dragon Con galleries. Display three per page, and search the title and date. The oldest-first choice reverses the site's descending order. |
| Details and chapters | A permalink slug identifies an article. Each article is one chapter with its actual reader image count. |
| Pages and image requests | Read the post body's `.wp-block-gallery` figures in DOM order. Prefer the original file link, then use the figure image when no original is linked. Scope downloads to the site's HTTPS uploads directory and deduplicate nested figures. |
| Login and settings | Public articles use ordinary HTTP GETs. No account, settings or emulated ranking. |

`runtime.rs` dispatches the host operations and localizes the listing and sorting labels. The 2025 and 2026 galleries cover both tall and landscape photographs.
