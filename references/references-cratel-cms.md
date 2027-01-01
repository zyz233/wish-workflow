# Cratel CMS 框架适配器

> **本文件是 `wish-workflow` 的可选框架适配层。** 只有当 A.1.5 选型判断需要 `Cratel CMS`（网站渲染 / 带后台接口的通用数据服务）时才读；**单机无接口项目全程不碰它**。
>
> 框架本体是独立开源项目（`https://github.com/zyz233/cratel-cms`）。**代码细节以它仓库内的文档为准**：`AGENTS.md`（仓库协作与接入总入口）、`QUICKSTART.md`（配置闭环）、`CODEBUDDY.md`（第 5 节有各场景配方）、`使用手册.md`（字段类型与错误表）、`docs/03~05`——那里的示例比本文件完整，本文件只保留接线、顺序和坑，不重复抄示例，**两边冲突时以仓库文档为准**。
>
> 它自带一份简版许愿流程（`docs/18-许愿模式.md`）：**走 wish-workflow 时完全不读它**，流程和门禁只有一套，见本文第十节。

---

## 一、什么时候用 / 不用

| 用 | 不用 |
|---|---|
| 官网 / 品牌站 / 内容站，要浏览器能访问、能后台改文字图片 | 纯单机工具、纯静态页（几百行 HTML 就够） |
| 需要后台管理 + 数据 API（文章、案例、商品、留言） | 用户明确指定别的后端 / CMS |
| 桌面或移动 App 要一个通用数据服务（账号、存档、排行榜） | 游戏渲染循环（CMS 不是游戏引擎） |

**和门禁的关系**：读本文件 ≠ 可以开工。克隆、生成配置、起服务都要等阶段 A 第 2 道确认之后；确认前只读文档、写方案。

### 1.1多端共用数据源的标准化接入指南（小程序 / PC 管理端 + cratel-cms）

当阶段 A 检测到「小程序端 + PC 管理端」或任何多终端需求时，后端优先采用无头 CMS 底座，标准接线顺序如下（交叉平台通用，本技能目录内**严禁写入任何本机绝对路径**）：

1. **克隆并读仓库文档**：`git clone https://github.com/zyz233/cratel-cms` 到独立项目目录，先读 `AGENTS.md`（总入口与协作约定），再读 `QUICKSTART.md`（配置闭环）与 `使用手册.md`（字段类型与错误表）；细节以仓库文档为准。
2. **优先通过 `content.toml` 定义集合与字段**：一次定义即自动获得 `/api/{collection}`（GET/POST/PUT/DELETE）与内置 Vue 3 Admin 后台，**直接复用内置后台，禁止重复造轮子写第二套管理界面**；客户端（小程序 / PC 前台 / 移动端）统一通过同一套 REST API 读写数据。集合权限 `[collections.access]` 必须显式声明，用户/鉴权集合设为 admin-only。
3. **静态校验必过**：每次修改 `content.toml` / `cms.toml` 后运行 `cratel config check`（或 `./target/debug/cratel config check`），输出 `"ok": true` 才允许启动与联调。
4. **启动与健康探活**：`./start.sh`（或 `cargo run`），默认端口 `6502`、`/healthz` 返回 `{"status":"ok"}`；引擎真机验收按该原生入口探活，不得覆盖其原生目录结构与 `cms.db`。
5. **多端联动**：小程序端与 PC 端共用同一集合 slug 与 API 契约；新增字段只改 `content.toml` + `config check`，两端同步读取，无需分别改后端代码。

---

## 二、关键事实（v0.2.2，2026-12-05 实测）

| 项 | 值 |
|---|---|
| 仓库 | `https://github.com/zyz233/cratel-cms`（public，MIT） |
| 包名 / 二进制 | **`cratel`**（别写成 cms、也别按旧名字猜） |
| 配置文件 | `cms.toml`（运行参数）、`content.toml`（内容模型）；从对应的 `.example` 复制 |
| 数据 | `cms.db`（libSQL/SQLite，WAL 模式）+ `uploads/` |
| 本地端口 | `6502`（`cms.toml` 的 `[server].port` 或 `CMS_PORT` 可改；`./start.sh` 端口被占会自动换） |
| 后台 | <http://127.0.0.1:6502/>（同端口）；双端口模式（`CMS_DUAL_PORT=1`）时后台走 `[server].admin_port`，默认 9501 |
| 官网路由 | `GET /site/{slug}`、`/news`、`/news/{slug}`、`/sitemap.xml`、`/robots.txt` |
| API | `/api/_schema`、`/api/auth/{login,me,logout,change-password}`、`/api/{collection}[/{id}]`、`/api/{collection}/upload`、`/api/globals/{slug}`、`/media/{doc_id}` |
| 健康探活 | `GET /healthz` → `{"status":"ok"}`（默认端口 `6502`；引擎真机验收入口） |
| CLI | `cratel serve`、`cratel config check`、`cratel migrate {status|up|rollback}` |
| 工具链 | Rust 1.85+ / edition 2024；Node ≥ 26.13.1；TypeScript 固定 5.9.3（不要升 7） |
| 版本核对 | `Cargo.toml` 的 `version` 与 git tag（当前 `v0.2.2`） |

**一条命令启动**：`./start.sh` 自动完成「查 Node/cargo → 从 example 生成配置 → npm install + build → cargo build → config check → 选空闲端口 → 起服务 → 健康检查」，并把**实际地址、管理员邮箱、初始密码**打印出来。用户不需要装 Node 之外的东西，也不需要会 Rust。

---

## 三、导入步骤（拿到开工授权后）

1. **选目录**：项目要独立成目录（如 `projects/{项目名}/`），**不要塞进 wish-workflow 仓库，也不要塞进框架仓库改**。已有本地副本就直接用，别重复克隆。
2. **读文档，不全读，且以仓库文档为准**：`AGENTS.md`（接入总入口与协作约定）→ `README.md`（能做什么）→ `QUICKSTART.md`（配置闭环、模板与样式示例）→ `CODEBUDDY.md`（第 5 节：加集合/字段/区块/Global/API/Admin 的配方，示例最全）→ 按任务查 `使用手册.md` 与 `docs/03~05`。一次只读需要的两三份。**要代码示例和配方就照仓库文档抄，本文件只是接线图**；`docs/18` 在走本流程时不读。
3. **起本地**：`./start.sh`。抓终端的实际端口、管理员邮箱、初始密码，**直接告诉用户**，不要让他自己翻终端。
4. **别做的三件事**：不要随手 `cargo clean`（如果和别的工程共用 `target` 目录，会连带清掉别人的编译产物，先确认是独立目录）；不要用 `cmd &` 起服务（孤儿进程占着 DB，登录报 readonly）；不要在用户没确认时改 `cms.db`。
5. **上线前必改**：`CMS_ADMIN_PASSWORD` 换成强密码、`CMS_JWT_SECRET` 换正式密钥（≥16 字符，release 构建缺了会拒绝启动），并备份 `cms.db`（连 `-wal`/`-shm`）与 `uploads/`。

---

## 四、内容模型：先改配置，不改 Rust

框架是配置驱动的：**加集合、加字段、加区块、加全局配置，只改 `content.toml`，不写 Rust、不重新编译**。改 Rust 只在换字段类型、加 Hook、加插件、改渲染逻辑时才需要。

- **两个文件的边界**：`cms.toml` 管端口/数据库/上传/鉴权/限流/分页；`content.toml` 管集合、字段、权限、全局、区块。环境变量优先级更高。
- **密钥只走环境变量**（`CMS_JWT_SECRET`、`CMS_ADMIN_PASSWORD`），任何文件里都不写密钥。
- **字段类型**（`field_type` 取值）：`text`、`textarea`、`number`、`boolean`、`date`、`select`、`rich_text`、`json`、`group`、`upload`、`array`、`blocks`。数组/对象类字段加 `sub_fields` 就会自动生成增删行的结构化控件。
- **slug 规则**：集合/全局 slug 只能小写字母、数字、下划线、连字符；区块 slug 允许驼峰（它不进 URL）。**slug 是路由和 API 契约，不要为了汉化改它**，显示名用 `.label("中文")`。
- **权限默认值不安全**：`CollectionAccess` 默认全 `Anyone`，**每个新集合都要显式写 `[collections.access]`**；用户/认证集合必须 admin-only。私密字段（密码等）加 `private = true`。
- **改配置后必跑** `cratel config check`：它校验 TOML 语法、slug 重复、relation 指向、`allowed_blocks` 引用、模板变量与字段是否对得上。输出 `"ok": true` 才算过。

---

## 五、网站类开发步骤（框架专属）

### 步骤 1 — 把需求拆成区块

先自检：项目是「网站」吗？不是就回 B.0 走 B.1，别套区块流程。

- 框架只内置 4 个原子区块：`text` / `rich-text` / `image` / `video`。**默认少用**，它们只适合一段纯文字或一张图。
- 其余一律**自建组合区块**：语义命名（`hero`、`featureGrid`、`timeline`、`testimonial`、`cta`），字段 = 模板要用的变量。
- 例：「顶部大标题 + 三个业务卡片 + 时间轴 + 客户评价 + 底部按钮」→ `hero` + `featureGrid` + `timeline` + `testimonial` + `cta`，**0 个默认区块**。
- 页面里默认区块过半，说明偷懒了，回去重做。

### 步骤 2 — 在 `content.toml` 定义区块

每块一段 `[[blocks]]`，字段用 `[[blocks.fields]]`。**别忘了同步 `pages.blocks` 的 `allowed_blocks`**：不在白名单里的块，后台的区块选择器里就看不到（API 不拦，前台也能渲染，但用户没法在后台编辑它；`config check` 也不会提醒这一点，只能自己记）。

```toml
[[blocks]]
slug = "hero"
label = "大标题横幅"

[[blocks.fields]]
name = "title"
field_type = "text"
label = "主标题"
required = true

# 页面字段里放开这个块
[[collections.fields]]
name = "blocks"
field_type = "blocks"
label = "页面内容"
allowed_blocks = ["text", "rich-text", "image", "video", "hero", "featureGrid", "timeline", "testimonial", "cta", "logoWall", "mediaShowcase"]
```

### 步骤 3 — 写模板 `templates/blocks/{slug}.html`

- 文件名 = 区块 slug（驼峰原样，如 `featureGrid.html`）；**没模板 = 该块无输出**（原子块例外，有内置模板）。
- 变量用 `{{ block.字段名 }}`，**字段名必须与配置完全一致**（严格模式，写错 `config check` 会报）。
- **HTML 自动转义**（`.html` 模板默认开），所以正文直接 `{{ block.title }}` 就安全；**只有 URL 要走 `safe_url()`**：`{{ safe_url(block.ctaUrl) }}`，它只放行 `/`、`http://`、`https://`，其余返回空串。
- 数组字段（`textarea` 里存的 JSON）用 `{{ block.itemsJson | json_parse }}` 遍历，解析失败返回空数组，不会整页炸。
- 换行：`{{ block.desc | replace("\n", "<br>") | safe }}`；默认值：`{{ block.x | default("") }}`。

### 步骤 4 — 样式（关键坑）

`templates/style.css` **一旦存在就是整份替换内置 CSS**，不是追加。所以：

- **方案 A（推荐）**：不建 `style.css`，组合区块样式**内联写在模板里**（`<section style="...">`）。零风险，改一个块不影响全站。
- **方案 B**：要统一配色/改全站风格时，建 `templates/style.css` 写**完整样式**，并建 `templates/layout.html` 放 `{{ style }}` 插槽。**只写几行会让整站裸奔**。
- 整页外壳 `layout.html` 可用变量：`title` / `description` / `head_extra` / `style` / `header` / `blocks` / `footer`。不提供就用框架默认外壳。

### 步骤 5 — 建页面、填内容

后台可视化编辑最省事（页面 → 新建 → 加区块 → 填字段）。要脚本化或批量时走 API：

```bash
# 1) 登录拿 token（邮箱/密码用启动时生成的，不要用默认 admin/admin）
TOKEN=$(curl -s -X POST http://127.0.0.1:6502/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"<admin-email>","password":"<admin-password>"}' \
  | python3 -c 'import sys,json;print(json.load(sys.stdin)["token"])')

# 2) 建页面：字段名以 content.toml 里 pages 的定义为准
curl -s -X POST http://127.0.0.1:6502/api/pages \
  -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
  -d '{"slug":"about","title":"关于我们","blocks":[
    {"blockType":"hero","title":"关于我们","subtitle":"一句话介绍","ctaText":"联系我们","ctaUrl":"/site/contact"},
    {"blockType":"featureGrid","itemsJson":"[{\"icon\":\"✦\",\"title\":\"业务一\",\"desc\":\"一句话\"}]"}
  ]}'

# 3) 访问
curl -s http://127.0.0.1:6502/site/about
```

> 页面 slug 决定 `/site/{slug}`；想用 `/about` 这种短路径，在 `cms.toml` 的 `[site] short_routes = ["about"]` 里登记。

### 步骤 6 — 图片素材

用户给的图片要先入库才能引用：

```bash
curl -s -X POST http://127.0.0.1:6502/api/media/upload \
  -H "Authorization: Bearer $TOKEN" \
  -F "file=@/path/to/image.png"
# 返回里 url 已经是 /media/{id}，直接填进区块图片字段
# 缩略图 /media/{id}?size=thumbnail（320） 中图 ?size=medium（800）
```

上传受集合的 `[collections.upload]` 限制：`mime_types` 白名单（默认 `image/`）、`max_size`（默认 5MB）。传不上去先看这两项，不要盲改代码。

### 步骤 7 — 验证（每步都要过，别只看 HTTP 200）

```bash
../target/debug/cratel config check        # 普通 clone 用 ./target/debug/cratel；必须 "ok": true
curl -s http://127.0.0.1:6502/healthz      # {"status":"ok"}
curl -s http://127.0.0.1:6502/site/{slug}  # 200 且内容/结构正确
```

最后**用浏览器截图看视觉效果**，配色、间距、模块顺序都要对，不能只验状态码。

---

## 六、用户发图片时：先判断意图，别默认"照着做"

| 意图 | 典型说法 / 特征 | 怎么做 |
|---|---|---|
| **A. 设计稿 / 参考版式，要还原** | 「照这个做」「按这个风格改官网」；整页设计图、竞品截图 | 走下面的还原流程 |
| **B. 截屏提问** | 「这个报错怎么回事」「后台怎么没这个页面」；错误提示、控制台截图 | 正常回答问题，**不要改站点**；涉及框架就读对应 docs 再答 |
| **C. 随手参考 / 素材图** | 「想要这种感觉」「用这张做头图」；单张照片、图标 | 提取风格或上传素材；是否建页面看用户是否明确要 |
| **D. 意图不明** | 只发图不说话 | 简短问一句确认，别擅自大改 |

**还原流程（仅 A）**：① 先复述你看到的布局/配色/模块，问一句「对吗」；② 每个视觉模块映射成自建区块；③ 从图里取色写内联样式，**不要套框架默认紫渐变**；④ 设计稿本身不贴上网站，图片位用上传素材或占位；⑤ 交付标准 = 结构一致、配色接近、模块齐全。

---

## 七、组合区块配方库（直接抄，按需改）

每个配方：`content.toml` 定义 + 模板（内联样式，零样式风险）。共用约定：定义后记得加进 `allowed_blocks`；配色从用户参考图取，示例色只是占位。

### 配方 1：`hero` — 顶部大标题横幅

```toml
[[blocks]]
slug = "hero"
label = "大标题横幅"

[[blocks.fields]]
name = "title"
field_type = "text"
label = "主标题"
required = true

[[blocks.fields]]
name = "subtitle"
field_type = "text"
label = "副标题"

[[blocks.fields]]
name = "ctaText"
field_type = "text"
label = "按钮文字"

[[blocks.fields]]
name = "ctaUrl"
field_type = "text"
label = "按钮链接"
```

```html
<section style="background:linear-gradient(135deg,#4f46e5,#7c3aed);color:#fff;padding:88px 24px;text-align:center">
  <h1 style="font-size:44px;margin:0 0 16px">{{ block.title }}</h1>
  {% if block.subtitle %}<p style="font-size:18px;opacity:.92;margin:0 0 28px">{{ block.subtitle }}</p>{% endif %}
  {% if block.ctaText %}<a href="{{ safe_url(block.ctaUrl | default('/')) }}" style="display:inline-block;background:#fff;color:#4f46e5;padding:12px 28px;border-radius:10px;font-weight:700">{{ block.ctaText }}</a>{% endif %}
</section>
```

### 配方 2：`featureGrid` — 特性 / 业务卡片网格

```toml
[[blocks]]
slug = "featureGrid"
label = "特性卡片网格"

[[blocks.fields]]
name = "itemsJson"
field_type = "textarea"
label = "卡片 JSON（[{\"icon\":\"✦\",\"title\":\"...\",\"desc\":\"...\"}]）"
```

```html
<section style="max-width:1120px;margin:0 auto;padding:56px 24px">
  {% set items = block.itemsJson | json_parse %}
  <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:24px">
  {% for item in items %}
    <div style="background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:28px;box-shadow:0 2px 10px rgba(15,23,42,.04)">
      <div style="font-size:28px;color:#4f46e5">{{ item.icon | default('✦') }}</div>
      <h3 style="font-size:17px;margin:12px 0 8px">{{ item.title }}</h3>
      <p style="font-size:14px;color:#64748b;line-height:1.7;margin:0">{{ item.desc }}</p>
    </div>
  {% endfor %}
  </div>
</section>
```

### 配方 3：`timeline` — 发展时间轴

```toml
[[blocks]]
slug = "timeline"
label = "时间轴"

[[blocks.fields]]
name = "stepsJson"
field_type = "textarea"
label = "节点 JSON（[{\"year\":\"2020\",\"title\":\"...\",\"desc\":\"...\"}]）"
```

```html
<section style="max-width:860px;margin:0 auto;padding:56px 24px">
  {% set steps = block.stepsJson | json_parse %}
  <h2 style="font-size:30px;text-align:center;margin:0 0 40px">发展历程</h2>
  {% for step in steps %}
    <div style="border-left:3px solid #4f46e5;padding:0 0 28px 24px;margin-left:12px">
      <div style="font-weight:800;color:#4f46e5">{{ step.year }}</div>
      <h3 style="font-size:17px;margin:6px 0">{{ step.title }}</h3>
      <p style="color:#64748b;margin:0;font-size:14px">{{ step.desc }}</p>
    </div>
  {% endfor %}
</section>
```

### 配方 4：`testimonial` — 客户评价

```toml
[[blocks]]
slug = "testimonial"
label = "客户评价"

[[blocks.fields]]
name = "quote"
field_type = "textarea"
label = "评价内容"
required = true

[[blocks.fields]]
name = "author"
field_type = "text"
label = "评价人"
```

```html
<section style="max-width:760px;margin:0 auto;padding:48px 24px;text-align:center">
  <div style="background:#eef2ff;border-radius:16px;padding:40px 32px">
    <div style="font-size:40px;color:#c7d2fe;line-height:1">“</div>
    <p style="font-size:19px;color:#334155;margin:12px 0 20px;line-height:1.8">{{ block.quote }}</p>
    {% if block.author %}<div style="color:#64748b;font-size:14px">— {{ block.author }}</div>{% endif %}
  </div>
</section>
```

### 配方 5：`cta` — 底部行动号召

```toml
[[blocks]]
slug = "cta"
label = "行动号召"

[[blocks.fields]]
name = "title"
field_type = "text"
label = "标题"

[[blocks.fields]]
name = "buttonText"
field_type = "text"
label = "按钮文字"

[[blocks.fields]]
name = "buttonUrl"
field_type = "text"
label = "按钮链接"
```

```html
<section style="background:#0f172a;color:#fff;text-align:center;padding:64px 24px">
  <h2 style="font-size:30px;margin:0 0 24px">{{ block.title }}</h2>
  <a href="{{ safe_url(block.buttonUrl | default('/')) }}" style="display:inline-block;background:linear-gradient(135deg,#4f46e5,#7c3aed);color:#fff;padding:14px 32px;border-radius:10px;font-weight:700">{{ block.buttonText }}</a>
</section>
```

### 配方 6：`logoWall` — 合作伙伴 Logo 墙

```toml
[[blocks]]
slug = "logoWall"
label = "伙伴墙"

[[blocks.fields]]
name = "itemsJson"
field_type = "textarea"
label = "Logo JSON（[{\"name\":\"...\"}]）"
```

```html
<section style="max-width:1120px;margin:0 auto;padding:48px 24px;text-align:center">
  {% set items = block.itemsJson | json_parse %}
  <div style="display:flex;flex-wrap:wrap;gap:32px;justify-content:center;align-items:center">
  {% for item in items %}
    <div style="color:#94a3b8;font-weight:700;font-size:18px">{{ item.name }}</div>
  {% endfor %}
  </div>
</section>
```

### 配方 7：`mediaShowcase` — 图左文右

```toml
[[blocks]]
slug = "mediaShowcase"
label = "图文展示"

[[blocks.fields]]
name = "imageUrl"
field_type = "text"
label = "图片地址（/media/{id}）"

[[blocks.fields]]
name = "title"
field_type = "text"
label = "标题"

[[blocks.fields]]
name = "desc"
field_type = "textarea"
label = "描述"

[[blocks.fields]]
name = "buttonText"
field_type = "text"
label = "按钮文字"

[[blocks.fields]]
name = "buttonUrl"
field_type = "text"
label = "按钮链接"
```

```html
<section style="max-width:1120px;margin:0 auto;padding:64px 24px;display:flex;gap:56px;align-items:center;flex-wrap:wrap">
  <div style="flex:1 1 420px;min-width:280px">
    <div style="background:#fff;border:1px solid #e2e8f0;border-radius:16px;overflow:hidden;box-shadow:0 12px 40px rgba(15,23,42,.1)">
      <img src="{{ safe_url(block.imageUrl) }}" alt="{{ block.title | default('') }}" style="display:block;width:100%;height:auto">
    </div>
  </div>
  <div style="flex:1 1 420px;min-width:280px">
    <h2 style="font-size:34px;margin:0 0 20px;letter-spacing:-.5px">{{ block.title }}</h2>
    <p style="font-size:16px;line-height:1.9;color:#64748b;margin:0 0 28px">{{ block.desc }}</p>
    {% if block.buttonText %}<a href="{{ safe_url(block.buttonUrl | default('/')) }}" style="display:inline-block;background:#4f46e5;color:#fff;padding:14px 30px;border-radius:10px;font-weight:700">{{ block.buttonText }}</a>{% endif %}
  </div>
</section>
```

> 配色（`#4f46e5` 等）只是示例，**从用户图片里取色替换**，这才是"按图许愿"。

---

## 八、打包与部署（框架专属）

### 打包清单

- 进包：`cratel` 二进制 + `cms.toml` + `content.toml` + `templates/` + `static/`
- 排除：`cms.db*`（数据单独备份迁移）、`.env*`（密钥走环境变量）、`.cratel.pid`、`target/`、`node_modules/`、`uploads/`（用户数据，单独拷）
- 构建：`cargo build --release`（Admin 是编译进二进制的；**改过前端先 `cd admin && npm run build`**，否则带的是旧界面）

### 运行环境变量

`CMS_JWT_SECRET`（必填，≥16）、`CMS_ADMIN_PASSWORD`、`CMS_ADMIN_EMAIL`、`CMS_DB`、`CMS_PORT`、`CMS_SITE_URL`（sitemap/分享链接用）、`CMS_UPLOAD_DIR`、`CMS_DB_READ_CONNS=2`、`CMS_DUAL_PORT=1`（前后台分端口）。

### 部署（默认用户自己电脑，不用买服务器）

1. 建运行目录：程序 / 数据库 / 上传 / 备份分开；把产物和配置放好（**远程才需要上传**）。
2. **必须配开机自启**：Linux 用 systemd、macOS 用 launchd、Windows 用任务计划；**只有 nohup 不算配好**。提醒用户「关机或休眠，网站就打不开」。
3. 反向代理：**默认由 AI 写一个最小 Pingora 代理**（入口端口 → 上游固定转发，参考本仓库 `references/pingora-proxy.md`，完整示例见框架 `docs/16-Pingora代理.md`），`cargo build --release` 出单二进制，配后台服务；**用户不用写代码**。配 Cloudflare 隧道 = 免备案 + 自带 HTTPS。用户明确要 nginx/Caddy 时按用户的来。
4. 三层验证：`curl 后端端口` → `curl 代理端口` → `curl 公网域名`，再打开页面截图。
5. 升级/回滚按框架 `docs/17-升级指南.md`：先备份 `cms.db`（连 `-wal`/`-shm`）+ `uploads/` + 两个 toml，再换二进制；出问题退回旧二进制和旧库。

> 运行期**不需要 Node / nginx**，前端已嵌进二进制。详见框架 `docs/13`、`docs/14`。若升级到云服务器：香港/海外节点通常免备案，大陆节点要备案 10–20 天；AI 不主动要求买。

---

## 九、常见坑（踩过才知道的，逐条避开）

1. **二进制叫 `cratel`**：脚本、systemd、命令行、日志路径都按这个名字写，别猜别的。
2. **`cargo test` 不更新 `target/debug/cratel`**：改完代码要验 HTTP，先 `cargo build` 确认二进制时间戳变了，再彻底杀掉旧进程（旧进程会静默占端口，新二进制起不来也不报错）。
3. **别用 `cmd &` 起服务**：会留下无 PID 文件的孤儿进程，旧进程抓着 DB，登录报 "attempt to write a readonly database"。
4. **`config check` 只认真实字段引用**：它校验 `block.xxx` 与字段是否一致，不误报 Jinja 语法/循环变量；但"块没加进 `allowed_blocks`"这种后台选不到的问题它不报，只能自己对。
5. **`style.css` 是整份替换**，不是追加；覆盖就必须整份写 + `layout.html` 放 `{{ style }}`。
6. **Node / TS 版本别乱动**：Node ≥ 26.13.1，TypeScript 固定 5.9.3（TS 7 与 vue-tsc 不兼容）。非交互 shell 记得把 Node bin 加进 PATH。
7. **不要裸 SQL 改 `documents`**：`doc_fields` 索引会和 JSON 脱节，列表筛选、排序全乱。改数据走 API 或后台。
8. **上传失败先看配置**：`[collections.upload]` 的 `mime_types` 和 `max_size`；服务端还会校验文件头签名，改扩展名骗不过。
9. **release 构建缺 `CMS_JWT_SECRET` 会拒绝启动**（≥16 字符）；这也是一层保护，别为了让它跑起来把密钥写进配置文件。
10. **一次只读需要的那几份 docs**：18 份全读进上下文既超预算又容易串味；按任务查（配置三份、Admin 两份、部署三份）。

---

## 十、在许愿流程里怎么用

- **触发**：A.1.5 选型确认要后台/网站渲染时才导入；阶段 B 写页面/配置时读本文件，同一会话只读一次。
- **和框架自带 `docs/18` 的分工**：走本流程时 **`docs/18` 一个字都不读**——不看它的访谈顺序、不看它的确认步骤，流程只认 wish-workflow 的 A~F。cratel 的代码类文档（QUICKSTART / CODEBUDDY / 使用手册 / docs/03~05）照常读，那是代码参考，不是流程。
- **文档优先级**：代码、配置、模板、示例 → 以 cratel 仓库文档为准（比本文件全）；流程、门禁、话术 → 以 wish-workflow 为准。两套不混用，用户只该看到一套流程。
- **没装 wish-workflow 的项目**：那是 cratel 自己的事，用 `docs/18` 兜底，与本流程无关；这里不展开、也不替它设计流程。
- **验收**：过 C 段自检时，网站类额外确认「页面 slug 与规划一致、每个自建区块有模板且渲染正确、默认区块没滥用、后台能改文字图片、上传能出图」；多端类额外确认「`content.toml` 定义的集合在 `/api/{collection}` 与内置 Vue 3 Admin 后台双端一致、小程序与 PC 端读取同一数据源、`cratel config check` 为 ok、`/healthz` 为 ok」。
- **引擎真机探活**：基于 cratel-cms 的项目由引擎按原生入口 `./start.sh` 或 `cargo run` 启动、默认 `6502` 端口与 `/healthz` 探活，严禁覆盖框架原生结构。
- **对用户的话术**：只讲「网站做好了，地址是…，后台账号是…，改文字点这里」，不讲 TOML、区块、slug、二进制。
