<div align="center">

<img src="docs/assets/logo.png" alt="gemini-dock 标志" width="84" />

# gemini-dock

**不绑定编辑器的纯 Rust 原生 AI 侧边栏 — 紧贴 JetBrains、Neovim、VS Code、Unity 或任意终端运行，告别 Electron 臃肿。**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![Pure Rust](https://img.shields.io/badge/Built%20with-Pure%20Rust-orange.svg)](#从源码构建)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-brightgreen.svg)](#隐私google-条款与商标声明)

</div>

---

## 效果演示

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock 演示" width="880" />
</div>

<details open>
<summary><strong>内置 5 种语言界面预览</strong></summary>

| 简体中文 | English | 한국어 | 日本語 | Español |
| :---: | :---: | :---: | :---: | :---: |
| [查看简体中文](docs/screenshots/preview-zh-CN.png) | [查看 English](docs/screenshots/preview-en.png) | [查看 한국어](docs/screenshots/preview-ko.png) | [查看 日本語](docs/screenshots/preview-ja.png) | [查看 Español](docs/screenshots/preview-es.png) |

![gemini-dock 简体中文工作区](docs/screenshots/preview-zh-CN.png)

</details>

<details>
<summary><strong>查看浅色主题、紧凑侧边栏、双栏设置与账号后端界面</strong></summary>

| 浅色主题 | 紧凑右侧边栏 |
| :---: | :---: |
| <img src="docs/screenshots/preview-light.png" alt="浅色主题界面" width="440" /> | <img src="docs/screenshots/preview-sidebar.png" alt="紧凑右侧边栏" width="260" /> |

| 双栏设置窗口 | 账号与后端配置 |
| :---: | :---: |
| <img src="docs/screenshots/preview-settings.png" alt="双栏设置窗口" width="440" /> | <img src="docs/screenshots/preview-login.png" alt="账号与后端配置" width="440" /> |

</details>

---

## 为什么选择 `gemini-dock`？

市面上许多桌面 AI 工具为了显示一个聊天窗口就塞入整个浏览器内核，或把你锁死在单一 IDE 中。**`gemini-dock`** 是纯原生 Rust 打造的单个便携可执行文件，可轻盈停靠在**任意编辑器或终端**旁，一键切换**浅色/深色主题**，并保持完全本地与隐私安全。

| 对比维度 | `gemini-dock` | 普通终端 CLI | 浏览器版 Gemini | Electron / 单一 IDE 侧边栏 |
| :--- | :--- | :--- | :--- | :--- |
| **体积与内存** | 约 11 MB 单一便携文件，原生轻量内存占用 | 轻量但仅限终端 | 浏览器标签页占用高 | 内置庞大浏览器内核，内存占用高 |
| **编辑器兼容** | JetBrains、Neovim、VS Code、Unity、终端通用 | 仅限终端窗口 | 需频繁切换浏览器窗口 | 绑定于单一编辑器 |
| **截图与报错快拍** | `Ctrl+V` 粘贴截图 & `Ctrl+Shift+E` 1秒附带报错+diff | 仅文本交互 | 手动上传与复制粘贴 | 视插件而定 |
| **代码卡片与交接** | 语法高亮代码卡片、一键复制 & **一键交接摘要** | 纯文本输出 | 缺乏工作区上下文 | 局限于当前编辑器 |
| **安全与撤销** | 发送前密钥卫士 + 可视化 Diff + **一键撤销** | 需人工排查 | 易误发密钥，无本地撤销 | 各工具不一 |
| **限流容错** | 自动回退（`Gemini Pro` → `Flash` → `agy` → 本地 AI） | 手动重试切换 | 手动切换模型 | 多为单一后端 |
| **隐私与检索** | 100% 本地历史搜索（`Ctrl+K`），零遥测 | 视配置而定 | 仅云端历史 | 常含遥测上报 |

---

## 核心亮点

- **双栏设置窗口与清爽浅/深色主题**：在清晰的**双栏设置窗口**中一站式管理语言、浅色/深色主题、快捷键、允许访问的文件夹以及账号与后端；内置高可读性语法高亮代码卡片与一键**复制**按钮。
- **应用内静默安装 Gemini CLI、可选 `GEMINI_API_KEY` 与 3 后端**：无需手动折腾 PATH，自动识别 Google 官方 **Gemini CLI（`gemini`）** 并支持**应用内静默安装**、官方 OAuth 登录或可选的本地 `GEMINI_API_KEY`；同时支持 **Antigravity CLI（`agy`）** 与任意**本地 OpenAI 兼容 AI**（Ollama、LM Studio、llama.cpp）实时连接测试和限流自动回退。
- **原生文件夹选择器与跨盘符允许文件夹**：通过系统原生文件夹选择框切换工作区，并自由添加跨盘符（如 `C:`、`D:`、`E:`）的额外允许文件夹（Allowed Folders）。
- **内置斜杠工作流与上下文指令**：输入 `/` 即可启动会话驱动工作流 —— `/swarm`（按任务规模动态拆分并行子任务）、`/boost`（深度思考模式）、`/plan`（分步方案规划）、`/grill-me`（交互式设计访谈）、`/review`（自动附带差异评审）、`/fix`（报错与差异定位修复）以及 `/compact`（上下文压缩）。
- **可选代理自动编辑（Auto-Edit）与密钥卫士**：默认处于安全的**只读 / 建议**模式；按需开启 **Auto-Edit** 即可让官方 Gemini CLI 直接编辑本地文件，并自动创建 Git 检查点、展示可视化 Diff 及**一键撤销（Undo）**。发送前密钥卫士会扫描正文与附件，一键脱敏误贴的 API 密钥或令牌。
- **智能 `@` 上下文、`Ctrl+V` 截图与 `Ctrl+K` 本地检索**：输入 `@` 附加项目文件、技能、`@clipboard`、`@git_diff` 或 `@recent_errors`；`Ctrl+V` 直接粘贴截图、`Ctrl+Shift+E` 1 秒附加报错与代码差异；`Ctrl+K` 毫秒级检索本地聊天记录与代码。
- **不抢焦点、兼容全屏 + 5 国语言**：后台命令不抢占窗口焦点，运行全屏游戏或视频时“窗口置顶”自动退让；内置 **简体中文、English、한국어、日本語、Español**。

---

## 与 Antigravity 和 Claude Code 无缝配合

如果你已经在使用 **Antigravity** 或 **Claude Code**，`gemini-dock` 可直接融入现有工作流，无需重复配置：

1. **零配置自动发现项目规范（`AGENTS.md` / `GEMINI.md` / `CLAUDE.md`）、技能与 MCP**：自动读取工作区规范文件（`AGENTS.md`、`GEMINI.md`、`CLAUDE.md`）、现有 Gemini/Antigravity/Claude Code 技能（`SKILL.md`）以及只读 MCP 配置，并在 `@` 和 `/` 补全中带来源标签呈现。
2. **一键结构化交接（`Copy Handoff`）**：每条回复和 Diff 都配有 **Copy Handoff** 按钮，一键复制整洁的 Markdown 上下文块，直接粘贴到 **Antigravity、Claude Code、Cursor 或 GitHub PR**。
3. **无头伴侣 CLI 与即用型代理技能**：让 Antigravity 或 Claude Code 在终端直接调用 `gemini-dock` 获取第二意见（自带密钥卫士和限流自动回退）或检索本地历史：
   ```bash
   gemini-dock ask "检查这段 Rust 错误处理是否存在边界漏洞"
   gemini-dock search "rate limit fallback"
   ```
   将合规即用技能复制到对应代理的技能目录即可：
   - **Antigravity**：[`integrations/antigravity-skill/SKILL.md`](integrations/antigravity-skill/SKILL.md)
   - **Claude Code**：[`integrations/claude-skill/SKILL.md`](integrations/claude-skill/SKILL.md)

---

## 3 步快速上手

1. **安装（SHA256 严格校验一行命令或便携版下载）**：
   - **Windows（PowerShell，无需管理员权限 — 自动创建开始菜单与桌面快捷方式）**：
     ```powershell
     irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
     ```
     *（可选：若不想创建桌面快捷方式，提前设置 `$env:GEMINI_DOCK_NO_DESKTOP_SHORTCUT = "1"`。安装脚本会自动校验 `SHA256SUMS.txt`，校验文件缺失或不匹配时将安全中止安装。）*
     > **Windows SmartScreen 提示**：发布版可执行文件是由 GitHub Actions 直接构建的未签名开源二进制，首次运行时 Windows SmartScreen 可能会弹出提示。请使用 `SHA256SUMS.txt` 核对哈希后，点击 **更多信息 → 仍要运行**。
   - **Linux（x86_64 — 自动创建 `.desktop` 启动入口）**：
     ```bash
     curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     ```
   - **或下载便携单文件**：从 [最新发布页](https://github.com/ihwiyun/gemini-dock/releases/latest)获取 **`gemini-dock-windows-x86_64.exe`** 或 **`gemini-dock-linux-x86_64`**（附带 `SHA256SUMS.txt` 校验文件）。
2. **启动并连接（双栏设置）**：通过开始菜单/桌面快捷方式（或终端运行 `gemini-dock`）启动，打开 **设置 → 账号与后端**：
   - **Google Gemini（推荐）**：未安装时可在应用内静默安装官方 Gemini CLI，再通过官方 OAuth 登录，或按需输入 `GEMINI_API_KEY`（仅保存在本机当前用户专属 `settings.conf` 中）。
   - **Antigravity CLI（`agy`）**：若已安装将自动识别，点击**测试连接**即可验证。
   - **本地 AI**：填写本地服务地址（如 Ollama `http://127.0.0.1:11434/v1` 或 LM Studio `http://127.0.0.1:1234/v1`）并点击**测试连接**。
3. **随时呼出**：在任意窗口按 **`Alt + Space`** 即可呼出或收起 `gemini-dock`。
   > *Linux Wayland 说明*：`Alt + Space` 全局快捷键取决于合成器支持；若 Wayland 合成器限制全局热键，可在桌面环境快捷键中绑定启动或聚焦 `gemini-dock`。

### 从源码构建

需要稳定版 [Rust 工具链](https://rustup.rs/)：

```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

Linux 用户请先安装 GTK/Wayland/X11 开发依赖（完整 `apt` 包列表见 [`.github/workflows/ci.yml`](.github/workflows/ci.yml)）。

### 卸载

- **Windows（PowerShell）** *（请先关闭正在运行的 `gemini-dock`）*：
  ```powershell
  $dir = Join-Path $env:LOCALAPPDATA "gemini-dock"
  Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Programs")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Desktop")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue
  $p = ([Environment]::GetEnvironmentVariable("Path","User") -split ';' | Where-Object { $_ -and $_.TrimEnd('\') -ne $dir }) -join ';'
  [Environment]::SetEnvironmentVariable("Path", $p, "User")
  ```
- **Linux**：
  ```bash
  rm -rf ~/.local/bin/gemini-dock ~/.local/share/applications/gemini-dock.desktop ~/.local/share/icons/hicolor/256x256/apps/gemini-dock.png ~/.config/gemini-dock ~/.local/share/gemini-dock
  ```

---

## 常用快捷键

| 快捷键 | 功能说明 |
| :--- | :--- |
| **`Alt + Space`** | 全局呼出或隐藏 `gemini-dock` *（可在设置中自定义；Linux Wayland 取决于合成器支持）* |
| **`@`** | 附加工作区文件、技能、`@clipboard`、`@git_diff` 或 `@recent_errors` |
| **`/`** | 内置工作流（`/swarm`、`/boost`、`/plan`、`/grill-me`、`/review`、`/fix`、`/compact`）、快捷命令（`/find`、`/undo`、`/model`、`/lang`、`/clear`）与已发现技能 |
| **`Ctrl + K`** | 即时搜索历史聊天记录与本地项目文件 |
| **`Ctrl + V`** | 直接粘贴剪贴板截图 |
| **`Ctrl + Shift + E`** | 1 秒报错快拍（自动附加剪贴板报错与当前 `git diff`） |
| **`Esc`** | 立即中止运行中的任务或关闭当前面板 |

---

## 隐私、Google 条款与商标声明

- **非官方项目与商标声明**：**本项目为非官方开源项目，未与 Google LLC 存在任何关联、认可或赞助关系。Gemini 是 Google LLC 的商标。**（Unofficial open-source project; not affiliated with, endorsed by, or sponsored by Google LLC. Gemini is a trademark of Google LLC.）其余所有产品名称和商标均归各自所有者所有，仅用于说明互操作性。
- **100% 本地运行、零遥测**：`gemini-dock` 不追踪使用数据、不向外部回传任何信息，所有对话记录与搜索索引均仅保存在用户本机。
- **仅调用官方 CLI 与透明本地密钥**：`gemini-dock` **完全不包含**非官方 OAuth 令牌提取、私有 API 逆向工程或 IDE 注入逻辑。Google OAuth 登录完全在用户自行安装的官方 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` CLI 内部完成；若用户可选填入了 `GEMINI_API_KEY`（或本地 AI 密钥），仅保存在当前用户专属的本地 `settings.conf`（Unix 权限 `0600`）中，并仅通过环境变量传递给官方 CLI。
  > *提示：本项目依据 2026 年 12 月 7 日审查的 Google 服务条款设计。由于第三方政策可能随时变动，无法保证永久适用，请用户自行关注并遵守最新条款。*

---

## 许可证

基于 **GNU General Public License v3.0 (GPL-3.0)** 发布 — 详情请参阅 [LICENSE](LICENSE) 及开源组件与商标声明 [NOTICE](NOTICE)。

<div align="center">

### ⭐ 喜欢这款轻快简洁的原生 AI 侧边栏？欢迎点亮 Star！

</div>
