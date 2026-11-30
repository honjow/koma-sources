# Identity asset

固定来源：

https://raw.githubusercontent.com/keiyoushi/extensions-source/de743aed846da53e00c45ab26ee0e77f7bb4355b/src/zh/jinmantiantang/res/mipmap-xxxhdpi/ic_launcher.png

保留 192×192 固定上游原件中 x20..171、y20..171 的整幅原画。裁去外圈阴影及留白，只有旧圆角遮罩边缘的缺口用相邻原像素补齐。原 22,932 个完全不透明像素逐 RGB 保持，人物、衣饰和原图蓝底保留。输出为 152×152 不透明方形，显示圆角继续由 App 统一承担。原件和对照见 Koma 本地 `source-icon-audit/jm-outer-mask-only/receipt.json`。

当前图标 SHA-256：`228391f33c651159b9c5d125fe52912e9fc4e53f6a478817d8dffa670e0071b2`。

## Icon Clarity Remediation (2026-12-01)
- Before: `152x152`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 152x152 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
