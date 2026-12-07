<div align="center">

# gemini-dock

**超轻量级原生 Rust AI 桌面工作台与右侧栏 — 深色/浅色双主题、Diff/终端/插件分栏、支持官方 `@google/gemini-cli` 与本地 OpenAI API**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-条款合规与提示词注入防护)

</div>

---

## Windows 11 实机界面预览 (`v0.2.0`)

![gemini-dock Desktop Preview](docs/assets/preview_desktop.png)

---

## 核心特性 (`v0.2.0`)

- **PC 桌面工作台 + 一键右侧停靠**：默认 `1040×740` 宽敞桌面窗口，一键切换 `480px` 右侧栏、`无边框模式` 与 `Alt+Space` 全局呼出。
- **深色 / 浅色双主题**：低饱和深炭灰与纯净工作室浅色主题，一键切换。
- **46px 侧边图标栏 + 分栏工作区**：内置并行 Swarm（最多 4 Worker）、`/SKILL.md` 加载器、右侧可折叠 `Diff（一键撤销）/ 终端 / 插件（VS Code、MCP、本地 OpenAI）`。
- **桌面级紧凑输入胶囊**：`+` 文件选择器、`/Skill`、模型下拉（`Gemini 2.5 Pro / Flash / Local API`）、`🎤` 语音输入、无边框圆角图片缩略图。

## 快速开始

1. 前往 [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest) 下载 **`gemini-dock-windows-x86_64.exe`**。
2. 安装官方 CLI：`npm install -g @google/gemini-cli` 并运行 `gemini` 完成登录。
3. 双击运行，随时按 **`Alt + Space`** 呼出。

## Google 条款合规与提示词注入防护

- 本项目基于 **2026 年 12 月 7 日** Google 服务条款设计，不包含任何非官方 OAuth Token 提取或私有 API 逆向代码，仅调用官方 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) 或本地 OpenAI 兼容接口。
  > **免责声明**：外部政策可能随时变更，无法绝对或永久保证未来完全合规，用户需自行确认最新条款。

## 开源协议

**GNU General Public License v3.0 (GPL-3.0)** — 详见 [LICENSE](LICENSE)。
