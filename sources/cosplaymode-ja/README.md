# COSPLAY MODE イベントスナップ

コスプレ専門誌『COSPLAY MODE』のイベントスナップ。名古屋などの会場で撮影したポートレートを通して、メイクやウィッグ、衣装、自作小道具の細部まで見られます。 [原站资料](https://cosplaymode.net/category/snap/)

画像の区分は `suggestive`。

検索フィルター欄は空です。保存済みリクエストの年指定は引き続き処理します。

## サイトとホストの照合

Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` に登録を確認できず、対応する Mihon ID は設定しない。雑誌の公式 HTML を使う。WordPress 公開 REST は実測で 403 だった。

| Koma | 公式サイト |
| --- | --- |
| `get_manga_list` | `/category/snap/` と `page/{n}/` のカードと次ページリンク。表紙はカードの公式画像を直接使用。 |
| `search` | `?cat=8&s=…` をイベントスナップに絞った検索に使う。2022年、2023年に絞る場合は `year` を追加し、結果の日付も再確認。 |
| `get_manga` / `get_chapters` | `/snap/{id}/` の見出し・概要・表紙。記事写真を1冊のギャラリーとして読む。 |
| `get_pages` / `get_image_request` | 記事の `.post_content` 内の公式写真を掲載順に返す。関連記事カードの `c-postThumb__img` は除外し、lazyload と noscript の同一画像をまとめる。 |

実機では「にじさんじ」の検索、いにフェス名古屋の記事の先頭および最終画像、アーカイブの2ページ目を確認する。
