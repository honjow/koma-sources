# SILENT MANGA AUDITION

The public winning entries of the Japanese wordless manga competition. Each award entry is a standalone read. The source language is `all` because the comics are wordless. Scope is the editor-selected awards catalog, which includes international and Taiwan contests.

## 移植前的源码对照

No corresponding adapter was found in the pinned Keiyoushi snapshot `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`. The protocol reference is the [official awards rendering script](https://www.manga-audition.com/js/awards.js), its [public JSON](https://www.manga-audition.com/awards/awards.json), and the reader HTML linked in that JSON.

| Koma operation | Site behavior and source mapping |
| --- | --- |
| Listings / list | `protocol.rs` reads award rounds in the same descending year and round order as `awards.js`, then slices deduplicated works in pages of twenty using `args.page.cursor`. |
| Search / filters | Match titles or creator names against that same catalog. Select award tiers with the existing official award keys. Missing and empty filters mean all. The award and keyword conditions are intersected before pagination. |
| Detail / chapters | Use the selected catalog row, including author, award, country, and round. One entry becomes one chapter. |
| Pages / image request | Read the linked `/v/…/?reso=h` viewer. Keep the high-resolution artwork slides in their original sequence and skip the viewer's opening/blank/thanks navigation images. The standard AWS regional URL serves the same public bucket and object keys as the dashed S3 URL embedded in the viewer. Only the publisher bucket's thumbnail and high-resolution entry paths are accepted. |

No account, preferences, or separate app home sections are required. Illustrations and site branding remain copyrighted by their respective owners.
