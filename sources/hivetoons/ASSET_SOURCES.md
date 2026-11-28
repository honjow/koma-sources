# 官方素材与验收

原件：https://storage.hivetoon.com/public/upload/settings/logo-light/cm3pqmjkg00003n9whb0ycvqd/e9251b15-bc50-4388-abf6-e40f4cec5f8c.webp，官网header实际引用，直连200；原生512×527 WEBP，SHA256 `977c13055b4b180038ddd524fd8cfbb64264815b3596410632f9e8c370e49394`，逐字节保存assets/icon-original.webp。180px touch和512px PWA衍生图经实图发现模糊，未采用，证据保留在dist/wave-36/evidence。

成品387×387 RGBA PNG。仅对与外部边界连通的底色/黑影做flood-fill，完整红圈作为边界，保留红焰与内部黑底，裁去透明外沿并原像素居中。没有绘制新圆形或给App套圆角遮罩，没有放大/重描/换色，没有删除品牌内部黑色。原件与处理稿已实际打开，最终包内图复审见wave36_pkg_icons_review.png。

成品SHA256 `e46127090dd78e932768179f67e2461d8bd395f5ee630ec2d76896cd32c56c5d`。仅主机素材/包验证，未操作设备，App真实列表显示待QA；品牌版权不随代码Apache-2.0转让。
