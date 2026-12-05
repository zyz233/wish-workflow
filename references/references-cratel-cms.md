# Cratel CMS 框架适配器

> **本文件是 `wish-workflow` 的可选框架适配层。** 只有当 A.1.5 选型决策需要 `Cratel CMS`（网站渲染 / 带后台接口的通用数据服务）时才读取；**单机无接口项目全程不碰它**。

## 何时 / 如何导入

- **适用场景**：① 网站/官网/页面需要浏览器渲染；② 桌面/移动项目带后台接口（排行榜、账号、同步、后台管理），需要一个通用数据服务 + Admin 后台。
- **不适用场景**：单机项目（数据存本地）、纯前端静态页、用户指定其他后端方案。
- **导入方法**：据仓库地址克隆后读它的 `README.md`、`使用手册.md`、`docs/`；本文件只讲"怎么把它接进许愿流程"，框架细节以仓库内文档为准。若克隆失败（无权限 / 404），AI 用白话告知用户并改用公开方案，不反复重试。
- **不启动原则**：克隆/读文档 ≠ 启动。跟普通项目一样，要等用户确认开工、且确实用到它时才 `./start.sh`。

## 框架专属开发步骤（网站类）

### 步骤 1 — 拆解需求为区块（仅网站类走这里）

> ⚠️ 到这里先自检：你的项目是"网站/官网/页面"吗？不是就**回到 B.0 走 B.1**，不要继续往下套区块流程。

把用户的话（或图片里的版式）拆成若干**语义区块**，逐个处理：

- **默认区块（text / rich-text / image / video）**：**尽量不用**。仅当用户明确只要"一段纯文字说明"或"一张图"时，才用它们。而且用之前也要先想：换个更有设计的自建区块（如 `introCard`、`mediaShowcase`）是不是更好？**绝大多数情况答案是"是"**。
- **其余一切**：定义一个**组合区块**，从第九节配方库里挑，或照配方格式新写。组合区块的名字要有语义（如 `heroSplit`、`featureGrid`、`timeline`），不要叫 `block1`/`section2`。

例："顶部大标题 + 三个业务卡片 + 时间轴 + 客户评价 + 底部行动号召"
→ `hero` + `featureGrid` + `timeline` + `testimonial` + `cta`（**5 个自建区块，0 个默认区块**）

> 如果你最终的页面里默认区块占比很高（比如超过一半），说明你偷懒了，回去重做。

### 步骤 2 — 在 `content.toml` 定义组合区块

每个组合区块加一段（字段 = 模板里要用的变量，一一对应）。见第九节各配方的 TOML 段。

### 步骤 3 — 写模板 `templates/blocks/{slug}.html`

- 文件名 = 区块 slug（驼峰保持原样，如 `featureGrid.html`）
- 模板里用 `{{ block.字段名 }}` 取字段值
- 字段名必须与 `content.toml` 一致（严格模式，写错会报错）
- 见第九节各配方的 HTML 段

### 步骤 4 — 处理样式（关键坑，别漏）

`templates/style.css` 一旦存在，会**完全替换**框架内置 CSS（不是追加）。所以：

- **方案 A（推荐，最省事）**：不建 `style.css`，把组合区块的样式**直接内联写在模板里**（`<section style="...">`）。这样不动全局样式，零风险。
- **方案 B**：要统一配色/改全站风格时，建 `templates/style.css`，内容是"框架默认样式（从 `src/site.rs` 的 `STYLE` 常量复制）+ 追加的组合区块样式"的完整文件，并建 `templates/layout.html` 放 `{{ style }}` 插槽（见 `QUICKSTART.md` 6.3）。**只写几行新样式会导致整站裸奔**。

### 步骤 4.5 — 用户发图片时：先判断意图，再分流

**不要看到图片就默认"照着做"。** 先结合用户的话和图片内容判断意图，常见几类：

| 意图 | 典型说法 / 图片特征 | 怎么做 |
|---|---|---|
| **A. 设计稿 / 参考版式，要还原** | "照这个做" / "按这个风格改官网" / 整页设计图、竞品页面截图 | 走下面「还原流程」 |
| **B. 截屏提问（报错、后台界面、某段代码）** | "这个报错怎么回事" / "为什么后台没看到页面" / 错误提示、控制台截图 | **正常回答问题即可，不要改站点**。若问题涉及本框架，读对应文档后回答 |
| **C. 随手参考 / 素材图** | "我想要这种感觉" / "用这张图做头图" / 单张照片、图标、产品图 | 提取风格或上传素材；是否建成页面看用户是否明确要 |
| **D. 意图不明** | 只发图没说话，或一句话看不出要什么 | **简短问一句**确认，不要擅自大改站点 |

**还原流程（仅当意图 = A 时执行）**：

1. **自己看图分析**，输出你对图的理解：布局结构、视觉风格（配色/圆角/阴影/留白）、内容模块。
2. **把每个视觉模块映射为自建组合区块**。例如"左侧大图 + 右侧文案 + 按钮"→ 定义 `heroSplit`；重复卡片 → `featureGrid`。不要用多个默认区块堆。
3. **从图里提取配色和尺寸**写进内联样式；但要忠实于图，不要套框架默认紫色渐变。
4. **图里的图片素材**：
   - 用户给的**本地文件/可访问 URL**、且是要上网的真实素材：先上传媒体库（步骤 5），用 `/media/{doc_id}`。
   - 用户只是**发设计稿当参考**（不希望原图上网）：不要把设计稿原图贴上去；只复刻布局/配色，图片位用占位或让用户后续替换。
5. **判断标准**：交付页面与用户图**结构一致、配色接近、模块齐全**。做不到就继续改，不要拿"框架只有 4 个默认区块"当理由。

> 意图 B/C/D 时**不要套用上面的还原流程**，更不要因为发了图就改页面。图片只是沟通媒介时，把它当成上下文信息，而不是任务指令。

### 步骤 5 — 建页面并填入内容

用 API 创建/更新页面（Admin 后台也可手动）：

# 管理员凭据用启动时设置的 CMS_ADMIN_EMAIL / CMS_ADMIN_PASSWORD，不要用默认 admin/admin
```bash
TOKEN=$(curl -s -X POST http://127.0.0.1:6502/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"<admin-email>","password":"<admin-password>"}' \
  | python3 -c 'import sys,json;print(json.load(sys.stdin)["token"])')

curl -X POST http://127.0.0.1:6502/api/pages \
  -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
  -d '{"slug":"about","title":"关于我们","blocks":[
    {"blockType":"hero","title":"关于我们","subtitle":"...","ctaText":"联系我们","ctaUrl":"/site/contact"},
    {"blockType":"featureGrid","itemsJson":"[{\"title\":\"...\",\"desc\":\"...\",\"icon\":\"✦\"}]"}
  ]}'
```

> `itemsJson` / `stepsJson` 这类数组字段用 JSON 字符串存储，模板里用 `{{ block.itemsJson | json_parse }}` 转成对象再遍历（框架已注册 `json_parse` 过滤器）。

**图片素材上传**（用户给的图片文件要先入库才能用）：

```bash
# 上传后从返回的 JSON 里取 id，图片 URL = /media/{id}，缩略图 = /media/{id}?size=medium
curl -X POST http://127.0.0.1:6502/api/media/upload \
  -H "Authorization: Bearer $TOKEN" \
  -F "file=@/path/to/image.png"
# 返回的 id 填进自建区块的图片字段，例如 {"blockType":"mediaShowcase","imageUrl":"/media/01J..."}
```

> `safe_url()` 只允许 `/` 开头或 http(s) 的 URL，`/media/{id}` 可直接使用。

### 步骤 6 — 验证（每步都要过）

```bash
cargo test                                  # 83 测试必须全绿
./target/debug/cratel config check        # 模板变量名写错会在这里报
curl -s http://127.0.0.1:6502/site/about     # 页面 200 且内容正确
```

浏览器截图确认视觉，不只看 HTTP 200。

---

## 九、组合区块配方库（直接抄）

每个配方给出：`content.toml` 定义 + `templates/blocks/*.html` 模板（内联样式，零样式风险）。
AI 可按需改字段名、改配色、增减字段。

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
  {% if block.ctaText %}<a href="{{ block.ctaUrl | default('#') }}" style="display:inline-block;background:#fff;color:#4f46e5;padding:12px 28px;border-radius:10px;font-weight:700">{{ block.ctaText }}</a>{% endif %}
</section>
```

### 配方 2：`featureGrid` — 特性/业务卡片网格

```toml
[[blocks]]
slug = "featureGrid"
label = "特性卡片网格"

[[blocks.fields]]
name = "itemsJson"
field_type = "textarea"
label = "卡片 JSON（数组：[{\"icon\":\"✦\",\"title\":\"...\",\"desc\":\"...\"}]）"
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
label = "节点 JSON（数组：[{\"year\":\"2020\",\"title\":\"...\",\"desc\":\"...\"}]）"
```

```html
<section style="max-width:860px;margin:0 auto;padding:56px 24px">
  {% set steps = block.stepsJson | json_parse %}
  <h2 style="font-size:30px;text-align:center;margin:0 0 40px">发展历程</h2>
  {% for step in steps %}
    <div style="border-left:3px solid #4f46e5;padding:0 0 28px 24px;margin-left:12px;position:relative">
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
  <a href="{{ block.buttonUrl | default('#') }}" style="display:inline-block;background:linear-gradient(135deg,#4f46e5,#7c3aed);color:#fff;padding:14px 32px;border-radius:10px;font-weight:700">{{ block.buttonText }}</a>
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
label = "Logo JSON（数组：[{\"name\":\"...\"}]）"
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

图文混排的高频版式。图片字段填 `/media/{id}`（上传后获得）；配色可按用户参考图调整。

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
      <img src="{{ safe_url(block.imageUrl | default('')) | safe }}" alt="{{ block.title | default('') }}" style="display:block;width:100%;height:auto">
    </div>
  </div>
  <div style="flex:1 1 420px;min-width:280px">
    <h2 style="font-size:34px;margin:0 0 20px;letter-spacing:-.5px">{{ block.title }}</h2>
    <p style="font-size:16px;line-height:1.9;color:#64748b;margin:0 0 28px">{{ block.desc }}</p>
    {% if block.buttonText %}<a href="{{ block.buttonUrl | default('#') }}" style="display:inline-block;background:#4f46e5;color:#fff;padding:14px 30px;border-radius:10px;font-weight:700">{{ block.buttonText }}</a>{% endif %}
  </div>
</section>
```

> 配色（`#4f46e5` 等）只是示例，**从用户图片里取色替换它**，这才是"按图许愿"的正确做法。

---


## 打包与部署（框架专属）

### 打包清单

- `cratel` 二进制 + `cms.toml` + `content.toml` + `templates/` + `static/`
- **排除**：`cms.db*`（数据单独迁移/备份）、`.env*`（密钥走环境变量）、`.cratel.pid`、`target/`、`node_modules/`

### 构建命令

```bash
cd <你的 cratel 项目路径>
cargo test && cargo build --release        # 前端有改动先 cd admin && npm run build
```

### 部署运行（默认本地电脑，不用买服务器）

1. 建运行目录（程序 + 数据 + 备份分开；本地任意目录，远程服务器可用 `/opt/cratel/{uploads,backups}`），把产物与配置放好（**远程才上传**）。
2. 设环境变量：`CMS_JWT_SECRET`、`CMS_ADMIN_PASSWORD`、`CMS_DB`、`CMS_SITE_URL`、`CMS_DB_READ_CONNS=2`。密钥走环境变量，不写进配置文件。
3. **必须配开机自启**：Linux 用 `systemd enable`、macOS 用 launchd、Windows 用任务计划程序/启动项，确保机器重启后网站自动运行；**只有 nohup 不算配好**。本地部署要提醒用户"关机或休眠网站就打不开"。
4. 反代：**默认由 AI 自动写一个最小 Pingora 代理并部署**（用户机器通常没有现成封装）。AI 写几十行 Rust 做"入口端口→上游固定转发"（参考 `wish-workflow` 仓库内 `references/pingora-proxy.md`：最小 `make_service!` 骨架 + 依赖说明），`cargo build --release` 出单二进制、配后台服务；**用户不用写任何代码**。配合 Cloudflare 隧道 = 免备案 + 自带 HTTPS + 高性能。**用户明确要求 nginx/Caddy 时以用户要求为先**（详见框架仓库 `docs/16-Pingora代理.md`）。
5. 三层验证：直连端口 → 代理端口 → 公网域名。

> 运行期**不需要 Node.js / nginx**，前端已编译进二进制。详见框架仓库 `docs/14-发布与外网部署流程.md`。若升级到云服务器：买之前提醒**香港/海外节点通常免备案、大陆节点要备案 10-20 天**，AI 不主动要求买。
