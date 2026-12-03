# 图标素材

- [官方原件](https://photostakenbyjc.com/wp-content/uploads/2022/10/cropped-favicon.png)，保存在 assets/official.png。原始尺寸 512×512，SHA-256 ebcdc34d7619dd05c8b055769dec08e78574cd5e3ceef76d1334f96a8a160419。
- 成品为 512×512 PNG，SHA-256 64698434825ac9a6ddfe1c252a8245f55a6c01c6a4bae78c431b93b7930d4923。以展会页所链接的 JC 官网 512 px 青色识别符为依据，沿原笔画重描几何曲线，清除原栅格的阶梯边缘，再由 Edge 在透明 512 px 直角画布渲染。
- 依次查看原件、工作图及最终包内实物，在深浅底对照 128/64/32 px 呈现。App 书源列表纳入真机 QA。

## 0.1.5 原始像素恢复（2026-12-03）

- 直接逐字节恢复官网 512×512 原图 assets/official.png 为 icon.png，保留原细腻青色 α 字形，移除矢量重描加粗版本。
- 成品：`icon.png`（512×512 RGBA，SHA-256 `ebcdc34d7619dd05c8b055769dec08e78574cd5e3ceef76d1334f96a8a160419`）。
