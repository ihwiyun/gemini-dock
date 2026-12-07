<div align="center">

# gemini-dock

**面向 Windows 与 Linux 的超轻量纯 Rust 桌面 AI 侧边栏**  
单一可执行文件，无需臃肿的浏览器内核。原生支持 Google 官方 Gemini CLI、Antigravity CLI 以及本地 AI 服务。

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-2ea44f.svg)](#隐私保护与条款合规)

</div>

---

## 动态演示

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock 演示" width="880" />
</div>

<details>
<summary>查看简体中文完整界面截图</summary>

![gemini-dock 简体中文界面](docs/screenshots/preview-zh-CN.png)

</details>

---

## 为什么选择 `gemini-dock`？

- **轻巧极速，单文件即开即用**：不捆绑 Electron 或浏览器内核，双击即可使用并轻松停靠在屏幕一侧。
- **三端切换与限额自动回退**：一键切换 **Gemini CLI (`gemini`)**、**Antigravity CLI (`agy`)** 与**本地 OpenAI 兼容服务**（Ollama、llama.cpp 等）；触发限速或超时时自动切换备用通道。
- **高效的 `@` / `/` 输入体验**：输入 `@` 快速引用项目文件、`SKILL.md` 技能、剪贴板或 `git diff`；支持 `Ctrl+V` 直接粘贴截图与文件拖放。
- **贴心的安全防护**：发送前自动检测是否误粘 API 密钥或令牌，一键脱敏后再发；文件改动自带单行说明、Diff 预览与**一键撤销**。
- **本地永久保存与毫秒级搜索 (`Ctrl+K`)**：所有对话自动存于本地，随时与项目源码一起快速检索。
- **不打扰工作与游戏**：后台命令不抢占焦点；全屏游戏或看视频时自动让出置顶状态。
- **开箱即用的 5 国语言**：自动匹配系统语言（**简体中文、English、한국어、日本語、Español**），随时可用 `/lang` 切换。

---

## 3 步快速开始

1. **下载程序**：前往 [最新发布页](https://github.com/ihwiyun/gemini-dock/releases/latest) 下载 **`gemini-dock-windows-x86_64.exe`**（或 Linux 版本）。
2. **连接 AI 后端**：
   - **使用 Google Gemini（推荐）**：安装官方 CLI 并登录一次：
     ```bash
     npm install -g @google/gemini-cli
     gemini
     ```
   - **或使用本地 AI**：打开左下角设置 (`*`) 填入本地服务地址（如 `http://127.0.0.1:8080`）。
3. **开始使用**：双击运行，随时按 **`Alt + Space`** 呼出或隐藏窗口。

---

## 常用快捷键

| 快捷键 | 功能 |
| :--- | :--- |
| **`Alt + Space`** | 全局呼出 / 隐藏 *(可在设置中修改)* |
| **`@`** | 自动补全项目文件、`SKILL.md`、`@clipboard`、`@git_diff` |
| **`/`** | 快捷命令：`/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | 一键搜索历史对话与本地代码 |
| **`Ctrl + V`** | 直接粘贴剪贴板截图 |
| **`Ctrl + Shift + E`** | 1 秒错误快照（自动附加剪贴板报错与当前 `git diff`） |
| **`Esc`** | 立即中止正在运行的任务 |

---

## 隐私保护与条款合规

- **纯本地运行 · 零遥测**：不收集任何数据，所有记录仅保留在您的电脑上。
- **仅调用官方 CLI（2026 年 12 月 7 日核查）**：不包含任何非官方令牌提取或逆向代码，仅调用官方开源 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` 或您自己的本地 AI 服务。*（外部服务条款可能随时变动，请用户自行确认最新政策。）*
- **开源协议**：[GNU General Public License v3.0 (GPL-3.0)](LICENSE)
