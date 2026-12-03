# H-Comic 中文元数据源

## 书源简介

中文全彩成人漫画与 CG 画集图库，多数条目以单册独立图集形式刊载并按热门标签检索。

## 2026-10-22 分发资产恢复

在 0.1.1，`icon.png` 从保留的完整官方 800×600 首页 logo `hcomic-official-original.png` 恢复未修改原件。这为远程安装/更新恢复必需的包资产；不声称新的官方高分辨率资源、已解决图标质量或新的提供方/内容验收。先前白字标/小鲨鱼的可见性限制保持 OPEN。无图像处理、源身份、请求、章节或 App 呈现变化。上面先前的仅业务/缺失文件说明描述更早的恢复检查点；原源文档和通知保留。

## 0.1.2 用户批准的图标派生

用户在 2026-10-22 从 source-icons-four-proposals.png 明确批准了这个资源处理。使用保留官方 800×600 透明 logo 的完整鲨鱼，移除英文字标；批准的 437×437 RGBA 候选字节不变。完整原 logo 保留为 official-header-logo-original.png。这个显式选择取代更早的待决鲨鱼提取决定。不添加额外背景底板、阴影或外部遮罩。App 30vp/R7 和源顺序保持不变。只把源资源交付版本对齐到 0.1.2；提供方请求、身份、章节/页、本地化元数据和其他业务行为不变。离线/锁定单源构建和实际 WASM info 0.1.2 通过；60439B 标准包恰好是 manifest.json/source.wasm/icon.png，完整注册评级/minAppVersion/本地化元数据和批准的候选字节。图标校验和 diff 检查无哈希通过；dist/index 不变。Root 完成普通 237 选择器首次安装并审查完整浅色主题管理/Browse 图像：批准的身份完整清晰。证据：Koma `.hvigor/outputs/user-flow-audit/device237__VDE-AL00/unfolded/portrait-1320x2120/category-membership/three-icons-package237-001/{manager-hcomic012,browse-hcomic012}.png`。这只验收这两个浅色主题图标消费者；不确立深色主题渲染或源内容。最终 registry 读回：59→60 项，只有 H-Comic 新增；原相对顺序和所有无关项保持不变。Manhuashe/MH160 变化限于其预期包引用和版本。原系统主题/Browse 组和 10000ms/AWAKE/window208 恢复，只移除三个上传安装器文件并核不存在，租约释放。回执：`three-icons-final-restored237-001` 和 `three-icons-package237-001/browse-original-restored.png`。

## 0.1.3 搜索和浏览筛选

参考的随机排序和热门标签选择应用到搜索和浏览请求。既有无筛选最新/搜索 URL 和游标保持不变；筛选游标包含其选择状态。当前站点可能对翻译标签名返回 null，此时保留其原名。对带 `full color` 的 `love` 的真实保存响应（包括随机端点）用生产 WASM 和原 C++ 宿主回放；这不确立设备验收。

## 0.1.4 独立随机目录候选

固定参考的热门是每次重新请求 `/random/__data.json` 的随机目录，故在宿主支援 `source_listing_filter_scope_v1` 时增加独立「隨機」并禁用该栏筛选；旧宿主保留原有单一最新栏目。已有最新和筛选、作品身份及图标保持。两次真实公开随机原体本地 WASM 重放可续页，旧最新输出与正式包同原体一致；未做真机验收或发布。

## 当前栏目与搜索筛选

当前栏目关闭筛选。宿主有关键词时通过 `search` 的 `args.filters` 传入排序和标签，`listing` 将关键词和标签写入同一个原站请求，并沿用筛选游标绑定。
