<div align="center">

![gemini-dock Banner](docs/assets/banner.svg)

# gemini-dock

**超軽量・極細ベゼルのネイティブ Rust AI サイドバー — 公式 `@google/gemini-cli` およびローカル OpenAI 互換 API 対応**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-規約準拠およびプロンプトインジェクション対策)

</div>

---

## プレビュー

| 極細ベゼル・サイドバー & 保護ゲート | ドラッグ＆ドロップ + `/SKILL.md` | 並列スウォーム（最大 4 ワーカー） |
| :---: | :---: | :---: |
| ![Sidebar](docs/assets/sidebar.svg) | ![Drag and Drop](docs/assets/drag_drop.svg) | ![Swarm](docs/assets/swarm.svg) |

---

## なぜ `gemini-dock` なのか？

Electron ベースの AI IDE はアイドル時でも 1.5〜4 GB の RAM と GPU を消費します。`gemini-dock` はネイティブ Rust（`eframe`/`egui`）と極細ベゼル・ダークテーマ（ワンクリックでボーダーレス切替可能）により、イベント駆動で最小限のリソースのみを使用します。

| 項目 | Electron 系 AI IDE | `gemini-dock`（ネイティブ Rust） |
| :--- | :--- | :--- |
| **アイドル RAM** | 1.5 – 4.0 GB | **約 20 – 40 MB** |
| **アイドル GPU / CPU** | 常時コンポジタ稼働 | **アイドル 0%**（イベント駆動 + 2 秒ステータス更新） |
| **デザイン** | 厚いタイトルバー | **極細ベゼル・ダーク UI** + ワンクリック枠非表示 |
| **プロセス隔離** | 子プロセス残留リスク | **Windows Job Object / Linux `setpgid` + `rlimit`**（1ms 以内に一括終了） |
| **並列実行** | 単一チャット | **最大 4 並列ワーカー** + ファイル単位の排他ロック |
| **テレメトリ** | 既定で有効な場合あり | **0 行**（完全ローカル保存） |
| **ライセンス** | 商用 / 混在 | **GPL-3.0** |

---

## クイックスタート

### 方法 1：ビルド済み `.exe` をダウンロード（Rust 不要）
1. [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest) から **`gemini-dock-windows-x86_64.exe`**（または Linux `x86_64`）をダウンロードします。
2. 公式 CLI が未導入の場合は `npm install -g @google/gemini-cli` を実行し、`gemini` で一度ログインします。
3. 実行ファイルを起動し、いつでも **`Alt + Space`** でサイドバーをスライド表示できます。

### 方法 2：ソースからビルド
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
```

---

## Google 規約準拠およびプロンプトインジェクション対策

- **Google 利用規約準拠設計（2026 年 12 月 7 日時点確認）**：非公式な OAuth トークン抽出、非公開 API リバースエンジニアリング、IDE フックは**一切含みません**。Google 公式オープンソース [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli)（Apache-2.0）の実行、またはローカル OpenAI 互換 API 接続のみをサポートします。
  > **注意事項**：本プロジェクトは **2026 年 12 月 7 日時点**の Google 利用規約・ポリシーに準拠するよう設計されていますが、外部ポリシーは予告なく変更される可能性があるため、将来にわたる完全かつ絶対的な準拠を保証するものではありません。最新の規約準拠は利用者ご自身の責任でご確認ください。
- **ゼロテレメトリ**：外部への分析・ログ送信は一切ありません。
- **多層防御**：`canonicalize()` によるパストラバーサル遮断、`<untrusted_data>` タグ分離、破壊的コマンドおよび非信頼データ読込直後のシェル実行に対する **UI 承認カード（許可 / 拒否）** を実装しています。

---

## ライセンス

**GNU General Public License v3.0 (GPL-3.0)** — 詳細は [LICENSE](LICENSE) をご覧ください。

<div align="center">

### ⭐ `gemini-dock` が RAM 節約に役立ったら、ぜひ Star をお願いします！

</div>
