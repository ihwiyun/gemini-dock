<div align="center">

# gemini-dock

**超軽量・純粋 Rust (`egui 0.29`) AI デスクトップワークスペース — 単一実行ファイル、フレームレス `#0B0E14` ダーク UI、3段バックエンド (`gemini` / `agy` / ローカル LLM)、送信前シークレットガード、SQLite FTS5 検索、5言語対応。**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-利用規約準拠とセキュリティ)

</div>

---

## ライブデモ (`v0.4.0`)

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock v0.4.0 デモ" width="900" />
</div>

### 日本語 UI プレビュー (`preview-ja.png`)
![gemini-dock 日本語プレビュー](docs/screenshots/preview-ja.png)

> アプリのフレームバッファから直接キャプチャ（デスクトップ背景露出 0%、豆腐文字 `□` 0件）。

---

## 主な機能 & ショートカット

| ショートカット / コマンド | 機能 |
| :--- | :--- |
| **`Alt + Space`** *(設定で変更可)* | グローバル表示切替（右端 390px ドッキング・全画面自動譲歩対応） |
| **`@`** | ワークスペースファイル・`SKILL.md`・`@clipboard`・`@git_diff`・`@recent_errors` 補完 |
| **`/`** | `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | 過去の会話 (SQLite FTS5) ＋ ローカルコードの高速統合検索 |
| **`Ctrl + V`** | クリップボード画像をサムネイル添付してマルチモーダル送信 |
| **`Ctrl + Shift + E`** | 1秒エラースナップ（クリップボードログ + `git diff --stat` を自動添付） |
| **`Esc`** | 0.1秒即時停止 (`TerminateJobObject` / `killpg` で子プロセスツリーを完全終了) |

- **3段バックエンド & クォータ自動切替**: `Gemini CLI (gemini)` → `Flash` → `Antigravity (agy)` → `ローカル OpenAI API` を1クリック切替＆429/タイムアウト時自動フォールバック。
- **送信前シークレットガード**: `AIza` / `ghp_` / `github_pat_` / `sk-` / `xoxb-` を送信前に正規表現検出し、1クリックでマスク送信。

---

## クイックスタート

1. [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest) から **`gemini-dock-windows-x86_64.exe`** をダウンロード。
2. 公式 CLI (`npm install -g @google/gemini-cli`) またはローカル OpenAI サーバーを用意して実行。

---

## Google 利用規約準拠とセキュリティ

- **2026年12月7日時点**で Google 利用規約に準拠するよう設計されています（非公式 OAuth 抽出・非公開 API 解析・IDE フックは一切含みません）。外部ポリシーは予告なく変更される可能性があるため、永続的な準拠は保証されず、最新規約の確認は利用者の責任となります。
- **ライセンス**: GNU General Public License v3.0 ([LICENSE](LICENSE)) · テレメトリ 0 行。
