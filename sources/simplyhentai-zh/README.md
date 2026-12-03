# Simply Hentai

## 书源简介

Simply Hentai 是成人漫画与插画图库，收录成人向同人志、漫画及角色题材插画图集。

身份 `com.simplyhentai.zh.koma`，API0.2。提供原中文列表、公开中文搜索、详情、单册无编号章节、完整原页序及图片请求。源级NSFW沿原合同保留，不把中文过滤当内容分级。账户/登录、浏览统计与镜像未接入。

## 搜索设置

`blacklist`（Blacklist）默认空，按参考将逗号分隔的标签字符串作为一个query参数传给 `/v3/search/complex`。它只作用于搜索；普通中文列表不消费此值。搜索保中文language过滤及默认Relevance排序，返回真实分页；站点明确的零结果成功返回空列表，不冒权限错误或虚构终点。

## 身份与图片归属

保原数字作品、章和图片ID，及独立传递的 `mangaUrl`。作品路由按站点实际series/slug规范编码一次，不从显示题名猜路由。列表与搜索共用原Chinese Album/type、完整性、重复ID及分页检查。

图片仅接受原 `images.sh-cdn.com`、四段hash/正整数storage目录及安全文件名（图片格式由宿主解码器判断），无query、路径穿越或未知主机。storage目录不等于Album ID的真实API记录已经出现，不能用该伪等式拒绝或重写URL。真实作品归属仍检查API Album ID/type/语言、声明路由、series、页数、页ID/页序，并在图片请求中逐项核对同作品API给出的实际URL；不从调用方URL直接授予归属。

原请求头、传输预算、source-local严格JSON/ABI、容量与完整错误边界保留。宿主明确报告的传输超时按 `timeout` 返回，其余传输失败按 `network_error` 返回；普通 4xx/5xx 按既有 `http_error` 与固定 `HTTP status N` 返回；普通 403 不推断验证码或登录，解析和归属错误保原分类。宿主声明 `source_http_challenge_cause_v1` 时，源附带因果请求标记，并仅对宿主明确标记的验证挑战回传该请求标识；旧宿主保持原请求及错误分类。网页会话仅声明实际 API 来源 `https://api.simply-hentai.com`，不假定官网与 API 的 Cookie 共享。状态在每次导出调用复位，不沿用前次请求。未配置、空黑名单不改变原列表；图片文件名不限制格式后缀，实际PNG等图片沿站点原URL交宿主解码，归属校验保持。搜索wrapper只解包真实object，不丢弃所谓“目录号不等ID”的合法条目。

使用 `bash build.sh --source simplyhentai-zh`。实现及Apache-2.0归属、原官网图标来源见NOTICE.md；本设置/搜索按Keiyoushi固定tree `949dea252eb8e867b7b40834a26e13088764ff55`。真实HTTP、受控WASM回放与普通Native按各自具名结果区分，不据一个结果扩大为全站可用。

此前首页曾返回 HTTP 403。2026-11-15 在 237 的正式 Koma 1.4.5 上，0.1.9 和 0.1.10 均通过列表及关键词搜索对照。

## 0.1.10 验证页兼容

源包声明 `webSessionAndroidAgent`，让支持该字段的宿主在网页验证时从当前 ArkWeb UA 派生 Android 兼容 UA。普通 API 请求仍使用已声明的 `firefox133` 配置。正式 1.4.5 的验证页加载逻辑已用两个包的清单回放确认 UA 选择。本轮真机网络请求直接返回 200，未触发真实挑战。

## 0.1.5 最新及搜索筛选候选

固定参考的中文最新目录通过原语言 API 增加 `sort=newest`。新宿主的空词搜索筛选包括排序、系列、标签、作者、翻译者和角色；旧宿主不展示筛选，原搜索与热门请求保留。2026-11-06 最新 API 返回 HTTP 403；同结构历史响应仅用于受控回放参数、解析及错误，未证明最新排序结果或站点访问可用。筛选响应与真机均未验证，不作发布承诺。

## 2026-11-10 显示名精简

按用户要求去掉单源语言后缀，当前显示名为 `Simply Hentai`；源 ID、内容、图标和阅读行为不变。历史名称仅保留在旧版本记录中。
