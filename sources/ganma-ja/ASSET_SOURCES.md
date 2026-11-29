# 官方素材与实图验收

官网原件：https://ganma.jp/web/favicon.ico（官网web页面link rel=icon实际引用）。独立直连HTTP200，ICO内含16/32/48/256帧，选原生256×256，不放大。原字节保留assets/icon-original.ico；SHA256 `83ecb4f1f86afba32353f4019dba598e925bed306faa11d6f3d26898d84d673e`。

已先打开官方256帧。处理仅移除原黄色G外沿凸包之外的白色背景，保留G符号内部白色和官方黄色本体，原像素无损转256×256 RGBA PNG。不新增App圆角、底板、阴影或图形，不把整片白色全局变透明。处理稿与包内实物会在浅/深底64/128实际复审。成品SHA256 `2d802355a1e1023d5b1963ba62d006d667954142dbfd0746aaafec722c2556db`。

证据见dist/wave-37/evidence/ganma-icon-native.png与wave37_pkg_icons_review.png。未操作设备，App源列表真机呈现待用户QA。图标及漫画版权属于GANMA!/各权利人，Apache许可证仅适配器代码。
