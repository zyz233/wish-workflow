# 截图验收工具（按需读）

> **什么时候读**：阶段 C 要逐页截图验收，且 Agent 自带的截图能力和系统浏览器都不可用时；或需要安装/配置 Obscura 时。普通情况用 Agent 自带能力截图即可，不用读这份。

**截图工具优先级**：

| 优先级 | 工具 | 说明 |
|---|---|---|
| 1 | **Agent 自带的浏览器 / 截图 / 操作能力** | 大多数 Agent 环境已内置（如内置 browser skill、playwright-cli），**优先直接用，无需安装** |
| 2 | 系统已装的浏览器 | Chrome / Edge / Firefox 无头模式，或 `~/.local/bin/obscura`（若已存在） |
| 3 | 请用户自己打开链接截图发你 | 以上都不可用时，这是最简单的方式 |

> **原则**：不要为了截图擅自安装软件。只有当上面都不可用、且你判断截图对验收确实必要时，**先询问用户**“需要我装一个轻量无头浏览器（Obscura，约 70MB）来做截图验收吗？”**用户同意后才安装**；不同意就走“请用户自己截图”。
>
> Obscura 只是可选兜底（Rust 单二进制、无 Node/Chrome 依赖）。若用户同意安装，按用户系统选包；下面只是 macOS Apple Silicon（M 系列）示例，其他系统去 `https://github.com/h4ckf0r0day/obscura/releases` 找对应包，别照抄：
> ```bash
> curl -fLO https://github.com/h4ckf0r0day/obscura/releases/latest/download/obscura-aarch64-macos.tar.gz
> tar xzf obscura-aarch64-macos.tar.gz
> mkdir -p ~/.local/bin && cp obscura obscura-worker ~/.local/bin/ && chmod +x ~/.local/bin/obscura*
> xattr -d com.apple.quarantine ~/.local/bin/obscura ~/.local/bin/obscura-worker 2>/dev/null || true
> ```
> **Obscura 正确用法（中文不乱码）**：
> ```bash
> # 一次性截图（简单但不带中文字体，仅适合英文页面）
> ~/.local/bin/obscura --allow-private-network fetch http://127.0.0.1:6502/你的页面路径 -s /tmp/shot.png
>
> # 中文页面：必须先起带字体的 MCP 服务，再调 browser_navigate + browser_screenshot
> ~/.local/bin/obscura mcp --font-dir /System/Library/Fonts --font-dir /Library/Fonts \
>   --allow-private-network --http --port 3000 &
> # 然后 POST http://127.0.0.1:3000/mcp 调 tools/call:
> #   browser_navigate {"url":"..."} → browser_screenshot {} （返回 base64 PNG）
> ```
> **关键坑**：`fetch -s` 不支持 `--font-dir`，直接截中文页面会得到方块字；必须走 `mcp --font-dir`。Linux 字体目录用 `/usr/share/fonts`；macOS 用上面两个目录。用完记得停掉 MCP 服务。
