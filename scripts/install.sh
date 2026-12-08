#!/bin/sh
# gemini-dock Linux Installer (no root required)
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
# Optional version pin:
#   GEMINI_DOCK_VERSION=v0.1.0 curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
# Optional allow unverified install if SHA256SUMS.txt is unavailable (not recommended):
#   GEMINI_DOCK_ALLOW_UNVERIFIED=1 curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh

set -eu

REPO="ihwiyun/gemini-dock"
ASSET_NAME="gemini-dock-linux-x86_64"
VERSION="${GEMINI_DOCK_VERSION:-latest}"
INSTALL_DIR="${HOME}/.local/bin"
TARGET_BIN="${INSTALL_DIR}/gemini-dock"

OS="$(uname -s)"
ARCH="$(uname -m)"

if [ "$OS" != "Linux" ]; then
    printf 'Unsupported OS: %s. For Windows, use scripts/install.ps1.\n' "$OS" >&2
    exit 1
fi

if [ "$ARCH" != "x86_64" ] && [ "$ARCH" != "amd64" ]; then
    printf 'No prebuilt binary for architecture: %s. Build from source with: cargo build --release --bin gemini-dock\n' "$ARCH" >&2
    exit 1
fi

if [ "$VERSION" = "latest" ]; then
    BASE_URL="https://github.com/${REPO}/releases/latest/download"
else
    BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"
fi

BIN_URL="${BASE_URL}/${ASSET_NAME}"
SUMS_URL="${BASE_URL}/SHA256SUMS.txt"

download_file() {
    url="$1"
    out="$2"
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$url" -o "$out"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$out" "$url"
    else
        printf 'Error: neither curl nor wget is installed.\n' >&2
        exit 1
    fi
}

TMP_DIR="$(mktemp -d)"
STAGE_BIN=""
trap 'rm -rf "$TMP_DIR"; [ -n "$STAGE_BIN" ] && rm -f "$STAGE_BIN"' EXIT INT TERM

TMP_BIN="${TMP_DIR}/${ASSET_NAME}"
TMP_SUMS="${TMP_DIR}/SHA256SUMS.txt"

printf 'Downloading %s (%s)...\n' "$ASSET_NAME" "$VERSION"
download_file "$BIN_URL" "$TMP_BIN"

ALLOW_UNVERIFIED="${GEMINI_DOCK_ALLOW_UNVERIFIED:-0}"

# Verify SHA256 checksum (fail closed unless GEMINI_DOCK_ALLOW_UNVERIFIED=1)
if download_file "$SUMS_URL" "$TMP_SUMS" 2>/dev/null; then
    EXPECTED="$(awk -v name="$ASSET_NAME" '{
        f = $2;
        sub(/^\*/, "", f);
        idx = index(f, "/" name);
        if (f == name || (idx > 0 && idx == length(f) - length(name))) {
            print tolower($1);
            exit;
        }
    }' "$TMP_SUMS")"

    if [ -z "$EXPECTED" ]; then
        if [ "$ALLOW_UNVERIFIED" = "1" ]; then
            printf 'Warning: No entry for %s in SHA256SUMS.txt; continuing unverified because GEMINI_DOCK_ALLOW_UNVERIFIED=1 is set.\n' "$ASSET_NAME" >&2
        else
            printf 'Error: No checksum entry for %s found in SHA256SUMS.txt.\nRefusing to install an unverified binary (set GEMINI_DOCK_ALLOW_UNVERIFIED=1 to override).\n' "$ASSET_NAME" >&2
            exit 1
        fi
    else
        if command -v sha256sum >/dev/null 2>&1; then
            ACTUAL="$(sha256sum "$TMP_BIN" | awk '{print tolower($1)}')"
        elif command -v shasum >/dev/null 2>&1; then
            ACTUAL="$(shasum -a 256 "$TMP_BIN" | awk '{print tolower($1)}')"
        else
            ACTUAL=""
        fi

        if [ -z "$ACTUAL" ]; then
            if [ "$ALLOW_UNVERIFIED" = "1" ]; then
                printf 'Warning: sha256sum/shasum not found; continuing unverified because GEMINI_DOCK_ALLOW_UNVERIFIED=1 is set.\n' >&2
            else
                printf 'Error: Neither sha256sum nor shasum is installed; cannot verify checksum.\nRefusing to install an unverified binary (set GEMINI_DOCK_ALLOW_UNVERIFIED=1 to override).\n' >&2
                exit 1
            fi
        else
            if [ "$ACTUAL" != "$EXPECTED" ]; then
                printf 'Error: SHA256 checksum mismatch for %s!\n  Expected: %s\n  Actual:   %s\n' \
                    "$ASSET_NAME" "$EXPECTED" "$ACTUAL" >&2
                exit 1
            fi
            printf 'SHA256 verified: %s\n' "$ACTUAL"
        fi
    fi
else
    if [ "$ALLOW_UNVERIFIED" = "1" ]; then
        printf 'Warning: SHA256SUMS.txt could not be downloaded; continuing unverified because GEMINI_DOCK_ALLOW_UNVERIFIED=1 is set.\n' >&2
    else
        printf 'Error: Failed to download SHA256SUMS.txt from %s.\nRefusing to install an unverified binary (set GEMINI_DOCK_ALLOW_UNVERIFIED=1 to override).\n' "$SUMS_URL" >&2
        exit 1
    fi
fi

mkdir -p "$INSTALL_DIR"
# Stage on the target filesystem first so mv is an atomic rename (avoids ETXTBSY if running)
STAGE_BIN="${TARGET_BIN}.tmp.$$"
cp "$TMP_BIN" "$STAGE_BIN"
chmod 0755 "$STAGE_BIN"
mv -f "$STAGE_BIN" "$TARGET_BIN"
STAGE_BIN=""

DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"
ICON_DIR="${DATA_HOME}/icons/hicolor/256x256/apps"
ICON_FILE="${ICON_DIR}/gemini-dock.png"
ICON_URL="${BASE_URL}/gemini-dock.png"
ICON_FALLBACK_URL="https://raw.githubusercontent.com/${REPO}/main/crates/dock-ui/icons/icon.png"
ICON_INSTALLED=""
if mkdir -p "$ICON_DIR" 2>/dev/null; then
    if download_file "$ICON_URL" "$ICON_FILE" 2>/dev/null || download_file "$ICON_FALLBACK_URL" "$ICON_FILE" 2>/dev/null; then
        chmod 0644 "$ICON_FILE" 2>/dev/null || true
        ICON_INSTALLED="$ICON_FILE"
        if command -v gtk-update-icon-cache >/dev/null 2>&1; then
            gtk-update-icon-cache -f -t "${DATA_HOME}/icons/hicolor" >/dev/null 2>&1 || true
        fi
    else
        rm -f "$ICON_FILE" 2>/dev/null || true
    fi
fi

DESKTOP_DIR="${DATA_HOME}/applications"
DESKTOP_FILE="${DESKTOP_DIR}/gemini-dock.desktop"
DESKTOP_INSTALLED=""
if mkdir -p "$DESKTOP_DIR" 2>/dev/null; then
    if cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Type=Application
Name=gemini-dock
Comment=Lightweight pure-Rust AI sidebar for Gemini CLI, Antigravity & Local LLMs
Exec="${TARGET_BIN}"
Icon=gemini-dock
StartupWMClass=gemini-dock
Terminal=false
Categories=Development;Utility;
StartupNotify=false
EOF
    then
        DESKTOP_INSTALLED="$DESKTOP_FILE"
        if command -v update-desktop-database >/dev/null 2>&1; then
            update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true
        fi
    fi
fi

printf '\nInstalled gemini-dock to %s\n' "$TARGET_BIN"
if [ -n "$ICON_INSTALLED" ]; then
    printf 'App icon:      %s\n' "$ICON_INSTALLED"
fi
if [ -n "$DESKTOP_INSTALLED" ]; then
    printf 'Desktop entry: %s\n' "$DESKTOP_INSTALLED"
fi
case ":${PATH}:" in
    *":${INSTALL_DIR}:"*)
        ;;
    *)
        printf 'Add %s to your PATH:\n  export PATH="$HOME/.local/bin:$PATH"\n' "$INSTALL_DIR"
        ;;
esac
printf 'Next: run '\''gemini-dock'\'' and press Alt+Space anytime to summon or hide it\n'
printf '      (on Linux Wayland, global hotkeys depend on compositor support; bind a desktop shortcut if needed).\n'
