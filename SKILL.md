---
name: wish-workflow
description: 全流程项目构建工作流（阶段A需求收敛与两道确认门禁、阶段B分层架构开发与Git快照、阶段C本地验收交付）。适用于从零规划或开发完整网站、桌面应用、移动应用或游戏。
---

# wish-workflow 导航入口（本地轻量化适配版）

> **工具调用红线**：`wish-workflow` 是本地文档技能，**不是可调用的 tool 函数名**。任何手册必须使用 `view` 工具按路径读取，严禁将文件名或技能名当作 tool 调用。

## 1. 启动门禁（收到开发需求时立即执行）
1. 调用 `view` 读取 `VERSION`（1 行）与 `PROMPTS.md`（≤ 120 行，一次读完）。
2. 严格执行 `PROMPTS.md` 中的**阶段 A 首屏红线**（报版本号 -> 猜功能清单 -> 确认终端与后台 -> 停下等待确认）。
3. **按需加载铁律**：未拿到用户明确“确认开始开发”授权前，严禁读取阶段 B/C 手册，严禁创建项目文件夹或写业务代码。

## 2. 按需加载索引表（每次 `view` ≤ 180 行）

| 触发时机 | 必须执行的动作 | 说明 |
| :--- | :--- | :--- |
| **新建项目 / 阶段 A 规划** | `view` 读取 `VERSION` 和 `PROMPTS.md` | 必读，含首屏红线与两道门禁 |
| **需要规划正反例参考** | `view` 读取 `references/stage-a-examples.md` | 仅在拿不准话术或边界时按需读取 |
| **拿到开工授权 / 阶段 B** | `view` 读取 `references/stage-b-dev.md` | 开发 SOP 与安全命令模板 |
| **设计项目目录结构** | `view` 读取 `references/code-architecture.md` | 分层目录规范 |
| **开发完成 / 阶段 C 验收** | `view` 读取 `references/stage-c-delivery.md` | 本地验收与交付清单 |
| **Git 存档与回滚** | `view` 读取 `references/git-playbook.md` | 裸仓库关联与增量快照规范 |
| **排查报错** | `view` 读取 `references/debugging-playbook.md` | 症状排查与熔断 |
| **明确要做游戏时** | `view` 读取 `references/game-development.md` | 非游戏项目严禁读取 |
| **明确说要上线时** | 分段 `view` 读取 `references/deployment.md`（`1-160` 与 `161-280` 行） | 不上线严禁读取，不提服务器与域名 |
| **选用 Cratel CMS 时** | 分段 `view` 读取 `references/references-cratel-cms.md`（每次 ≤ 180 行） | 仅选用该框架时按需读取 |
