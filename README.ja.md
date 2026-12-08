<div align="center">

<img src="docs/assets/logo.png" alt="gemini-dock ロゴ" width="84" />

# gemini-dock

**エディタに依存しない純粋 Rust 製ネイティブ AI サイドバー — API キー・Node.js 不要で Gemini Web をすぐ使え、ダイレクト実行（API・ローカル AI・CLI）にも対応。どんなエディタの横にも Electron の重さゼロでぴったり寄り添います。**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![Pure Rust](https://img.shields.io/badge/Built%20with-Pure%20Rust-orange.svg)](#ソースからビルド)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)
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
<summary><strong>ライトテーマ・コンパクトサイドバー・2カラム設定・接続とサインイン画面を見る</strong></summary>

| ライトテーマ | コンパクト右サイドバー |
| :---: | :---: |
| <img src="docs/screenshots/preview-light.png" alt="ライトテーマ" width="440" /> | <img src="docs/screenshots/preview-sidebar.png" alt="コンパクト右サイドバー" width="260" /> |

| 2 カラム設定ダイアログ | 接続とサインイン設定 |
| :---: | :---: |
| <img src="docs/screenshots/preview-settings.png" alt="2カラム設定ダイアログ" width="440" /> | <img src="docs/screenshots/preview-login.png" alt="接続とサインイン設定" width="440" /> |

</details>

---

## なぜ `gemini-dock` なのか？

多くのデスクトップ AI アプリはチャット欄のためだけにブラウザエンジン全体を同梱し、メモリを大きく消費したり特定の IDE に固定されたりします。**`gemini-dock`** は純粋なネイティブ Rust で構築された単一のポータブル実行ファイルで、**あらゆるエディタやターミナルの横**に軽快にドッキングでき、ワンクリックの**ライト／ダークテーマ**と完全ローカルのプライバシーを備えています。

| 比較項目 | `gemini-dock` | 通常のターミナル CLI | ブラウザ版 Gemini | Electron / IDE 専用サイドバー |
| :--- | :--- | :--- | :--- | :--- |
| **API キー不要ですぐ開始** | **Gemini Web モードが標準で即動作**（API キー・Node.js 不要）＋ダイレクト API / ローカル AI / CLI | API キーまたは企業ログイン＆Node.js が必要 | Web ログインのみ（ローカルファイル・ルール・スキル未連携） | 専用アカウントまたは API キーが必要 |
| **サイズとメモリ** | 約 11 MB の単一ポータブルバイナリ＆軽量ネイティブメモリ | 軽量だがターミナル限定 | ブラウザタブの負荷あり | 重い同梱ブラウザ＆高いメモリ消費 |
| **対応エディタ** | JetBrains、Neovim、VS Code、Unity、ターミナルなど自由 | ターミナルのみ | 別ブラウザへ頻繁に切替 | 単一 IDE に固定 |
| **画像＆エラースナップ** | `Ctrl+V` スクショ貼付＆`Ctrl+Shift+E` 1秒エラー+diff 添付 | テキスト中心 | 手動アップロード＆コピペ | プラグイン依存 |
| **コードカード＆引き継ぎ** | シンタックス色分けカード、ワンクリック Copy、**Copy Handoff**＆**Gem 指示としてコピー** | 素のテキスト出力 | ワークスペース文脈なし | エディタ内に限定 |
| **安全性＆取り消し** | 送信前シークレットガード＋差分表示＋**ワンクリック Undo** | 手動確認 | キー誤送信リスク・Undo なし | ツールによる |
| **レート制限対策** | Gemini Web＋ダイレクト自動フォールバック（`Gemini Pro` → `Flash` → `agy` → ローカル AI） | 手動リトライ | 手動モデル切替 | 単一プロバイダが多い |
| **プライバシー＆検索** | 100% ローカル検索（`Ctrl+K`）、テレメトリ完全ゼロ | 設定次第 | クラウド履歴中心 | テレメトリを含む場合あり |

---

## 主な特長

- **Gemini Web モード（標準・API キー不要・CLI 不要・Node.js 不要）**: 正規の **Chrome / Edge / Brave / Chromium** をフレームレスの `--app=https://gemini.google.com/app` ウィンドウで起動し、`gemini-dock` と左右にぴったり整列します。WebView ブロックなしで **Google サインイン・2 段階認証（2FA）・パスキー** が 100% ネイティブ動作し、**スキル（`SKILL.md`）**、**ルール（`AGENTS.md` / `GEMINI.md` / `CLAUDE.md`）**、**組み合わせ可能な 7 種ワークフロー（`/goal`..`/fix`）**、**`@file` ローカルコード束ね**、**シークレットガードのマスク**、**ワンクリック Gem 指示コピー**、**ローカル検索可能な履歴**（クリップボードからのワンクリック回答保存を含む）がそのまま Gemini Web と連携します。
- **ダイレクトモード（パワーユーザー向け）＆ワンクリック 2 モード切替**: 入力欄からいつでも **Gemini Web** と **ダイレクトモード** を切り替え可能。**公式 `GEMINI_API_KEY`**（[Google AI Studio](https://aistudio.google.com/apikey) 無料枠・端末／Node.js 不要）、完全オフラインの **ローカル AI**（Ollama、LM Studio、llama.cpp）、**[Antigravity CLI（`agy`）](https://antigravity.google)**、さらに **公式 Gemini CLI**（Vertex AI／エンタープライズ向け・Google は個人向け Gemini Code Assist の Google OAuth を終了）と自動フォールバックに対応します。
- **2 カラム設定・フォルダ別セッション整理＆落ち着いたライト／ダークテーマ**: 整理された **2 カラム設定ダイアログ** で言語、ライト／ダークテーマ、グローバルショートカット（変更・オン／オフ切替）、許可フォルダ、モード切替や接続テストを一括管理。**フォルダ別に整理されたサイドバーセッション**、シンタックス色分けコードカード、ワンクリック **Copy** を備えています。
- **タブ式 スキル／ルール／ワークフロー、Gem 指示コピー＆ネイティブフォルダ選択**: 専用 **スキル／ルール／ワークフロー** パネルでインライン作成（**キャンセル**対応）、専用ユーザー項目の安全 **削除**、**すべて解除**、ワンクリック **Gem 指示としてコピー**、ワンクリック **フォルダを開く** ができ、ワークスペースの `AGENTS.md` / `GEMINI.md` / `CLAUDE.md` 自動検出と OS 標準フォルダ選択も備えています。
- **組み合わせ可能な 7 種のスラッシュワークフロー＆コマンド**: Gemini Web・ダイレクトモードの両方で `/` チップを重ねて実行できます — `/goal`（ゴール完遂モード）、`/swarm`（並列サブタスク分割または多角的な専門家分析）、`/boost`（深層思考モード）、`/plan`（段階的な設計計画）、`/grill-me`（対話型デザインインタビュー）、`/review`（自動差分レビュー）、`/fix`（エラー＋差分診断）に加え、`/compact`、`/find`、`/undo`、`/model`、`/lang`、`/clear` も搭載。
- **オプトイン型エージェント自動編集（Auto-Edit）＆シークレットガード**: 既定は安全な **読み取り／提案** モード。ダイレクトモードで **Auto-Edit** をオンにすると、自動 Git チェックポイント＋差分プレビュー＋**ワンクリック Undo** 付きで公式 Gemini CLI にローカルファイルを直接編集させられます。送信前シークレットガードは両モードで本文や添付テキストファイル内の API キーを検出し、1 クリックでマスクできます。
- **スマートな `@` 文脈、`Ctrl+V` スクショ＆タブ式 `Ctrl+K` ローカル検索**: `@` でファイル・スキル・`@clipboard`・`@git_diff`・`@recent_errors` を添付、`Ctrl+V` でスクリーンショット貼り付け、`Ctrl+Shift+E` で 1 秒エラースナップ。タブ式 `Ctrl+K`（**`チャット`**／**`ファイル名`**／**`ファイル内容`**）でローカル横断検索できます。
- **作業・ゲームを妨げない設計＋5 言語対応**: バックグラウンド実行がフォーカスを奪わず、フルスクリーンゲームや動画再生時は「常に最前面」が自動で譲ります。**日本語・English・한국어・简体中文・Español** に標準対応しています。

---

## Antigravity・Claude Code との連携

**Antigravity** や **Claude Code** をすでにお使いなら、二重設定なしでそのまま組み合わせて活用できます：

1. **プロジェクトルール（`AGENTS.md` / `GEMINI.md` / `CLAUDE.md`）・スキル＆専用フォルダ**: プロジェクト指示ファイル（`AGENTS.md`、`GEMINI.md`、`CLAUDE.md`）、既存の Gemini / Antigravity / Claude Code スキル（`SKILL.md`）、およびワンクリックで **フォルダを開く** ことができる `gemini-dock` 専用スキル／ルールフォルダを自動検出し、`@` や `/` 補完にソースバッジ付きで表示します。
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
   - **Windows x86_64（PowerShell・管理者権限不要 — スタートメニュー＆デスクトップショートカットを自動作成）**:
     ```powershell
     irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
     ```
     *（任意：デスクトップショートカットを省くには事前に `$env:GEMINI_DOCK_NO_DESKTOP_SHORTCUT = "1"` を設定してください。古い Windows 10 PowerShell 5.1 で TLS 1.2 が無効な場合は先頭に `[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12;` を付けて実行してください。インストーラーは `SHA256SUMS.txt` を検証し、欠落や不一致時は安全に停止します。）*
     > **Windows SmartScreen に関するご案内**: リリース版実行ファイルは GitHub Actions 上で直接ビルドされた未署名のオープンソースバイナリのため、初回起動時に SmartScreen の警告が表示されることがあります。`SHA256SUMS.txt` でハッシュを検証したうえで **詳細情報 → 実行** をクリックしてください。
   - **Linux x86_64（`glibc >= 2.35`、Ubuntu 22.04+ / Debian 12+ — `.desktop` ランチャーを自動作成）**:
     ```bash
     curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     # または標準搭載の wget を使用（Ubuntu / Debian 標準）:
     wget -qO- https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     ```
     *（`~/.local/bin` が `$PATH` に含まれていることを確認するか、`~/.local/bin/gemini-dock` で直接起動してください。ビルド済みバイナリは Windows x86_64 および Linux x86_64（`glibc >= 2.35`）に対応しています。macOS やその他アーキテクチャは [ソースからビルド](#ソースからビルド) をご覧ください。）*
   - **またはポータブル版ダウンロード**: [最新リリース](https://github.com/ihwiyun/gemini-dock/releases/latest)から **`gemini-dock-windows-x86_64.exe`** または **`gemini-dock-linux-x86_64`**（`SHA256SUMS.txt` 付き）を入手します。
2. **起動＆モード選択**: スタートメニュー／デスクトップ（または端末から `gemini-dock`）で起動します：
   - **モード 1 — Gemini Web（標準・API キー不要・CLI 不要・Node.js 不要）**:
     **Gemini Web を開いて開始** をクリックすると、正規の **Chrome / Edge / Brave** がフレームレスの `--app=https://gemini.google.com/app` モードで起動し、`gemini-dock` と左右に並んで整列します。お使いの **Google サインイン・2FA・パスキー** が WebView ブロックなしで 100% そのまま使え、`gemini-dock` 側で **スキル（`SKILL.md`）**、**ルール（`AGENTS.md`）**、**7 種の組み合わせワークフロー（`/goal`..`/fix`）**、**`@file` ローカルコード束ね**、**シークレットガード** を適用して送信すると、安全に整形されたプロンプトがクリップボードにコピーされ Gemini Web にフォーカスが移るので `Ctrl+V` するだけです。**1 クリック Gem 指示コピー**や、回答を **検索可能なローカル履歴（`Ctrl+K`）** に保存する機能も使えます。
   - **モード 2 — ダイレクトモード（パワーユーザー向け）**:
     入力欄で **ダイレクト** に切り替える（または **設定 → 接続とサインイン** を開く）と、`gemini-dock` 内で直接ストリーミング応答を受け取れます：
     - **公式 `GEMINI_API_KEY`（Google AI Studio — 無料枠・端末／Node.js 不要）**: [Google AI Studio](https://aistudio.google.com/apikey) で無料 API キーを取得して貼り付け、**接続して保存** を押します。
     - **ローカル AI（Ollama / LM Studio / llama.cpp — 完全オフライン・Node.js 不要）**: ローカルサーバー URL（例：Ollama `http://127.0.0.1:11434/v1`、LM Studio `http://127.0.0.1:1234/v1`）を入力して **接続テスト** を押します。
     - **Antigravity CLI（`agy`）**: [Antigravity](https://antigravity.google)（`agy`）を導入すると、`gemini-dock` がチャットおよびレート制限フォールバック用に自動検出します。
     - **公式 Gemini CLI（`@google/gemini-cli` — Vertex AI／エンタープライズ）**: Vertex AI・エンタープライズアカウントまたはご自身の `GEMINI_API_KEY` で利用可能です（Node.js / `npm` が必要）。*注：Google は個人向け Gemini Code Assist の Google OAuth サインインを終了しました。個人ユーザーは上記の **Gemini Web モード**、**公式 `GEMINI_API_KEY`**、**Antigravity（`agy`）**、または **ローカル AI** をご利用ください。*
3. **いつでも呼び出し**: **`Alt + Shift + Space`** を押すだけで、作業中の画面の横にいつでも表示／非表示を切り替えられます *（設定で変更およびオン／オフ可能）*。
   > *Linux Wayland についての注記*: グローバルショートカットはコンポジタの対応状況に依存します。Wayland 環境で制限される場合は、デスクトップ環境のショートカットから `gemini-dock` を起動・フォーカスするよう割り当ててください。

### ソースからビルド

安定版の [Rust ツールチェーン](https://rustup.rs/)が必要です：

```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

Linux では事前に Wayland/X11 開発パッケージをインストールしてください（正確な `apt` パッケージ一覧は [`.github/workflows/ci.yml`](.github/workflows/ci.yml) を参照）。

### アンインストール

> **データ保護に関するご注意（Windows）**: `%LOCALAPPDATA%\gemini-dock` には `gemini-dock.exe` に加えて保存済みのチャット履歴（`sessions.db`）と設定（`settings.conf`）が含まれます。データを残す場合は実行ファイルとショートカットのみ削除し、すべて消去する場合のみフォルダ全体を削除してください。

- **Windows（PowerShell）** *（先に `gemini-dock` を終了してください）*:
  ```powershell
  # 1. 実行ファイルとショートカットのみ削除（会話履歴と設定を保持）:
  $dir = Join-Path $env:LOCALAPPDATA "gemini-dock"
  Remove-Item (Join-Path $dir "gemini-dock.exe") -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Programs")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Desktop")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue

  # 任意 — 完全削除（%LOCALAPPDATA%\gemini-dock 内の会話履歴と設定もすべて削除）:
  # Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue

  # 他の %VAR% エントリを壊さずにユーザー PATH から安全に削除:
  $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
  $raw = $k.GetValue("Path", "", [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
  $kept = $raw -split ';' | Where-Object { $_ -and [Environment]::ExpandEnvironmentVariables($_.Trim()).TrimEnd('\').ToLowerInvariant() -ne $dir.TrimEnd('\').ToLowerInvariant() }
  $k.SetValue("Path", ($kept -join ';'), [Microsoft.Win32.RegistryValueKind]::ExpandString)
  $k.Dispose()
  ```
- **Linux**:
  ```bash
  # バイナリとデスクトップランチャーのみ削除（会話履歴と設定を保持）:
  rm -f ~/.local/bin/gemini-dock ~/.local/share/applications/gemini-dock.desktop ~/.local/share/icons/hicolor/256x256/apps/gemini-dock.png

  # 完全削除（会話履歴と設定も削除）:
  rm -rf ~/.local/bin/gemini-dock ~/.local/share/applications/gemini-dock.desktop ~/.local/share/icons/hicolor/256x256/apps/gemini-dock.png ~/.config/gemini-dock ~/.local/share/gemini-dock
  ```

---

## 便利なショートカット

| ショートカット | 動作 |
| :--- | :--- |
| **`Alt + Shift + Space`** | どこからでも `gemini-dock` を表示／非表示 *（設定で変更・オン／オフ可能・Linux Wayland ではコンポジタ依存）* |
| **`@`** | プロジェクトファイル、スキル、`@clipboard`、`@git_diff`、`@recent_errors` を添付 |
| **`/`** | 組み合わせ可能なワークフロー（`/goal`、`/swarm`、`/boost`、`/plan`、`/grill-me`、`/review`、`/fix`）、コマンド（`/compact`、`/find`、`/undo`、`/model`、`/lang`、`/clear`）＆スキル実行 |
| **`Ctrl + K`** | **`チャット`**・**`ファイル名`**・**`ファイル内容`** タブでローカル横断検索 |
| **`Ctrl + V`** | クリップボードのスクリーンショットを直接貼り付け |
| **`Ctrl + Shift + E`** | 1 秒エラースナップ（クリップボードのエラー＋現在の `git diff` を添付） |
| **`Esc`** | 実行中のタスクを即座に停止、または開いているパネルを閉じる |

---

## プライバシー、Google 利用規約および商標に関する免責事項

- **非公式プロジェクトおよび商標表記**: **本プロジェクトは非公式のオープンソースプロジェクトであり、Google LLC との提携、推奨、またはスポンサー関係はありません。Gemini は Google LLC の商標です。**（Unofficial open-source project; not affiliated with, endorsed by, or sponsored by Google LLC. Gemini is a trademark of Google LLC.）その他の製品名・ブランド名は各権利所有者に帰属し、相互運用性の説明目的のみで記載しています。
- **100% ローカル＆テレメトリゼロ**: `gemini-dock` は利用状況の追跡や外部送信を一切行わず、すべての会話履歴と検索インデックスをローカル端末内に保存します。
- **100% Google 利用規約準拠の正規ブラウザ `--app` ウィンドウ＆公式 API・CLI のみ使用**: **Gemini Web モード**では、ユーザー自身の正規ブラウザで `https://gemini.google.com/app`（`--app` モード）を開き、プロンプトをローカルクリップボードに用意してユーザー自身が `Ctrl+V` で貼り付けるだけです。DOM スクレイピング、Cookie やセッショントークンの抽出、非公開 API のリバースエンジニアリング、合成キー入力の自動送信、リモートデバッグ／自動化フラグは**一切**含まれていません。**ダイレクトモード**でも Google 公式 Gemini API、ユーザー指定のローカル AI エンドポイント、またはユーザー導入済みの公式 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli)（Vertex AI／エンタープライズ）／[Antigravity](https://antigravity.google)（`agy`）CLI のみを使用し、IDE フッキングはありません。入力した `GEMINI_API_KEY`（またはローカル AI キー）はユーザー専用のローカル `settings.conf`（Unix は `0600`）にのみ保存されます。
  > *注記: 2026年12月8日時点の Google 利用規約に準拠するよう設計されています。第三者の規約は予告なく変更される可能性があるため、恒久的な準拠は保証できず、最新規約の確認はユーザーご自身の責任となります。*

---

## ライセンス

**GNU General Public License v3.0 (GPL-3.0-only)** で公開されています。詳細は [LICENSE](LICENSE) およびサードパーティ表記（[NOTICE](NOTICE)）をご覧ください。

<div align="center">

### ⭐ 軽快で洗練されたネイティブ AI サイドバーを気に入ったら、ぜひ Star をお願いします！

</div>
