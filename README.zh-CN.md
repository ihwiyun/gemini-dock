<div align="center">

# gemini-dock

**超轻量纯 Rust (`egui 0.29`) AI 桌面工作站与右侧停靠栏 — 单一可执行文件、无边框 `#0B0E14` 暗色界面、三层后端 (`gemini` / `agy` / 本地 LLM)、发送前密钥拦截、SQLite FTS5 极速搜索、5 国语言原生支持。**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-条款合规与安全设计)

</div>

---

## 动态功能演示 (`v0.4.0`)

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock v0.4.0 演示" width="900" />
</div>

### 简体中文界面预览 (`preview-zh-CN.png`)
![gemini-dock 简体中文预览](docs/screenshots/preview-zh-CN.png)

> 直接从 `egui 0.29` 帧缓冲独立截取（零桌面背景暴露，零 `□` 缺字）。

---

## 核心快捷键与命令

| 快捷键 / 命令 | 功能说明 |
| :--- | :--- |
| **`Alt + Space`** *(可自定义)* | 全局唤出/隐藏（支持右侧 390px 停靠与全屏游戏/视频自动让出置顶） |
| **`@`** | 自动补全工作区文件、`SKILL.md`、`@clipboard`、`@git_diff`、`@recent_errors` |
| **`/`** | 斜杠命令：`/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | 毫秒级全局搜索：历史对话 (SQLite FTS5) + 本地工作区代码 |
| **`Ctrl + V`** | 粘贴剪贴板截图为缩略图芯片，直接多模态发送 |
| **`Ctrl + Shift + E`** | 1 秒错误快照（自动打包剪贴板报错 + `git diff --stat`） |
| **`Esc`** | 0.1 秒立即停止（`TerminateJobObject` / `killpg` 瞬间终止子进程树） |

- **三层后端与配额自动切换**: 支持 `Gemini CLI (gemini)`、`Antigravity (agy)` 与本地 OpenAI 兼容 API，遇到 429/超时可自动按序回退。
- **发送前敏感密钥拦截**: 自动识别 `AIza` / `ghp_` / `github_pat_` / `sk-` / `xoxb-` 并提供**一键脱敏并发送**。

---

## 快速开始

1. 前往 [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest) 下载 **`gemini-dock-windows-x86_64.exe`**。
2. 安装官方 CLI (`npm install -g @google/gemini-cli`) 或配置本地 OpenAI 服务后双击运行。

---

## Google 条款合规与安全设计

- **截至 2026 年 12 月 7 日**严格按照 Google 服务条款设计（不含任何非官方 OAuth 提取、私有 API 逆向或 IDE 注入代码）。外部政策可能随时变更，无法保证永久绝对合规，请用户自行核对最新条款。
- **开源协议**: GNU General Public License v3.0 ([LICENSE](LICENSE)) · 零遥测。
