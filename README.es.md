<div align="center">

<img src="docs/assets/logo.png" alt="Logo de gemini-dock" width="84" />

# gemini-dock

**La barra lateral nativa de IA independiente del editor, escrita en Rust puro — se acopla junto a JetBrains, Neovim, VS Code, Unity o cualquier terminal sin el peso de Electron.**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![Pure Rust](https://img.shields.io/badge/Built%20with-Pure%20Rust-orange.svg)](#compilar-desde-el-código-fuente)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-brightgreen.svg)](#privacidad-términos-de-google-y-aviso-de-marcas)

</div>

---

## Míralo en Acción

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="Demostración de gemini-dock" width="880" />
</div>

<details open>
<summary><strong>Vista previa en los 5 idiomas incluidos</strong></summary>

| Español | English | 한국어 | 日本語 | 简体中文 |
| :---: | :---: | :---: | :---: | :---: |
| [Ver Español](docs/screenshots/preview-es.png) | [Ver English](docs/screenshots/preview-en.png) | [Ver 한국어](docs/screenshots/preview-ko.png) | [Ver 日本語](docs/screenshots/preview-ja.png) | [Ver 简体中文](docs/screenshots/preview-zh-CN.png) |

![Espacio de trabajo en español de gemini-dock](docs/screenshots/preview-es.png)

</details>

<details>
<summary><strong>Ver Tema Claro, Barra Lateral Compacta, Ajustes en 2 Columnas y Cuenta</strong></summary>

| Tema Claro | Barra Lateral Compacta |
| :---: | :---: |
| <img src="docs/screenshots/preview-light.png" alt="Tema claro" width="440" /> | <img src="docs/screenshots/preview-sidebar.png" alt="Barra lateral compacta" width="260" /> |

| Diálogo de Ajustes en 2 Columnas | Configuración de Cuenta y Motores |
| :---: | :---: |
| <img src="docs/screenshots/preview-settings.png" alt="Diálogo de Ajustes en 2 Columnas" width="440" /> | <img src="docs/screenshots/preview-login.png" alt="Configuración de Cuenta y Motores" width="440" /> |

</details>

---

## ¿Por qué elegir `gemini-dock`?

La mayoría de las aplicaciones de escritorio de IA empaquetan un navegador web completo solo para mostrar un chat o te atan a un único IDE. **`gemini-dock`** es un solo ejecutable portátil escrito en Rust nativo que se acopla junto a **cualquier editor o terminal**, alterna entre **tema Claro y Oscuro** en un clic y mantiene tus datos privados en tu equipo.

| Capacidad | `gemini-dock` | CLI en Terminal | Gemini en el Navegador | Barras Laterales Electron / por IDE |
| :--- | :--- | :--- | :--- | :--- |
| **Tamaño y Memoria** | Binario portátil único de ~11 MB y memoria nativa ligera | Ligero, pero solo texto | Carga adicional de pestañas | Motor de navegador pesado y alto consumo |
| **Compatible con Todo** | JetBrains, Neovim, VS Code, Unity, terminales y más | Solo dentro de la terminal | Ventana aparte con cambio constante | Atado a un solo editor |
| **Capturas y Errores** | `Ctrl+V` para capturas y `Ctrl+Shift+E` (error + diff en 1 seg) | Flujo basado solo en texto | Subida manual y copiar/pegar | Varía según el complemento |
| **Código y Traspaso** | Tarjetas con resaltado, Copiar en 1 clic y **Copy Handoff** | Texto plano en terminal | Copiado manual sin contexto local | Fragmentos limitados al editor |
| **Seguridad y Deshacer** | Escudo de Secretos previo al envío + Diff visual + **Deshacer en 1 clic** | Revisión manual | Riesgo de filtrar claves; sin deshacer | Varía |
| **Resiliencia a Límites** | Cambio automático (`Gemini Pro` → `Flash` → `agy` → IA local) | Reintento manual | Cambio manual de modelo | Normalmente un solo proveedor |
| **Privacidad y Búsqueda** | Búsqueda local 100% privada (`Ctrl+K`), cero telemetría | Según configuración | Historial en la nube | Suele incluir telemetría |

---

## Características Destacadas

- **Ajustes en 2 Columnas y Temas Claro/Oscuro**: Cambia entre tema Claro y Oscuro, elige idioma, configura atajos, gestiona Carpetas Permitidas y prueba motores desde un limpio **diálogo de Ajustes en 2 columnas**, con bloques de código resaltados y botón **Copiar** instantáneo.
- **Instalación Silenciosa de Gemini CLI, `GEMINI_API_KEY` Opcional y 3 Motores**: Detecta automáticamente la CLI oficial de **Google Gemini (`gemini`)** sin buscar en tu PATH, permite **instalarla silenciosamente desde la app**, iniciar sesión vía OAuth oficial o ingresar una `GEMINI_API_KEY` opcional guardada solo localmente; también soporta **Antigravity CLI (`agy`)** y cualquier **IA local compatible con OpenAI** (Ollama, LM Studio, llama.cpp) con prueba de conexión y respaldo automático.
- **Selector Nativo de Carpetas y Carpetas Permitidas Multi-Unidad**: Elige tu espacio de trabajo y añade carpetas permitidas adicionales en distintas unidades (p. ej. `C:`, `D:`, `E:`) con el selector nativo de tu sistema operativo.
- **Flujos Integrados con `/` y Atajos de Contexto**: Escribe `/` para lanzar flujos guiados por sesión — `/swarm` (divide tareas complejas dinámicamente en subtareas paralelas), `/boost` (modo de razonamiento profundo), `/plan` (plan paso a paso), `/grill-me` (entrevista interactiva de diseño), `/review` (revisión automática de cambios), `/fix` (diagnóstico rápido de errores + diff) y `/compact` (compactación de contexto).
- **Modo Opcional Auto-Edit + Escudo de Secretos**: Funciona en modo seguro **Lectura / Sugerencia** por defecto, o activa **Auto-Edit** para permitir que la CLI oficial de Gemini edite archivos locales directamente con punto de control Git automático, vista Diff y **Deshacer en 1 clic**. El Escudo de Secretos analiza el mensaje y los adjuntos para enmascarar claves API antes de enviar.
- **Contexto `@`, Capturas `Ctrl+V` y Búsqueda Local `Ctrl+K`**: Usa `@` para adjuntar archivos, habilidades, `@clipboard`, `@git_diff` o `@recent_errors`; pega capturas con `Ctrl+V` o usa `Ctrl+Shift+E` para adjuntar error + `git diff` en 1 segundo; busca chats y código local al instante con `Ctrl+K`.
- **Amigable con tu Enfoque y Pantalla Completa + 5 Idiomas**: Las tareas en segundo plano nunca roban el foco, "Siempre visible" se aparta automáticamente durante juegos o vídeos a pantalla completa y soporta **Español, English, 한국어, 日本語 y 简体中文**.

---

## Funciona Junto a Antigravity y Claude Code

¿Ya utilizas **Antigravity** o **Claude Code**? `gemini-dock` se integra con tu entorno actual sin configuraciones duplicadas:

1. **Detección Automática de Reglas (`AGENTS.md` / `GEMINI.md` / `CLAUDE.md`), Habilidades y MCP**: Descubre automáticamente los archivos de instrucciones del proyecto (`AGENTS.md`, `GEMINI.md`, `CLAUDE.md`), tus habilidades (`SKILL.md`) de Gemini, Antigravity y Claude Code, y configuraciones MCP de solo lectura, mostrándolas en el autocompletado de `@` y `/` con etiquetas claras de origen.
2. **Traspaso Estructurado en 1 Clic (`Copy Handoff`)**: Cada respuesta y diff incluye un botón **Copy Handoff** que copia un bloque Markdown limpio y autocontenido listo para pegar en **Antigravity, Claude Code, Cursor o un PR de GitHub**.
3. **CLI Compañero y Habilidades Listas para Usar**: Permite que Antigravity o Claude Code invoquen `gemini-dock` desde la terminal para segundas opiniones (con Escudo de Secretos y respaldo automático) o búsqueda local:
   ```bash
   gemini-dock ask "Revisa este manejo de errores en Rust en busca de casos límite"
   gemini-dock search "rate limit fallback"
   ```
   Copia nuestras habilidades listas para usar y conformes con los términos en la carpeta de habilidades de tu agente:
   - **Antigravity**: [`integrations/antigravity-skill/SKILL.md`](integrations/antigravity-skill/SKILL.md)
   - **Claude Code**: [`integrations/claude-skill/SKILL.md`](integrations/claude-skill/SKILL.md)

---

## Inicio Rápido (3 Pasos)

1. **Instala (en 1 Línea con Verificación SHA256 o Versión Portátil)**:
   - **Windows (PowerShell, sin permisos de administrador — crea accesos directos en Menú Inicio y Escritorio)**:
     ```powershell
     irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
     ```
     *(Opcional: define `$env:GEMINI_DOCK_NO_DESKTOP_SHORTCUT = "1"` antes para omitir el acceso directo del Escritorio. El instalador verifica `SHA256SUMS.txt` y cancela la instalación si falta o no coincide la suma.)*
     > **Nota sobre Windows SmartScreen**: Los ejecutables de lanzamiento son binarios de código abierto sin firma compilados directamente en GitHub Actions, por lo que SmartScreen puede mostrar una advertencia la primera vez. Verifica el hash con `SHA256SUMS.txt` y haz clic en **Más información → Ejecutar de todas formas**.
   - **Linux (x86_64 — crea entrada de lanzador `.desktop`)**:
     ```bash
     curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     ```
   - **O Descarga Portátil**: Obtén **`gemini-dock-windows-x86_64.exe`** o **`gemini-dock-linux-x86_64`** (con `SHA256SUMS.txt`) desde el [Último Lanzamiento](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. **Inicia y Conecta (Ajustes en 2 Columnas)**: Abre `gemini-dock` desde Menú Inicio / Escritorio (o ejecuta `gemini-dock`) y entra en **Ajustes → Cuenta y Motores**:
   - **Google Gemini (Recomendado)**: Instala silenciosamente la CLI oficial de Gemini dentro de la app si falta e inicia sesión vía OAuth oficial, o introduce opcionalmente tu `GEMINI_API_KEY` (guardada solo localmente en `settings.conf` con acceso exclusivo para tu usuario).
   - **Antigravity CLI (`agy`)**: Se detecta automáticamente si está instalada, con botón de **Probar conexión**.
   - **IA Local**: Introduce la URL de tu servidor local (p. ej. `http://127.0.0.1:11434/v1` para Ollama o `http://127.0.0.1:1234/v1` para LM Studio) y pulsa **Probar conexión**.
3. **Invoca en Cualquier Momento**: Pulsa **`Alt + Space`** cuando quieras para mostrar u ocultar `gemini-dock` junto a tu ventana activa.
   > *Nota para Linux Wayland*: Los atajos globales como `Alt + Space` dependen del soporte del compositor; si tu compositor Wayland restringe atajos globales, asigna un atajo de escritorio para abrir o enfocar `gemini-dock`.

### Compilar desde el Código Fuente

Requiere la [cadena de herramientas de Rust](https://rustup.rs/) (estable):

```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

En Linux, instala primero los paquetes de desarrollo de GTK/Wayland/X11 (consulta la lista exacta de `apt` en [`.github/workflows/ci.yml`](.github/workflows/ci.yml)).

### Desinstalar

- **Windows (PowerShell)** *(cierra `gemini-dock` primero)*:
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

## Atajos Útiles

| Atajo | Acción |
| :--- | :--- |
| **`Alt + Space`** | Mostrar u ocultar `gemini-dock` desde cualquier lugar *(personalizable en Ajustes; depende del compositor en Linux Wayland)* |
| **`@`** | Adjuntar archivos del proyecto, habilidades, `@clipboard`, `@git_diff` o `@recent_errors` |
| **`/`** | Flujos integrados (`/swarm`, `/boost`, `/plan`, `/grill-me`, `/review`, `/fix`, `/compact`), comandos (`/find`, `/undo`, `/model`, `/lang`, `/clear`) y habilidades |
| **`Ctrl + K`** | Buscar al instante en conversaciones pasadas y archivos locales |
| **`Ctrl + V`** | Pegar una captura de pantalla directamente desde el portapapeles |
| **`Ctrl + Shift + E`** | Captura de error en 1 segundo (adjunta el error del portapapeles + `git diff` actual) |
| **`Esc`** | Detener inmediatamente una tarea en curso o cerrar el panel abierto |

---

## Privacidad, Términos de Google y Aviso de Marcas

- **Aviso de No Afiliación y Marcas Registradas**: **Proyecto de código abierto no oficial; no está afiliado, respaldado ni patrocinado por Google LLC. Gemini es una marca comercial de Google LLC.** *(Unofficial open-source project; not affiliated with, endorsed by, or sponsored by Google LLC. Gemini is a trademark of Google LLC.)* Todos los demás nombres de productos y marcas pertenecen a sus respectivos propietarios y se mencionan únicamente para describir la interoperabilidad.
- **100% Local y Cero Telemetría**: `gemini-dock` nunca rastrea tu uso, nunca envía datos a terceros y almacena todo el historial e índices de búsqueda localmente en tu dispositivo.
- **Solo CLI Oficial y Claves Locales Transparentes**: `gemini-dock` contiene **cero** extracción no oficial de tokens OAuth, ingeniería inversa de APIs privadas o ganchos (hooks) sobre editores. El inicio de sesión OAuth de Google ocurre exclusivamente dentro de la CLI oficial [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` instalada por ti; cualquier `GEMINI_API_KEY` (o clave de IA local) opcional que introduzcas se guarda localmente en `settings.conf` de uso exclusivo para tu usuario (`0600` en Unix) y se pasa únicamente por variable de entorno a la CLI oficial.
  > *Nota: Diseñado para cumplir con los Términos de Servicio de Google según revisión del 7 de diciembre de 2026. Dado que las políticas de terceros pueden cambiar sin previo aviso, no se puede garantizar el cumplimiento perpetuo y corresponde al usuario revisar los términos vigentes.*

---

## Licencia

Publicado bajo la **GNU General Public License v3.0 (GPL-3.0)** — consulta [LICENSE](LICENSE) y [NOTICE](NOTICE) para atribuciones de código abierto y avisos de marcas.

<div align="center">

### ⭐ ¿Te gustan las herramientas rápidas y limpias? ¡Dale una estrella a `gemini-dock`!

</div>
