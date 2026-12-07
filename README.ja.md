<div align="center">

# gemini-dock

**超軽量ネイティブ Rust AI デスクトップワークスペース & 右端ドック — ダーク/ライト 2 モード・Diff/ターミナル/プラグイン分割パネル・公式 `@google/gemini-cli` & ローカル OpenAI API 対応**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-規約準拠およびプロンプトインジェクション対策)

</div>

---

## Windows 11 実機プレビュー (`v0.2.0`)

![gemini-dock Desktop Preview](docs/assets/preview_desktop.png)

---

## 主な機能 (`v0.2.0`)

- **PC ワークスペース + ワンクリック右端ドック**：`1040×740` デスクトップ表示と `480px` 右端ドック、ボーダーレス、`Alt+Space` トグルに対応。
- **ダーク / ライト 2 モード**：低彩度チャコールダークとスタジオライトをワンクリック切替。
- **46px アイコンレール + 右分割インスペクタ**：並列スウォーム（最大 4 ワーカー）、`/SKILL.md`、折りたたみ式 `Diff（ワンクリック Undo）/ ターミナル / プラグイン`。
- **コンパクト PC 入力バー**：`+` 添付、`/Skill`、モデル選択（`Gemini 2.5 Pro / Flash / Local API`）、`🎤` 音声入力、枠なしサムネイル画像プレビュー。

## クイックスタート

1. [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest) から **`gemini-dock-windows-x86_64.exe`** をダウンロードします。
2. 公式 CLI を導入（未導入時）：`npm install -g @google/gemini-cli` 実行後 `gemini` でログイン。
3. 起動後、いつでも **`Alt + Space`** で開閉できます。

## Google 規約準拠およびプロンプトインジェクション対策

- **2026 年 12 月 7 日時点**の Google 利用規約に準拠するよう設計されており、非公式 OAuth 抽出や非公開 API フックは一切含みません。
  > **注意事項**：外部ポリシーは予告なく変更される可能性があるため、将来にわたる絶対的な準拠を保証するものではありません。

## ライセンス

**GNU General Public License v3.0 (GPL-3.0)** — 詳細は [LICENSE](LICENSE)。
