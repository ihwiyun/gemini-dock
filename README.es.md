<div align="center">

# gemini-dock

**Estación de trabajo AI nativa en Rust ultraligera — Modos Oscuro/Claro, panel dividido Diff/Terminal/Plugins, `@google/gemini-cli` oficial y API local compatible con OpenAI**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#cumplimiento-de-google-tos-y-protección-contra-prompt-injection)

</div>

---

## Vista Previa Real en Windows 11 (`v0.2.0`)

![gemini-dock Desktop Preview](docs/assets/preview_desktop.png)

---

## Características Principales (`v0.2.0`)

- **Estación de trabajo PC + Dock lateral en 1 clic**: Ventana `1040×740` con cambio instantáneo a barra lateral `480px`, modo sin bordes y atajo `Alt+Space`.
- **Modos Oscuro y Claro**: Charcoal Dark y Studio Editorial Light con cambio instantáneo `☀ / 🌙`.
- **Barra de iconos de 46px + Inspector dividido**: Enjambre paralelo (hasta 4 workers), `/SKILL.md`, y panel derecho plegable con `Diff (Undo en 1 clic)`, `Terminal` aislado y `Plugins` (`VS Code`, `MCP`, `Local OpenAI`).
- **Barra de entrada compacta para PC**: Botón `+` de archivos, `/Skill`, selector de modelo (`Gemini 2.5 Pro / Flash / Local API`), micrófono `🎤` y miniaturas de imagen sin marcos.

## Inicio Rápido

1. Descarga **`gemini-dock-windows-x86_64.exe`** desde [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Instala la CLI oficial: `npm install -g @google/gemini-cli` e inicia sesión una vez con `gemini`.
3. Ejecuta el binario y pulsa **`Alt + Space`** cuando quieras.

## Cumplimiento de Google ToS y Protección contra Prompt Injection

- Diseñado para cumplir con los Términos de Servicio de Google al **7 de diciembre de 2026**, sin extracción de tokens OAuth ni hooking privado.
  > **Aviso**: Las políticas de terceros pueden cambiar sin previo aviso; no se garantiza un cumplimiento absoluto o permanente en el futuro.

## Licencia

**GNU General Public License v3.0 (GPL-3.0)** — consulta [LICENSE](LICENSE).
