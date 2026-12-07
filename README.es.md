<div align="center">

![gemini-dock Banner](docs/assets/banner.svg)

# gemini-dock

**Barra lateral de IA nativa en Rust ultracompacta y de bisel fino — compatible con `@google/gemini-cli` oficial y servidores locales compatibles con OpenAI**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#cumplimiento-de-google-tos-y-protección-contra-prompt-injection)

</div>

---

## Vista Previa

| Barra Lateral de Bisel Fino y Guardia | Arrastrar y Soltar + `/SKILL.md` | Enjambre Paralelo (4 Workers) |
| :---: | :---: | :---: |
| ![Sidebar](docs/assets/sidebar.svg) | ![Drag and Drop](docs/assets/drag_drop.svg) | ![Swarm](docs/assets/swarm.svg) |

---

## ¿Por qué `gemini-dock`?

Los IDE de IA basados en Electron suelen consumir entre 1.5 y 4 GB de RAM y mantener activa la GPU incluso en reposo. `gemini-dock` está escrito en Rust nativo (`eframe`/`egui`) con un diseño oscuro de bisel fino (con modo sin bordes en 1 clic) y renderizado estrictamente orientado a eventos.

| Métrica | IDE / Clientes Electron | `gemini-dock` (Rust Nativo) |
| :--- | :--- | :--- |
| **RAM en reposo** | 1.5 – 4.0 GB | **~20 – 40 MB** |
| **GPU / CPU en reposo** | Compositor activo continuamente | **0% en reposo** (repintado por eventos + muestreo cada 2s) |
| **Diseño** | Marcos pesados | **Tema oscuro de bisel fino** + modo sin bordes en 1 clic |
| **Aislamiento** | Subprocesos sin límite | **Win32 Job Object / Linux `setpgid` + `rlimit`** (`<1 ms` al detener) |
| **Paralelismo** | Un solo hilo | **Hasta 4 workers paralelos** con bloqueo por archivo |
| **Telemetría** | Frecuentemente activa | **0 líneas de telemetría** — 100% local |
| **Licencia** | Propietaria / Mixta | **GPL-3.0** |

---

## Inicio Rápido

### Opción 1: Descargar `.exe` listo para usar (Sin Rust)
1. Descarga **`gemini-dock-windows-x86_64.exe`** (o binario Linux `x86_64`) desde [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Instala la CLI oficial de Google (si aún no la tienes): `npm install -g @google/gemini-cli` e inicia sesión una vez con `gemini`.
3. Ejecuta el archivo y pulsa **`Alt + Space`** en cualquier momento para mostrar u ocultar la barra lateral.

### Opción 2: Compilar desde el código fuente
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
```

---

## Cumplimiento de Google ToS y Protección contra Prompt Injection

- **Diseñado para cumplir con los Términos de Servicio de Google (revisado el 7 de diciembre de 2026)**: `gemini-dock` no contiene **ni una sola línea** de extracción no oficial de tokens OAuth, ingeniería inversa de APIs privadas ni hooking de clientes IDE. Solo ejecuta la CLI oficial de código abierto [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) (Apache-2.0) o se conecta a tu propio servidor local compatible con OpenAI.
  > **Aviso importante**: Aunque este proyecto fue diseñado para cumplir con las políticas y Términos de Servicio de Google al **7 de diciembre de 2026**, las políticas de terceros pueden cambiar sin previo aviso. No se garantiza un cumplimiento absoluto o permanente en el futuro; cada usuario es responsable de verificar su cumplimiento con los términos vigentes.
- **Cero telemetría**: Sin analíticas ni envío de registros externos.
- **Guardia multicapa**: Validación de rutas con `canonicalize()`, encapsulación `<untrusted_data>` y **tarjeta de aprobación en la UI (`Permitir / Denegar`)** para comandos destructivos o posteriores a datos no confiables.

---

## Licencia

Distribuido bajo la licencia **GNU General Public License v3.0 (GPL-3.0)** — consulta [LICENSE](LICENSE).

<div align="center">

### ⭐ Si `gemini-dock` ahorró tu RAM, ¡regálale una Star!

</div>
