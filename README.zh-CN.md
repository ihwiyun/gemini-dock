<div align="center">

![gemini-dock Banner](docs/assets/banner.svg)

# gemini-dock

**超轻量级原生 Rust 超窄边框 AI 侧边栏 — 支持官方 `@google/gemini-cli` 与本地 OpenAI 兼容 API**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-条款合规与提示词注入防护)

</div>

---

## 界面预览

| 超窄边框侧边栏与安全闸门 | 拖拽上下文与 `/SKILL.md` | 并行 Swarm（最多 4 个 Worker） |
| :---: | :---: | :---: |
| ![Sidebar](docs/assets/sidebar.svg) | ![Drag and Drop](docs/assets/drag_drop.svg) | ![Swarm](docs/assets/swarm.svg) |

---

## 为什么选择 `gemini-dock`？

基于 Electron 的 AI IDE 和桌面客户端在空闲时往往占用 1.5–4 GB 内存并持续唤醒 GPU。`gemini-dock` 采用原生 Rust（`eframe`/`egui`）构建，具备超窄边框暗色主题（支持一键无边框模式）与严格事件驱动渲染。

| 对比项 | Electron AI IDE / 客户端 | `gemini-dock`（原生 Rust） |
| :--- | :--- | :--- |
| **空闲内存** | 1.5 – 4.0 GB | **~20 – 40 MB** |
| **空闲 GPU / CPU** | 合成器持续占用 | **空闲 0%**（事件驱动重绘 + 2 秒状态栏采样） |
| **窗口设计** | 较厚边框与多余装饰 | **超窄边框暗色主题** + 一键无边框切换 |
| **进程隔离** | 子进程树难以回收 | **Windows Job Object / Linux `setpgid` + `rlimit`**（`<1 ms` 彻底终止） |
| **并行能力** | 单线程对话 | **最多 4 个并行 Swarm Worker** + 按文件异步写锁 |
| **遥测隐私** | 常默认开启统计 | **0 行遥测代码** — 100% 本地存储 |
| **开源协议** | 商业 / 混合 | **GPL-3.0** |

---

## 快速开始

### 方式一：直接下载 `.exe`（无需安装 Rust）
1. 前往 [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest) 下载 **`gemini-dock-windows-x86_64.exe`**（或 Linux `x86_64` 二进制）。
2. 如尚未安装官方 CLI，执行 `npm install -g @google/gemini-cli` 并运行 `gemini` 登录一次。
3. 双击运行，随时按 **`Alt + Space`** 呼出或隐藏右侧栏。

### 方式二：从源码编译
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
```

---

## Google 条款合规与提示词注入防护

- **遵循 Google 服务条款设计（审查日期：2026 年 12 月 7 日）**：本项目**不包含任何**非官方 OAuth Token 提取、私有 API 逆向或 IDE 钩子代码，仅调用官方开源 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli)（Apache-2.0）或用户自建的本地 OpenAI 兼容接口。
  > **免责声明**：本项目基于 **2026 年 12 月 7 日**时的 Google 服务条款与政策进行合规设计，但第三方政策可能随时变更，因此**无法绝对或永久保证**未来完全合规；用户需自行确认并遵守最新适用条款。
- **零遥测**：不向外部发送任何分析或日志。
- **多层安全防护**：`canonicalize()` 路径越狱拦截、`<untrusted_data>` 物理边界标签、破坏性命令与读取不可信数据后的 Shell 命令均强制弹出 **UI 审批卡片（允许 / 拒绝）**。

---

## 开源协议

基于 **GNU General Public License v3.0 (GPL-3.0)** 许可 — 详见 [LICENSE](LICENSE)。

<div align="center">

### ⭐ 如果 `gemini-dock` 帮你省下了宝贵的内存，欢迎点一颗 Star！

</div>
