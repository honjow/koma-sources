# ComoCosplay

コスプレイヤーこもが衣装・小道具の制作と撮影を記録する個人アーカイブ。こもの [公開プロフィール](https://comocosplay.themedia.jp/pages/4120333/page_201707071642) と [記事一覧](https://comocosplay.themedia.jp/pages/4121073/blog) に基づき、公開コスプレ写真のみを収録。外部プロフィールや動画は収録しない。分級は `safe`。サイト独自の年齢区分は公表されていない。

| 操作 | サイトと Koma の対応 |
| --- | --- |
| 記事一覧 | `/posts/page/{page}?type=grid` の公開 `__NEXT_DATA__` から投稿・件数・ページを読む。投稿本文の最初の公式 CDN 画像を直接サムネイルにする。 |
| 検索／カテゴリー | `/search/q/{query}/page/{page}` と `/posts/categories/{id}`。カテゴリーと語句を併用した場合は投稿のカテゴリー ID と照合。空ページで終了する。 |
| 詳細・章 | `/posts/{id}` の公開投稿を 1 つのギャラリーとして表示。記事本文の説明・タグ・作者を取得する。 |
| ページ／画像 | 本文の `type=image` ブロックだけを掲載順に読む。初期 HTML の空の `img` や他の投稿の画像は含めない。本文と表紙は同一サイトの管理対象 CDN に限定。 |

固定参照 Keiyoushi `8d597e1bdbb0d9d961d941128703eaeb4bc8d1e3` の候補一覧を確認済み。対応する Mihon ID と同サイト拡張は確認されなかった。Ameba Ownd 公開ページのデータ及び公式検索ルートに従い実装。Koma `get_manga_list` から `get_image_request` まで上記の契約で処理し、HTTP 応答ヘッダーを利用しない。

実機では「シノン」の検索（表紙が同じ題名の別投稿を混同しない）と SAO カテゴリー、投稿 40550727 の 5 枚を確認。
