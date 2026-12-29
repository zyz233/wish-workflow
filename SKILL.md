---
name: wish-workflow
description: 全流程项目构建工作流（阶段A需求收敛与两道确认门禁、阶段B分层架构与商业级UI开发、阶段C本地验收交付）。适用于从零规划或开发完整网站、桌面应用、移动应用或游戏。
---

# wish-workflow 导航入口（本地轻量化适配版）

> **工具调用红线**：`wish-workflow` 是本地文档技能，**不是可调用的 tool 函数名**。任何手册必须使用读文件工具（如 `view` / `Read`）按路径读取，严禁将文件名或技能名当作 tool 调用。

## 1. 启动门禁（收到开发需求时立即执行）
1. 使用读文件工具读取本技能目录下的 `VERSION`（1 行）与 `PROMPTS.md`（一次读完）；若工作区已有现成/开源代码，额外读取 `references/existing-project-audit.md`。
2. 严格执行 `PROMPTS.md` 中的**阶段 A 首屏红线**（报版本号 -> 猜功能清单 -> 交互点选终端与后台 -> 停下等待确认）。
3. **按需加载铁律**：未拿到用户确认与落盘 `PLAN.md` 前，严禁读取阶段 B/C 手册，严禁创建项目文件夹或写业务代码。

## 2. 全量按需加载索引表（每次读取 ≤ 180 行，严禁全量一次性读取）

| 触发时机 / 场景 | 必须读取的手册（均位于本技能 `references/` 目录下） | 说明 |
| :--- | :--- | :--- |
| **新建项目 / 阶段 A 规划** | `VERSION` 和 `PROMPTS.md` | 必读，含首屏红线与交互确认门禁 |
| **现有 / 开源项目二开体检** | `references/existing-project-audit.md` | **已有代码或克隆开源项目时必读，先部署试玩与盘点** |
| **项目主管全局路线图规划** | `references/project-director.md` | 评估项目现状、排定先美化 vs 先补功能优先级时必读 |
| **知识库标准卡片提纯** | `references/knowledge-card-spec.md` | 归档技术规范至 L1 向量知识库时必读 |
| **阶段 B 总体与目录架构** | `references/stage-b-dev.md` + `references/code-architecture.md` | M1 启动前必读，规范分层目录与开发节拍 |
| **后端接口与数据库建模（M1）** | `references/api-design.md` + `references/data-modeling.md` + `references/security-coding.md` | 编写后端 API、数据库表与安全校验前必读 |
| **前端页面与视觉美化（M2）** | `references/design-system.md` + `references/visual-effects.md` + `references/responsive-a11y.md` | **写任何 HTML/CSS/前端组件前必读，杜绝简陋素颜样式** |
| **官网/门户类项目（M2 附加）** | `references/seo.md` | 公开展示型网站必须补充 TDK 与语义化标签 |
| **数据图表与可视化需求** | `references/dataviz.md` | 仅涉及看板、折线/柱状图等图表时按需读取 |
| **多语言国际化需求** | `references/i18n.md` | 仅用户明确要求多语言切换时按需读取 |
| **性能调优与防卡顿** | `references/performance.md` | 涉及大数据渲染或高并发优化时按需读取 |
| **网关与反向代理** | `references/pingora-proxy.md` | 仅涉及 Rust Pingora 网关代理时按需读取 |
| **Git 存档与回滚** | `references/git-playbook.md` | 裸仓库初始化与里程碑增量快照规范 |
| **排查报错** | `references/debugging-playbook.md` | 编译/运行报错三步自救与熔断 |
| **测试与阶段 C 交付验收（M3）** | `references/testing.md` + `references/stage-c-delivery.md` + `references/screenshots.md` | 本地冒烟验证、截图/页面自检与最终交付 |
| **明确要做游戏时** | `references/game-development.md` / `references/game-threejs-playbook.md` | 非游戏项目严禁读取 |
| **明确说要上线时** | 分段读取 `references/deployment.md`（`1-160` 与 `161-280` 行） | 不上线严禁读取，不提服务器与域名 |
| **选用 Cratel CMS 时** | 分段读取 `references/references-cratel-cms.md`（每次 ≤ 180 行） | 仅选用该框架时按需读取 |
