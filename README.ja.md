<div align="center">

<img src="docs/assets/logo.png" alt="gemini-dock ロゴ" width="84" />

# gemini-dock

**エディタに依存しない純粋 Rust 製ネイティブ AI サイドバー — JetBrains、Neovim、VS Code、Unity、ターミナルの横に Electron の重さゼロでぴったり寄り添います。**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![Pure Rust](https://img.shields.io/badge/Built%20with-Pure%20Rust-orange.svg)](#ソースからビルド)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-brightgreen.svg)](#プライバシーgoogle-利用規約および商標に関する免責事項)

</div>

---

## 動作プレビュー

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock デモ" width="880" />
</div>

<details open>
<summary><strong>標準搭載の 5 言語プレビュー</strong></summary>

| 日本語 | English | 한국어 | 简体中文 | Español |
| :---: | :---: | :---: | :---: | :---: |
| [日本語を見る](docs/screenshots/preview-ja.png) | [English を見る](docs/screenshots/preview-en.png) | [한국어 を見る](docs/screenshots/preview-ko.png) | [简体中文 を見る](docs/screenshots/preview-zh-CN.png) | [Español を見る](docs/screenshots/preview-es.png) |

![gemini-dock 日本語ワークスペース](docs/screenshots/preview-ja.png)

</details>

<details>
<summary><strong>ライトテーマ・コンパクトサイドバー・2カラム設定・アカウント接続画面を見る</strong></summary>

| ライトテーマ | コンパクト右サイドバー |
| :---: | :---: |
| <img src="docs/screenshots/preview-light.png" alt="ライトテーマ" width="440" /> | <img src="docs/screenshots/preview-sidebar.png" alt="コンパクト右サイドバー" width="260" /> |

| 2 カラム設定ダイアログ | アカウントとバックエンド設定 |
| :---: | :---: |
| <img src="docs/screenshots/preview-settings.png" alt="2カラム設定ダイアログ" width="440" /> | <img src="docs/screenshots/preview-login.png" alt="アカウントとバックエンド設定" width="440" /> |

</details>

---

## なぜ `gemini-dock` なのか？

多くのデスクトップ AI アプリはチャット欄のためだけにブラウザエンジン全体を同梱し、メモリを大きく消費したり特定の IDE に固定されたりします。**`gemini-dock`** は純粋なネイティブ Rust で構築された単一のポータブル実行ファイルで、**あらゆるエディタやターミナルの横**に軽快にドッキングでき、ワンクリックの**ライト／ダークテーマ**と完全ローカルのプライバシーを備えています。

| 比較項目 | `gemini-dock` | 通常のターミナル CLI | ブラウザ版 Gemini | Electron / IDE 専用サイドバー |
| :--- | :--- | :--- | :--- | :--- |
| **サイズとメモリ** | 約 11 MB の単一ポータブルバイナリ＆軽量ネイティブメモリ | 軽量だがターミナル限定 | ブラウザタブの負荷あり | 重い同梱ブラウザ＆高いメモリ消費 |
| **対応エディタ** | JetBrains、Neovim、VS Code、Unity、ターミナルなど自由 | ターミナルのみ | 別ブラウザへ頻繁に切替 | 単一 IDE に固定 |
| **画像＆エラースナップ** | `Ctrl+V` スクショ貼付＆`Ctrl+Shift+E` 1秒エラー+diff 添付 | テキスト中心 | 手動アップロード＆コピペ | プラグイン依存 |
| **コードカード＆引き継ぎ** | シンタックス色分けカード、ワンクリック Copy＆**Copy Handoff** | 素のテキスト出力 | ワークスペース文脈なし | エディタ内に限定 |
| **安全性＆取り消し** | 送信前シークレットガード＋差分表示＋**ワンクリック Undo** | 手動確認 | キー誤送信リスク・Undo なし | ツールによる |
| **レート制限対策** | 自動フォールバック（`Gemini Pro` → `Flash` → `agy` → ローカル AI） | 手動リトライ | 手動モデル切替 | 単一プロバイダが多い |
| **プライバシー＆検索** | 100% ローカル検索（`Ctrl+K`）、テレメトリ完全ゼロ | 設定次第 | クラウド履歴中心 | テレメトリを含む場合あり |

---

## 主な特長

- **2 カラム設定＆落ち着いたライト／ダークテーマ**: 整理された **2 カラム設定ダイアログ** で言語、ライト／ダークテーマ、ショートカット、許可フォルダ、アカウントとバックエンドを一括管理。見やすいシンタックス色分けコードカードとワンクリック **Copy** を備えています。
- **アプリ内サイレント CLI インストール・任意 `GEMINI_API_KEY`＆3 バックエンド**: 手動で PATH を探す手間なく公式 **Gemini CLI（`gemini`）** を自動検出し、**アプリ内サイレントインストール**、公式 OAuth サインイン、または任意のローカル保存 `GEMINI_API_KEY` に対応。**Antigravity CLI（`agy`）** や **ローカル OpenAI 互換 AI**（Ollama、LM Studio、llama.cpp）の接続テストと自動フォールバックも備えています。
- **ネイティブフォルダ選択＆複数ドライブ対応の許可フォルダ**: OS 標準のフォルダ選択ダイアログから作業フォルダや複数ドライブ（`C:` / `D:` / `E:` など）にまたがる許可フォルダ（Allowed Folders）を安全に追加できます。
- **組み込みスラッシュワークフロー＆コンテキスト機能**: `/` から `/swarm`（タスク規模に応じた動的並列分割）、`/boost`（深層思考モード）、`/plan`（段階的な設計計画）、`/grill-me`（対話型デザインインタビュー）、`/review`（自動差分レビュー）、`/fix`（エラー＋差分診断）、`/compact`（コンテキスト圧縮）を起動できます。
- **オプトイン型エージェント自動編集（Auto-Edit）＆シークレットガード**: 既定は安全な **読み取り／提案** モード。**Auto-Edit** をオンにすると、自動 Git チェックポイント＋差分プレビュー＋**ワンクリック Undo** 付きで公式 Gemini CLI にローカルファイルを直接編集させられます。送信前シークレットガードが本文や添付ファイル内の API キー誤送信も 1 クリックで防ぎます。
- **スマートな `@` 文脈、`Ctrl+V` スクショ＆`Ctrl+K` ローカル検索**: `@` でファイル・スキル・`@clipboard`・`@git_diff`・`@recent_errors` を添付、`Ctrl+V` でスクリーンショットを直接貼り付け、`Ctrl+Shift+E` で 1 秒エラースナップ。`Ctrl+K` で過去の履歴とプロジェクトファイルをローカル横断検索できます。
- **作業・ゲームを妨げない設計＋5 言語対応**: バックグラウンド実行がフォーカスを奪わず、フルスクリーンゲームや動画再生時は「常に最前面」が自動で譲ります。**日本語・English・한국어・简体中文・Español** に標準対応しています。

---

## Antigravity・Claude Code との連携

**Antigravity** や **Claude Code** をすでにお使いなら、二重設定なしでそのまま組み合わせて活用できます：

1. **プロジェクトルール（`AGENTS.md` / `GEMINI.md` / `CLAUDE.md`）・スキル＆MCP 自動検出**: プロジェクト指示ファイル（`AGENTS.md`、`GEMINI.md`、`CLAUDE.md`）や既存の Gemini / Antigravity / Claude Code スキル（`SKILL.md`）、読み取り専用 MCP 設定を自動検出し、`@` および `/` 補完にソースバッジ付きで表示します。
2. **ワンクリック構造化ハンドオフ（`Copy Handoff`）**: すべての回答と差分に **Copy Handoff** ボタンを用意。**Antigravity、Claude Code、Cursor、GitHub PR** にそのまま貼り付けられる整理済み Markdown コンテキストを 1 クリックでコピーできます。
3. **ヘッドレス CLI＆ドロップイン連携スキル**: Antigravity や Claude Code から `gemini-dock` を直接呼び出し、シークレットガード＋自動フォールバック付きのセカンドオピニオンやローカル履歴検索を行えます：
   ```bash
   gemini-dock ask "この Rust のエラー処理にエッジケースがないか確認して"
   gemini-dock search "rate limit fallback"
   ```
   規約準拠のドロップインスキルをエージェントのスキルフォルダにコピーしてご利用ください：
   - **Antigravity 用**: [`integrations/antigravity-skill/SKILL.md`](integrations/antigravity-skill/SKILL.md)
   - **Claude Code 用**: [`integrations/claude-skill/SKILL.md`](integrations/claude-skill/SKILL.md)

---

## クイックスタート（3 ステップ）

1. **インストール（SHA256 自動検証 1 行コマンドまたはポータブル版）**:
   - **Windows（PowerShell・管理者権限不要 — スタートメニュー＆デスクトップショートカットを自動作成）**:
     ```powershell
     irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
     ```
     *（任意：デスクトップショートカットを省くには事前に `$env:GEMINI_DOCK_NO_DESKTOP_SHORTCUT = "1"` を設定してください。インストーラーは `SHA256SUMS.txt` を検証し、欠落や不一致時は安全に停止します。）*
     > **Windows SmartScreen に関するご案内**: リリース版実行ファイルは GitHub Actions 上で直接ビルドされた未署名のオープンソースバイナリのため、初回起動時に SmartScreen の警告が表示されることがあります。`SHA256SUMS.txt` でハッシュを検証したうえで **詳細情報 → 実行** をクリックしてください。
   - **Linux（x86_64 — `.desktop` ランチャーを自動作成）**:
     ```bash
     curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     ```
   - **またはポータブル版ダウンロード**: [最新リリース](https://github.com/ihwiyun/gemini-dock/releases/latest)から **`gemini-dock-windows-x86_64.exe`** または **`gemini-dock-linux-x86_64`**（`SHA256SUMS.txt` 付き）を入手します。
2. **起動＆接続（2 カラム設定）**: スタートメニュー／デスクトップ（または端末から `gemini-dock`）で起動し、**設定 → アカウントとバックエンド** を開きます：
   - **Google Gemini（推奨）**: 未導入ならアプリ内からサイレントインストールし、公式 OAuth でサインインするか、任意で `GEMINI_API_KEY` を入力できます（ローカルのユーザー専用 `settings.conf` のみに保存）。
   - **Antigravity CLI（`agy`）**: インストール済みなら自動検出され、**接続テスト**ですぐ確認できます。
   - **ローカル AI**: ローカルサーバー URL（例：Ollama `http://127.0.0.1:11434/v1`、LM Studio `http://127.0.0.1:1234/v1`）を入力して **接続テスト** を押します。
3. **いつでも呼び出し**: **`Alt + Space`** を押すだけで、作業中の画面の横にいつでも表示／非表示を切り替えられます。
   > *Linux Wayland についての注記*: `Alt + Space` グローバルショートカットはコンポジタの対応状況に依存します。Wayland 環境で制限される場合は、デスクトップ環境のショートカットから `gemini-dock` を起動・フォーカスするよう割り当ててください。

### ソースからビルド

安定版の [Rust ツールチェーン](https://rustup.rs/)が必要です：

```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

Linux では事前に GTK/Wayland/X11 開発パッケージをインストールしてください（正確な `apt` パッケージ一覧は [`.github/workflows/ci.yml`](.github/workflows/ci.yml) を参照）。

### アンインストール

- **Windows（PowerShell）** *（先に `gemini-dock` を終了してください）*:
  ```powershell
  $dir = Join-Path $env:LOCALAPPDATA "gemini-dock"
  Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Programs")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Desktop")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue
  $p = ([Environment]::GetEnvironmentVariable("Path","User") -split ';' | Where-Object { $_ -and $_.TrimEnd('\') -ne $dir }) -join ';'
  [Environment]::SetEnvironmentVariable("Path", $p, "User")
  ```
- **Linux**:
  ```bash
  rm -rf ~/.local/bin/gemini-dock ~/.local/share/applications/gemini-dock.desktop ~/.local/share/icons/hicolor/256x256/apps/gemini-dock.png ~/.config/gemini-dock ~/.local/share/gemini-dock
  ```

---

## 便利なショートカット

| ショートカット | 動作 |
| :--- | :--- |
| **`Alt + Space`** | どこからでも `gemini-dock` を表示／非表示 *（設定で変更可能・Linux Wayland ではコンポジタ依存）* |
| **`@`** | プロジェクトファイル、スキル、`@clipboard`、`@git_diff`、`@recent_errors` を添付 |
| **`/`** | 組み込みワークフロー（`/swarm`、`/boost`、`/plan`、`/grill-me`、`/review`、`/fix`、`/compact`）、コマンド（`/find`、`/undo`、`/model`、`/lang`、`/clear`）＆スキル実行 |
| **`Ctrl + K`** | 過去のチャット履歴とローカルファイルを瞬時に検索 |
| **`Ctrl + V`** | クリップボードのスクリーンショットを直接貼り付け |
| **`Ctrl + Shift + E`** | 1 秒エラースナップ（クリップボードのエラー＋現在の `git diff` を添付） |
| **`Esc`** | 実行中のタスクを即座に停止、または開いているパネルを閉じる |

---

## プライバシー、Google 利用規約および商標に関する免責事項

- **非公式プロジェクトおよび商標表記**: **本プロジェクトは非公式のオープンソースプロジェクトであり、Google LLC との提携、推奨、またはスポンサー関係はありません。Gemini は Google LLC の商標です。**（Unofficial open-source project; not affiliated with, endorsed by, or sponsored by Google LLC. Gemini is a trademark of Google LLC.）その他の製品名・ブランド名は各権利所有者に帰属し、相互運用性の説明目的のみで記載しています。
- **100% ローカル＆テレメトリゼロ**: `gemini-dock` は利用状況の追跡や外部送信を一切行わず、すべての会話履歴と検索インデックスをローカル端末内に保存します。
- **公式 CLI のみ使用＆透明なローカルキー管理**: 非公式な OAuth トークン抽出、非公開 API のリバースエンジニアリング、IDE フッキングは**一切**含まれていません。Google OAuth 認証はユーザー導入済みの公式 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` CLI 内のみで完結し、任意で入力された `GEMINI_API_KEY`（またはローカル AI キー）はユーザー専用のローカル `settings.conf`（Unix は `0600`）にのみ保存され、環境変数経由でのみ公式 CLI に渡されます。
  > *注記: 2026年12月7日時点の Google 利用規約に準拠するよう設計されています。第三者の規約は予告なく変更される可能性があるため、恒久的な準拠は保証できず、最新規約の確認はユーザーご自身の責任となります。*

---

## ライセンス

**GNU General Public License v3.0 (GPL-3.0)** で公開されています。詳細は [LICENSE](LICENSE) およびサードパーティ表記（[NOTICE](NOTICE)）をご覧ください。

<div align="center">

### ⭐ 軽快で洗練されたネイティブ AI サイドバーを気に入ったら、ぜひ Star をお願いします！

</div>
