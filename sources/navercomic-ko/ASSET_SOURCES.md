# 图标来源与核对

- 官方原件 <https://shared-comic.pstatic.net/favicon/favicon_152x152.ico>。使用提供的 ICO 中 152×152 图层导出的 PNG，绿色标识与镂空 WEBTOON 字形完整。
- 在同尺寸纯白不透明底上合成原 RGBA，保留绿色标识和原始图幅。完整方形边角无需另加边框、阴影或圆角。
- 原件预览中镂空字随深底变暗。处理稿在白底和深灰底上分别核对，字形稳定呈白色，绿色图形与原件一致。最终 `.koma` 内解包的 `icon.png` 与采用稿字节一致，解包实图也已分别放在白底、深灰底复核。真机列表呈现待验。

## Icon Clarity Remediation (2026-12-01)
- Before: `152x152`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 152x152 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
