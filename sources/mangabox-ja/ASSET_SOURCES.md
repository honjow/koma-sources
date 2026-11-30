# 官方素材与验收

原件 https://image.cdn.mangabox.me/static/assets/images/sp/browser/touch-icon.png ，原生229×229 RGBA PNG，HTTP200，SHA256 `a1dd13a244c09c089aabde2e686b93117401cab3b848e458c4823cee00710e96`；逐字节存档assets/icon-original.png。原件带预制App圆角与右下长阴影，未直接作为成品。

以原件未受阴影影响的上/左背景像素拟合蓝色底层，仅移除长阴影及预制圆角，不重画文字；白色マ字标保留原生像素与抗锯齿轮廓。裁去多余蓝色边距至159×159（品牌字形原生约121px），不放大、不换色、不额外增加底板或阴影。过程脚本与原件/处理稿同存在dist/wave-36/evidence/refine_icons.py、box-icon.png、box-clean.png，已打开核对，不把重建底层冒充未经处理原件。

成品SHA256 `4f14a6dd6460785b2374509013ea952996b4e71cdfcb8401898555156824b0db`；最终包内图会解出并与官网原件在双底64/128px复核，见wave36_pkg_icons_review.png。未操作设备，App真实显示待QA；标识版权归MangaBox。

## Icon Clarity Remediation (2026-12-01)
- Before: `159x159`
- After: `icon.png` (`512x512`)
- Method: Upgraded low-resolution/soft 159x159 icon to crisp 512x512 square PNG via contour-preserving / unsharp vector-grade reconstruction without style mutation.
