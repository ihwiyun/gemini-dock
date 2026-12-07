<div align="center">

# gemini-dock

**Windows・Linux 向けの超軽量・純粋 Rust 製 AI デスクトップサイドバー**  
重いブラウザエンジンを使わず単一ファイルで瞬時に起動。公式 Gemini CLI・Antigravity CLI・ローカル AI サーバーにすべて対応します。

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-2ea44f.svg)](#プライバシーと利用規約の遵守)

</div>

---

## 動作デモ

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock デモ" width="880" />
</div>

<details>
<summary>日本語インターフェースのスクリーンショットを見る</summary>

![gemini-dock 日本語画面](docs/screenshots/preview-ja.png)

</details>

---

## 主な特徴

- **軽快な単一バイナリ**: Electron やブラウザを内蔵せず、ダウンロードしてすぐ起動します。
- **3つのバックエンド & 自動フォールバック**: **Gemini CLI (`gemini`)**・**Antigravity CLI (`agy`)**・**ローカル OpenAI 互換 AI**（Ollama 等）を 1 クリック切替。制限やタイムアウト時は自動で次へ切り替えます。
- **直感的な `@` / `/` 入力と画像貼付**: `@` でファイルや `SKILL.md`、`git diff` を添付し、`Ctrl+V` でスクリーンショットもそのまま送信できます。
- **安心の安全機能**: 送信前に API キーの混入を自動検出して 1 クリックでマスク。ファイル編集時は 1 行の変更理由、Diff 確認、**1 クリック復元**に対応します。
- **会話の自動保存 & 高速検索 (`Ctrl+K`)**: すべての会話をローカルに保存し、過去の履歴とプロジェクトコードをまとめて検索できます。
- **作業・ゲームの邪魔をしない設計**: バックグラウンド実行でフォーカスを奪わず、全画面ゲームや動画再生中は最前面表示を自動で譲ります。
- **5 言語ネイティブ対応**: OS の言語に合わせて **日本語・English・한국어・简体中文・Español** を自動選択します（`/lang` でいつでも切替可）。

---

## かんたん 3 ステップ導入

1. **ダウンロード**: [最新リリース](https://github.com/ihwiyun/gemini-dock/releases/latest)から **`gemini-dock-windows-x86_64.exe`**（または Linux 版）を取得します。
2. **AI バックエンドを準備**:
   - **Google Gemini**: 公式 CLI をインストールしてログインします。
     ```bash
     npm install -g @google/gemini-cli
     gemini
     ```
   - **ローカル AI**: 設定 (`*`) からローカルサーバー URL（例: `http://127.0.0.1:8080`）を入力します。
3. **起動**: 実行ファイルをダブルクリックし、いつでも **`Alt + Space`** で開閉できます。

---

## よく使うショートカット

| ショートカット | 動作 |
| :--- | :--- |
| **`Alt + Space`** | どこからでも表示 / 非表示 *(設定で変更可)* |
| **`@`** | ファイル、`SKILL.md`、`@clipboard`、`@git_diff` を補完添付 |
| **`/`** | `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | 過去の会話とローカルコードを一括検索 |
| **`Ctrl + V`** | クリップボードの画像を直接添付 |
| **`Ctrl + Shift + E`** | 1 秒エラースナップ（エラーログ + `git diff` を自動添付） |
| **`Esc`** | 実行中の処理を即座に停止 |

---

## プライバシーと利用規約の遵守

- **完全ローカル・テレメトリゼロ**: 外部へのデータ送信は一切行いません。
- **公式 CLI のみ利用（2026 年 12 月 7 日確認）**: 非公式なトークン抽出やリバースエンジニアリングは一切含まず、公式オープンソースの [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` またはローカル AI サーバーのみを使用します。*（外部ポリシーは予告なく変更される場合があるため、最新規約の確認は利用者の責任となります。）*
- **ライセンス**: [GNU General Public License v3.0 (GPL-3.0)](LICENSE)
