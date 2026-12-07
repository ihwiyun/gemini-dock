<div align="center">

# gemini-dock

**Estación de trabajo AI ultraligera en Rust puro (`egui 0.29`) — Binario único `.exe`, interfaz oscura `#0B0E14` sin bordes, 3 backends (`gemini` / `agy` / LLM local), guardia de secretos pre-envío, búsqueda SQLite FTS5 e interfaz nativa en 5 idiomas.**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#cumplimiento-de-términos-y-seguridad)

</div>

---

## Demostración (`v0.4.0`)

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="Demostración de gemini-dock v0.4.0" width="900" />
</div>

### Vista previa en Español (`preview-es.png`)
![Vista previa de gemini-dock en Español](docs/screenshots/preview-es.png)

> Capturado directamente desde el framebuffer nativo de `egui 0.29` (0% exposición del escritorio).

---

## Atajos y Comandos

| Atajo / Comando | Acción |
| :--- | :--- |
| **`Alt + Space`** *(personalizable)* | Mostrar/ocultar globalmente (acoplamiento derecho 390px y cesión automática en pantalla completa) |
| **`@`** | Autocompletado de archivos, `SKILL.md`, `@clipboard`, `@git_diff` y `@recent_errors` |
| **`/`** | `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | Búsqueda unificada instantánea en historial (SQLite FTS5) y código local |
| **`Ctrl + V`** | Pegar imagen del portapapeles como miniatura multimodal |
| **`Ctrl + Shift + E`** | Captura de error en 1 segundo (portapapeles + `git diff --stat`) |
| **`Esc`** | Detención instantánea en 0.1s (`TerminateJobObject` / `killpg`) |

---

## Inicio Rápido

1. Descarga **`gemini-dock-windows-x86_64.exe`** desde [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Instala la CLI oficial (`npm install -g @google/gemini-cli`) o configura tu servidor local OpenAI y ejecuta el binario.

---

## Cumplimiento de Términos y Seguridad

- Diseñado para cumplir con los Términos de Servicio de Google al **7 de diciembre de 2026** (sin extracción de tokens OAuth ni ingeniería inversa). Las políticas externas pueden cambiar sin aviso; el usuario es responsable de verificar los términos vigentes.
- **Licencia**: GNU General Public License v3.0 ([LICENSE](LICENSE)) · 0 líneas de telemetría.
