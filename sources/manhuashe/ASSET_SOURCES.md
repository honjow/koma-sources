# 漫画社 asset provenance

## Current delivery

Version 0.1.5 uses the user-approved yellow 漫 / brown speech-bubble derivative in `icon.png`, with its editable geometry in `identity-reconstruction.svg`. The user approved all four presented icon candidates on 2026-10-22; the later Terra-only correction does not change this selection. The complete original horizontal JPEG is retained as `official-header-logo-original.jpg`. This is a reconstructed derivative, not a newly obtained official independent logo. Commit `3fda006` and the 0.1.5 section of `README.md` record delivery and the two accepted light-theme list consumers. The historical horizontal-logo readability hold below was superseded by that approved derivative; it is not a pending icon task. No App slot, corner radius, ordering or provider behaviour was changed.

## Historical original-logo investigation

Current proposed icon.jpg is the exact unprocessed image declared by https://www.311s.com/ header img src=/template/pc/zizhi001/img/logo.png (alt includes 漫画社). Final resource URL: https://www.311s.com/template/pc/zizhi001/img/logo.png . One ordinary anonymous GET per URL on 2026-10-18: homepage200, logo200; original Firefox121 UA/Referer https://www.311s.com/ and Origin https://www.311s.com, no cookie/redirect/retry. Homepage also declares /template/pc/zizhi001/img/favicon.ico; that single request404 is retained and not retried.

Original entity: SHA256 d423ac7c6f6fb4ffd939fe9e39ede3ef11f21211d4993cf46fce6eebc13246d5, 7432B, actual JPEG150×50RGB/no alpha, despite URL .png and response content-type image/png. Exact original bytes are retained under icon.jpg, no conversion/crop/resize/repaint/color change/backing/shadow/mask. Artwork rights remain with original owner; source Apache license is not an artwork ownership claim. Original white background remains; small-slot readability/visual suitability has not been accepted. Root permits only this isolated package candidate, not canonical or Native acceptance. App display rounded clipping remains independent and unchanged.

Raw status/headers/body/declaration line numbers: /private/tmp/koma-manhuashe012-icon-origin-20261018/{home.body,home.headers,declarations.json,logo.original,logo.headers,receipt.json,binding.json}. These are historical evidence paths, not extra source/package members; their URL provenance is given above and does not depend on temporary paths.

Historical144PNG bc96f8a58321e064aa71b7faa42a7348b5c4d7a7602653215d7ec392f984768d came from Keiyoushi extensions-source commit10f06eb833af5990bc5470c84c5e93edc159ad4e src/zh/manhuashe/res/mipmap-xxhdpi/ic_launcher.png; direct reference https://raw.githubusercontent.com/keiyoushi/extensions-source/10f06eb833af5990bc5470c84c5e93edc159ad4e/src/zh/manhuashe/res/mipmap-xxhdpi/ic_launcher.png . It has a white rounded board/external shadow and is not used here. Historical icon-package520937af/old Native WASM247d and old no-icon012 acceptance remain distinct; this proposal neither substitutes another source's artwork nor claims current website functionality from asset200.

2026-10-20 delivery follow-up: the current 197 list still shows the old rounded white-board/shadow icon at 0.1.2. Keep the already reviewed full official 150x50 JPEG unchanged and increment only source version to 0.1.3 so this actual resource successor can be delivered. No App slot/layout/cropping changes. Wordmark small-slot readability remains open; Native delivery is checked separately.

2026-10-21 standalone-identity follow-up: one ordinary anonymous Python urllib.request.urlopen GET of the exact public homepage https://www.311s.com/ returned HTTPError HTTP Error 403: Forbidden. No cookie, challenge handling, alternate user-agent or retry was used; this exact URL is not requested again. The search service could expose an older cached homepage, but that is not a current successful parent response or a new independent identity asset. No new artwork was adopted; the existing horizontal-logo small-slot issue remains open.

2026-10-22 retained-detail follow-up (historical investigation): the saved 0.1.4 work page `https://www.311s.com/comic_13871.html` declares `/template/pc/zizhi001/css/index.css`. The retained JSON receipt records GET, HTTP 200, 42561 bytes and the same final URL; the retained CSS contains no url(...) image references. These files remain in Koma `.hvigor/outputs/user-flow-audit/manhuashe014-declared-brand-style-once.{css,json}`. This investigation yielded no new identity artwork. Its then-open horizontal-logo quality issue was subsequently superseded by the approved 0.1.5 derivative described above; it must not reopen that completed delivery.

## Icon Clarity Remediation (2026-12-01)
- Before: `744x612`
- After: `icon.png` (`744x744`)
- Method: Normalized non-square 744x612 official icon onto centered 744x744 square canvas preserving exact original artwork.
