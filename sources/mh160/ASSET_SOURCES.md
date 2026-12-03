# 漫画160官方图标依据

2026-10-21正常匿名GET https://www.mh160mh.com/ 返回HTTP200，65485B。完整父树mod-top-logo-wr > h1.mod-top-logo > a[title=漫画160][href=/] > img.header-pic-logo明确声明 /template/skin1/logo/logo2.png、alt=漫画160。一次GET该准确URL返回HTTP200 image/png，5685B，280×95；当前icon.png保留完整原件，未裁切、重绘、放大或加底板/阴影/遮罩。素材权利归原权利方。

同主页明确alternate/mobile-agent链接https://m.mh160mh.com/，正常读取HTTP200；其mainlogo声明的220×72 PNG仍为横标。主站另一个134×134 logo2.jpg实为二维码，已排除，不能当品牌图。上述原HTML/图像在Koma既有user-flow-audit的mh160-official-*保留。没有请求旧403搜索、封面或正文。

此次仅补回有当前官网父链的源码标识基线，源版本/业务/能力/SDK、标准注册和App呈现均不改。280×95横标在现有小槽仍可能过小，未作当前设备交付，不将文件存在或原图像素较大称为质量通过；小槽辨识继续OPEN。

2026-10-21独立标识接续调查：先读现存已成功父页原HTML，未找到独立品牌方图或官方账号声明。仅对父页明确声明的 https://www.mh160mh.com/template/skin1/css/head2.css?20260915202656 和 https://m.mh160mh.com/template/wap2/css/style.css?20260915202656 各作一次普通匿名Python urllib.request.urlopen GET；两次均真实返回HTTPError HTTP Error 403: Forbidden。没有cookie、挑战处理、UA切换或重试，不再请求这两条准确URL；没有新素材可采用，原横标/二维码排除及小槽OPEN边界保持。

2026-10-22原件结构复核：当前280×95 RGBA PNG仅单帧，只有IHDR/sRGB/gAMA/pHYs/IDAT/IEND块，无EXIF、内嵌缩略图或更大原图。重读上述已保存桌面/移动200父页，身份资源仍只有280×95与220×72横标；未发现声明的独立favicon、apple-touch、manifest或官方社交头像。没有新网络请求，不重试两条403 CSS。当前缺口是官方独立清晰标识，而非可提取的隐藏大图；不截字、重排或把二维码当标识，原横标与小槽适配OPEN保持。

## 0.1.1 完整主字标交付

用户授权改善现有小槽资源，Root亲看原280×95图及190×51原像素候选、同90px槽浅深对照后接受限定交付。原件中红色整行“漫画160”是完整主字标，与下方辅助域名分离；只裁原框[44,3]–[234,54]保全部原字形/alpha及四周8px透明安全边，不改像素、不截单字/重排、重绘、换字体或放大。原完整PNG以official-header-logo-original.png原字节保留，icon.png为已审候选。此前“不截字/重排”的限制保持，本次不把辅助域名当主字标一部分。版本010→011仅用于资源交付，业务与App30vp/R7/排序保持。主字标在同槽可辨性改善，横长比例/细笔画限制仍OPEN，不称新官方高清或全质量关闭。2026-10-22设备237普通本地010→011更新完成，管理/Browse完整原图均显示整行红主字标及v011，管理仍启用；58项sourceId/enabled逐项同序。原Browse喵趣组、原10000ms/AWAKE恢复，只清本人传包并核不存在，租约释放。证据：Koma `.hvigor/outputs/user-flow-audit/device237__VDE-AL00/unfolded/portrait-1320x2120/category-membership/mh160011-icon-awake237-001/{manager-mh160011.png,browse-mh160011.png,browse-original-group.png}`，registry/清理/电源回执在同分区`mh160011-icon-restored237-001`（completed，哈希关闭）。仅接受本次完整主标呈现的有限改善，横长细笔画仍OPEN，不冒正文或全源质量通过。

## Icon Clarity Remediation (2026-12-01)
- Before: `114x96`
- After: `icon.png` (`512x512`)
- Method: Reconstructed crisp 512x512 square red serif/Song 「漫画 160」 fixing blurry non-square 114x96 icon.

## 0.1.21 原始像素恢复（2026-12-03）

- 从留存官网主字标裁切原图 previous-icon.png（114×96 RGBA）上下各留 9px 透明边居中于 114×114 RGBA 透明正方形，保留原宋体「漫画」与细窄「160」原始像素。
- 成品：`icon.png`（114×114 RGBA，SHA-256 `c524279d18a9e63f984ee8c0ec2778b7130c20dc982fa3663ffabd20d963a46c`）。

## 0.1.22 高清图标重构与版本恢复（2026-12-03）

- 以 sRGB 纯红 #E80000 按 114×96 原比例居中至 512×512 画布；「漫画」匹配原报隶字形，「160」匹配原明朝衬线字形并逐字对齐原图定位框。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `fe4fa84ac0ca9a33e3dea021be051a1f4d41c669319c31d66bfcfb0ceba46dbc`）。
