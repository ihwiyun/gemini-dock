<div align="center">

# gemini-dock

**Una barra lateral de IA ultraligera en Rust puro para Windows y Linux.**  
Un solo archivo ejecutable, sin navegadores pesados. Compatible con la CLI oficial de Google Gemini, Antigravity CLI y servidores de IA locales.

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-2ea44f.svg)](#privacidad-y-cumplimiento)

</div>

---

## Demostración

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="Demostración de gemini-dock" width="880" />
</div>

<details>
<summary>Ver captura completa en Español</summary>

![gemini-dock en Español](docs/screenshots/preview-es.png)

</details>

---

## ¿Por qué `gemini-dock`?

- **Rápido y ligero**: Un único ejecutable en Rust nativo, sin Electron ni Chromium consumiendo memoria.
- **3 backends con respaldo automático**: Cambia con un clic entre **Gemini CLI (`gemini`)**, **Antigravity CLI (`agy`)** y cualquier **servidor local compatible con OpenAI** (Ollama, llama.cpp, etc.). Si uno alcanza su límite, cambia automáticamente al siguiente.
- **Entrada unificada con `@`, `/` e imágenes**: Usa `@` para adjuntar archivos, `SKILL.md` o `git diff`, y pega capturas de pantalla con `Ctrl+V`.
- **Seguridad integrada**: Detecta claves API antes de enviar y las oculta en un clic. Los cambios de archivo muestran un resumen en 1 línea, Diff visual y **Deshacer en 1 clic**.
- **Historial local y búsqueda instantánea (`Ctrl+K`)**: Guarda cada conversación localmente y busca en tu historial y código al instante.
- **Respetuoso con tu trabajo y juegos**: Nunca roba el foco al ejecutar tareas y cede el modo "siempre visible" cuando abres un juego o vídeo a pantalla completa.
- **5 idiomas integrados**: Detecta automáticamente tu idioma (**Español, English, 한국어, 日本語, 简体中文**) y cambia en cualquier momento con `/lang`.

---

## Primeros pasos (3 pasos)

1. **Descarga** **`gemini-dock-windows-x86_64.exe`** (o Linux) desde el [último lanzamiento](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. **Conecta tu IA**:
   - **Google Gemini (Recomendado)**: Instala la CLI oficial una sola vez:
     ```bash
     npm install -g @google/gemini-cli
     gemini
     ```
   - **O IA local**: Abre Ajustes (`*`) e introduce tu servidor local (p. ej. `http://127.0.0.1:8080`).
3. **Ejecuta**: Haz doble clic y pulsa **`Alt + Space`** cuando quieras mostrarlo u ocultarlo.

---

## Atajos útiles

| Atajo | Acción |
| :--- | :--- |
| **`Alt + Space`** | Mostrar u ocultar desde cualquier lugar *(personalizable)* |
| **`@`** | Adjuntar archivos, `SKILL.md`, `@clipboard` o `@git_diff` |
| **`/`** | Comandos rápidos: `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | Buscar en conversaciones pasadas y código local |
| **`Ctrl + V`** | Pegar una captura de pantalla del portapapeles |
| **`Ctrl + Shift + E`** | Captura rápida de errores (portapapeles + `git diff`) |
| **`Esc`** | Detener inmediatamente una tarea en curso |

---

## Privacidad y Cumplimiento

- **100% local y cero telemetría**: Todos tus chats permanecen en tu equipo.
- **Solo CLI oficial (Revisado el 7 de diciembre de 2026)**: Sin extracción de tokens ni ingeniería inversa; únicamente ejecuta [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` o tu propio servidor local. *(Las políticas externas pueden cambiar sin aviso; el usuario es responsable de revisar los términos vigentes.)*
- **Licencia**: [GNU General Public License v3.0 (GPL-3.0)](LICENSE)
