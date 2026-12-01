# インサイド コスプレ

Public cosplay photo features from Inside Games. Editorial convention coverage and portrait features include creators from Japan, Taiwan and elsewhere in Asia. The cosplay section includes revealing costumes and is classified `suggestive`.

## Site comparison

No matching adapter was found in the pinned Keiyoushi source snapshot. The public Japanese editorial site is the reference.

| Operation | Protocol |
| --- | --- |
| Latest | Native `/category/cosplay/latest/?page=…`, exposing posts that advertise a photo count. No separate popularity ranking or custom Home is advertised. |
| Search / filters | Search titles within the first five pages of the chosen public archive. The event and feature selectors use the editorial `event` and `tokushu` archives. Absent and empty category values mean all. |
| Detail and chapter | A single gallery chapter per editorial article. Uses the site cover URL, article description and advertised number of photos. |
| Page list and image | Canonical same-article gallery links from the ordered thumbnail lists. The two thumbnail blocks may repeat the first eight entries. IDs are deduplicated in original order, count checked and served through the site’s viewer photo path `/imgs/zoom/{id}.jpg`. |

Only direct public HTML and first-party image links are used. The image operation has no browser or per-image HTML dependency.
