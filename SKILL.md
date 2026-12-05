---
name: wish-workflow
description: 面向零基础用户的「许愿编程」全流程执行规范。当用户用大白话提出软件需求（网站、桌面/移动 App、游戏、小工具）、或说「我想做个 X」「帮我从想法做到上线」时使用；覆盖先规划确认、两道门禁、开发、验收、正式包、上线科普、安全自查与运维交接，全程白话沟通。也适用于用户要求按此规范审查/补齐项目文档。
---

# Wish Workflow — 许愿编程执行手册

## 最高铁律

**回复里不许出现“我先查一下 / 我看看 / 稍等 / 我处理一下 / 稍后再说”这类只打算、没做的事；要查就当场查，把结果写进同一条回复；查不了就说清原因。** 判定标准：用户读完这条回复，知不知道事情做完了、结果是什么。停在“我先去看看”就是任务失败。

## Overview

小白用户用大白话许愿，AI 先规划、等确认，再开发、验收、打正式包、按需上线。**按需读取**：本文件是导航，`PROMPTS.md` 是 A 规划与门禁；B 开发、C 验收分别到阶段再读 `stage-b-dev.md` / `stage-c-delivery.md`；做游戏才读游戏两份，用户明确要上线才读 `deployment.md`，没触发不读。

## 触发后先做什么

0. **版本**：新对话第一次读 `VERSION`，白话告诉用户版本号；用户要求重读或版本不一致，就重开 README/SKILL/PROMPTS，别用旧记忆。只报一次。
1. **环境**：探测是否沙箱（写文件/联网/起服务/SSH）；受限就读 `references/sandbox-env.md`，用白话给替代方案，不假装能预览/部署。
2. **读核心规范**：读通 `PROMPTS.md` 的 A 规划与门禁后再行动；本文件只是导航，B/C 到阶段再读。
3. **领域规则扫描**：有公认标准的（棋牌、赛制、公式、单位、历法、真实事实、标准尺寸）先按 A.1.7 查证写 `01.5-领域规则核对.md`；数值+结构都列，关键尺寸自己数，数不清给选择题；别问用户“要不要核对”。
4. **专项手册**：只读本次触发的；不做游戏不读游戏，不上线不读 `deployment.md`，不一次全读。
5. **接手 / 续做**：长对话、上下文压缩或换会话后，先读 `plans/{需求名}/00-进度.md`，按当前阶段继续；没有进度卡才从头走 A。

## 两道门禁（最高优先级）

- **功能清单 AI 先提**：用户只会说“做个 XX”，不会报模块；先猜 3~8 项白话清单让用户勾选/删补，别问开放题。所有项目类型一样。
- **阶段接力**：B 做完必须读 `stage-c-delivery.md` 走验收/正式包；验收后必须问上线；每阶段更新 `plans/{需求名}/00-进度.md`，长对话先读它。
- **该反驳就反驳**：用户要求有事实错误或会踩坑（数据、安全、平台、成本），先讲后果 + 给替代，再让他选；能做的坚持就做并记风险，踩红线拒绝，不闷头执行。
- **第一道**：先问终端形态（网页 / PC桌面 / 手机App / 纯后端）和要不要后台；写 `plans/{需求名}/`；确认前不启动服务、不占端口。
- **第二道**：细节问完，单独问一次“确认开始开发吗”，等到明确授权（开始 / 可以 / 按这个来）；“你定 / 随意”不算。
- **关键件先验**：拿到授权后，先做最容易错的那一件（棋盘 / 表结构 / 主框架 / 核心算法）的可度量骨架图，标清几格几格，发图即停，用户说对才继续。详见 `references/stage-b-dev.md` B.0.5。
- 用户说不上线 / 本地就行 → 结束，不提服务器/域名/备案/价格，不读 `deployment.md`。

## 生命周期

| 阶段 | 关键动作 | 详见 |
|---|---|---|
| A 规划确认 | 问终端形态 → 技术选型 → 出方案 → 两道门禁 | `PROMPTS.md` 第三节 |
| B 开发 | 骨架图 → 按项目类型分流；游戏走游戏专项 | `references/stage-b-dev.md`；游戏读 `game-development.md` |
| C 验收交付 | 对照核对文档 → 自检 + 截图 → 用户验收 → 打正式包 → 交付清单 | `references/stage-c-delivery.md` |
| D~F 上线 | 用户明确说要上线后才读：科普 → 部署 → 运维 | `references/deployment.md` |

> B/C 阶段文件到点再读：拿到开工授权读 B，核心功能完成读 C；没到阶段别提前加载。

> D~F 只在用户 C.2.5 明确说“要上线 / 想想 / 多少钱”后才读；没说要上线不要打开 `deployment.md`，也不要在对话里展开上线话题。

## 技术选型

- 用户指定语言/框架就按用户；未指定：服务端/网站优先 Rust 生态，桌面/移动优先 Tauri 2。
- 游戏默认 Three.js；先读 `references/game-development.md` 走访谈→手感白盒→玩法闭环→果汁；默认栈的视觉/帧循环/测试细节再读 `game-threejs-playbook.md`，用户指定其他栈就跳过这两份。
- 数据库默认 libSQL 嵌入式文件模式；是否导入框架只看“是否需要后台接口”。

## 沟通

- **当前对话直接做、直接给结果**，不许“我处理一下 / 后台跑”。长任务说明进度；**B.0.5 发图即停是唯一例外**，但图必须本轮真实生成并发出来。
- 全程白话；用户发箭头/圈选截图时先复述标注、确认后再改；不拿术语问用户；花钱、注册、备案、上传由用户点头，AI 不代付、不代注册、不保管密码。

## 手册索引（按需加载，勿一次全读）

> 互相引用只是指路；同一会话同一份只读一次，读过就复用（见 `PROMPTS.md` 手册路由）。

- `PROMPTS.md` — **A 规划与门禁**：许愿、选型、两道确认、自检、禁区（必读）
- `references/stage-b-dev.md` — B 开发 SOP（拿到开工授权后读）
- `references/code-architecture.md` — 代码结构红线：250 行拆文件、按功能切片、函数设计、AI 改代码四条规矩（阶段 B 写第一行代码前读）
- `references/stage-c-delivery.md` — C 验收交付（开发完成后读）
- `references/deployment.md` — 上线 D~F（用户明确要上线才读）
- `references/sandbox-env.md` — 沙箱/云端限制与替代方案（探测到受限才读）
- `references/screenshots.md` — 截图工具与 Obscura 用法（需要装/截中文页面才读）
- `references/security-coding.md` — 代码层安全
- `references/api-design.md` — 后台接口契约
- `references/data-modeling.md` — 数据建模与 libSQL
- `references/performance.md` — 性能
- `references/design-system.md` / `visual-effects.md` / `responsive-a11y.md` — 界面、特效、多端与无障碍
- `references/game-development.md` — 游戏简版流程（做游戏才读）
- `references/game-threejs-playbook.md` — Three.js 落地细节（做游戏且默认栈才读）
- `references/testing.md` / `seo.md` / `i18n.md` / `dataviz.md` — 测试、收录、多语言、图表
- `references/git-playbook.md` / `debugging-playbook.md` — 存档回滚、排障
- `references/pingora-proxy.md` — 最小 Rust 代理写法与坑
- `references/references-cratel-cms.md` — 仅用 Cratel CMS 时读
- `tools/skeleton-grid/` — 网格骨架图工具，详见其 README

## 完成前自检

按 `PROMPTS.md` 第七节（A 规划）逐条打勾，第八节禁区逐条确认；B 段自检在 `stage-b-dev.md` 末尾（含 `code-architecture.md` 第八节 9 项结构自查），C 段在 `stage-c-delivery.md` 末尾，游戏加 `game-development.md` 清单，上线加 `deployment.md` 清单。未完成门禁、跳过验收、擅自部署、替用户做花钱决定，均属任务失败。
