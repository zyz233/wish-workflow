# wish-workflow — 许愿编程执行手册

给**完全不懂技术**的用户使用：你用大白话「许愿」，AI 按本手册先规划、等你确认，再开发、验收、打正式包、按需上线。AI 全程白话沟通，不拿术语轰炸你。

本目录既是项目文档，也是可直接给 CodeBuddy 使用的 `wish-workflow` 技能（`SKILL.md` 为入口）。

## 新对话怎么问（复制这一段即可）

```text
请打开 https://github.com/zyz233/wish-workflow 读 README.md 和 SKILL.md，然后按里面的指引开始。我一条条说需求，你先规划、等我确认再动手。
```

就是这么一句。AI 读到本仓库后会自动：先问终端形态（网页/PC/手机）和是否需要后台 → 出规划方案 → **等你明确说"开始"才开发** → 本地验收 → 告知开发版、确认后打正式包 → 问你要不要上线（不需要就结束）。

## 作为 CodeBuddy 技能安装

### 方式 1：让 AI 帮你装（最省事，推荐）

把下面这段发给新对话的 AI，它会自动 clone、重启并确认技能列表：

```text
请帮我安装 wish-workflow 技能：
git clone https://github.com/zyz233/wish-workflow.git ~/.codebuddy/skills/wish-workflow
装好后重启，确认技能出现在列表里。
```

你不用敲任何命令，把这段复制过去就行。

### 方式 2：自己 git clone

用户级安装（所有项目可用）：

```bash
git clone https://github.com/zyz233/wish-workflow.git ~/.codebuddy/skills/wish-workflow
```

项目级安装（只对当前仓库生效）：

```bash
mkdir -p <你的项目>/.codebuddy/skills
git clone https://github.com/zyz233/wish-workflow.git <你的项目>/.codebuddy/skills/wish-workflow
```

装完重启 CodeBuddy。

### 方式 3：下载 zip 导入

下载 `wish-workflow.zip` → CodeBuddy Skills 面板 → **导入技能** → 选 zip → 重启。

## 怎么触发技能

- **自动触发**：直接用大白话提需求，如「我想做个网站 / App / 小工具」「帮我从想法做到上线」。
- **手动选用**：输入框打 `/` 选 `wish-workflow`，或点 Skills 菜单搜索。
- **显式指定**：说「按 wish-workflow 规范做」。

## 它和普通「提示词模板」有什么不同

| 常见 AI 编程提示词 / Spec 工具 | wish-workflow |
|---|---|
| 默认你已经会编程、已定技术栈 | **零基础友好**：先问你"在哪用、要不要联网存数据"，再决定技术栈 |
| 止步于"出规格 / 写代码" | 覆盖**全生命周期**：规划 → 开发 → 验收 → 正式包 → 上线科普 → 安全自查 → 运维交接 |
| 绑定某个具体框架 | **框架可选许愿主体**：单机项目不导入任何框架；需要时才按 `framework-adapters/` 接入 |
| AI 容易问完就开发 | **两道独立确认强制门禁**：回答细节 ≠ 授权开发，必须单独说"开始" |

## 核心机制（给想了解的人）

- **终端形态 + 后台需求决定一切** → 技术选型（桌面/移动优先 Tauri 2；服务端/网站优先 Rust 生态；用户指定则用用户的）。
- **两道确认门禁**：问细节 → 单独问"确认开工吗" → 明确授权才动手。
- **项目类型分流**：网站走网站 SOP；桌面/移动/游戏走通用软件 SOP；单机无接口项目不碰任何框架。
- **交付规范**：先开发版 → 用户确认 → 打正式包（release）→ 再问上线 → 上线前安全自查 + 费用/备案科普。

## 仓库结构

```
SKILL.md                           技能入口：触发描述、两道门禁、生命周期、手册索引
README.md                          本文件：新对话引导 + 安装方式 + 项目说明
PROMPTS.md                         权威主规范（生命周期、门禁、选型、沟通、上线、自检、禁区）
framework-adapters/
  rust_cms.md                      rust_cms 可选适配器（导入条件、区块配方、打包部署）
references/
  pingora-proxy/                   AI 自动部署 Rust 代理时参考的最小实现（用户不用碰）
  visual-effects.md                全维度视觉特效词典（按技术栈路由：WGSL/Compute/CSS/Braille 等）
  design-system.md                 界面设计静态基础规范（配色/字体/间距/明暗主题，AI 自动套用）
  responsive-a11y.md               响应式与无障碍规范（多端适配/触控热区/对比度/键盘可达，交付前 13 项自查）
  security-coding.md               代码层安全编码规范（防注入/防越权/防泄露，交付前 11 项自查）
  debugging-playbook.md            按症状排查手册（九大高频故障排查流 + 两振出局熔断 + 回归验证门禁）
  api-design.md                    后台接口契约规范（路由/统一响应/分页/错误码，语言无关）
  data-modeling.md                 数据建模与存储规范（选型/表结构/索引/迁移/并发/备份，交付前 13 项自查）
  performance.md                   全栈性能规范（首屏/交互/数据库/正式包瘦身，交付前 11 项自查）
  seo.md                           网站收录与分享规范（公私分流/元数据/收录文件，交付前 12 项自查）
  testing.md                       自动化测试与用户感知验收规范（交付前 11 项自查）
  i18n.md                          国际化与多语言适配规范（按需触发，交付前 11 项自查）
  dataviz.md                       数据可视化规范（图表选型/色板/刻度/降采样，交付前 12 项自查）
  git-playbook.md                  Git 存档与回滚手册（防泄密/安全回滚/推送门禁，交付前 12 项自查）
```

## 许可

MIT
