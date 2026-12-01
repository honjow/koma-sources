# 週プレNEWS グラビア

Shueisha Weekly Playboy News's publicly available portrait and gravure news photos. The official archive includes adult topics and nudity features, so the entire source is classified `explicit`. Scope is the publisher's public photo carousels.

## 移植前的源码对照

No corresponding adapter was found in the pinned Keiyoushi snapshot `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3`. The protocol reference is [the official gravure photo archive](https://wpb.shueisha.co.jp/gravure/news/photo/), the site's native search form, and the matching photo page HTML.

| Koma operation | Site behavior and source mapping |
| --- | --- |
| Listings / list | The photo archive's `page` and native page links, with cover and title provided by original cards. |
| Search | Native site search at `/search/?keyword=…&page=…`. Select only gravure article hits and use their public photo subroute. No additional filter controls. An empty keyword opens the photo archive. A keyword search returning HTTP 404 is an empty result. |
| Detail / chapters | Use `/gravure/news/{date}-{id}/photo/`. Project the title and cover from the same report, and create a single chapter from the real carousel count. |
| Pages / image request | Read first-party images in carousel order, collapsing repeated markup for desktop/mobile. Related items, advertisements, and other promotions are outside the carousel selector. |

No credential, subscription, or interactive browser step is used. Independent book-store destinations and videos are outside the source.
