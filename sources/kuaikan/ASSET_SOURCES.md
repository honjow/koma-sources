# Kuaikan original identity asset

`icon.png` is the unmodified128×128 PNG explicitly declared by the official
homepage `https://www.kuaikanmanhua.com/` as `og:image`:
`https://festatic.v3mh.com/static-resource/img/20210706/tiny/logo_128x128.png`.
SHA256: `b9638cbe97b4fadf4bd99a39ca3637bc828854c9482f4f99c63ec147daba7210`.

The previous32px favicon in804d7d5 had verified provenance but inadequate
resolution. The user's2026-10-18 feedback reopened icon clarity and expressly
prioritized original resources. This is the same yellow/black Kuaikan mark,
with the original pixels and corner treatment: no redraw, enlargement,
crop, new backing, shadow, mask or App presentation change.

Version0.1.4 enables ordinary indexed source update and icon cache renewal.
Only source/Cargo version metadata changes; parser, source capabilities,
stable identity, SDK and existing localized metadata are retained.

Original HTML, HTTP response, raw PNG, history/decision review and delivery
receipts: `/private/tmp/koma-icon-original-priority-20261018/REPORT.md`.
Device237 ordinary single-source indexed update is accepted for this icon:
installed0.1.3/index0.1.4 → update available1 → installed/index0.1.4.
Root reviewed both the index available row and the actual installed row.
All four installed entities match the standard package; other43 complete
source objects and their relative order are preserved. Kuaikan moves to the
tail through ordinary update. Three core data digests and the original index
preference digest are exact; owned index removal, original foreground/power
and both lease releases were verified. Receipt: `native-receipt.json` in the
same evidence directory. This finite icon route does not add content,
download or cold-start acceptance.

## Prior32px favicon decision

## 当前审查中的图标资源（2026-10-17）

- 官方素材URL：https://festatic.v3mh.com/static-resource/img/32x32/favicon.ico
- 页面声明/归属链：https://www.kuaikanmanhua.com/ 原HTML rel icon精确声明；旧声明HTTP回执 /private/tmp/koma-source-icon-next3-20261017/provenance/kuaikan-favicon-receipt.json；本轮按相同URL恢复同SHA原件，无跳转
- 实际原件：`/private/tmp/koma-source-icon-next3-20261017/kuaikan-favicon/asset.original`
- 实际打包资源SHA256：`e3e82548663df94c09b30c900e1ae0d76484dd354963564997dad6dba71e0919`
- 选择理由与边界：官网32ICO黑字黄标，比透明黄色大横标适合浅色卡；黄方标为官方身份画面，不另加板/阴影，仍待Native。
- 已审候选：`/private/tmp/koma-source-icon-next3-20261017/candidates/kuaikan/kuaikan-0.1.3-icon-r2.koma`。历史旧素材/包均保留，来源不以临时路径代替官方URL。
- 标准构建携带本资源与原metadata，但既有标准编译flags可改变WASM字节；不保证重编WASM与冻结包字节相同。旧WASM仅封包等价不构成完整可复现编译。

## Icon Clarity Remediation (2026-12-01)
- Before: `128x128`
- After: `icon.png` (`512x512`)
- Method: Replaced 128x128 icon with official 512x512 apple-touch-icon.png.
- Official High-Res Reference: `https://www.kuaikanmanhua.com/apple-touch-icon.png` archived in `assets/official-apple-touch-512.png`
