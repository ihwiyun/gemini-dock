#!/bin/sh
# gemini-dock Linux Installer (no root required)
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
# Optional version pin:
#   GEMINI_DOCK_VERSION=v0.1.0 curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh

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
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

TMP_BIN="${TMP_DIR}/${ASSET_NAME}"
TMP_SUMS="${TMP_DIR}/SHA256SUMS.txt"

printf 'Downloading %s (%s)...\n' "$ASSET_NAME" "$VERSION"
download_file "$BIN_URL" "$TMP_BIN"

# Verify SHA256 checksum when SHA256SUMS.txt is published with the release
if download_file "$SUMS_URL" "$TMP_SUMS" 2>/dev/null; then
    EXPECTED="$(awk -v name="$ASSET_NAME" '{
        f = $2;
        sub(/^\*/, "", f);
        if (f == name || index(f, "/" name) == length(f) - length(name)) {
            print tolower($1);
            exit;
        }
    }' "$TMP_SUMS")"

    if [ -n "$EXPECTED" ]; then
        if command -v sha256sum >/dev/null 2>&1; then
            ACTUAL="$(sha256sum "$TMP_BIN" | awk '{print tolower($1)}')"
        elif command -v shasum >/dev/null 2>&1; then
            ACTUAL="$(shasum -a 256 "$TMP_BIN" | awk '{print tolower($1)}')"
        else
            ACTUAL=""
            printf 'Note: sha256sum/shasum not found; skipping checksum verification.\n'
        fi

        if [ -n "$ACTUAL" ]; then
            if [ "$ACTUAL" != "$EXPECTED" ]; then
                printf 'Error: SHA256 checksum mismatch for %s!\n  Expected: %s\n  Actual:   %s\n' \
                    "$ASSET_NAME" "$EXPECTED" "$ACTUAL" >&2
                exit 1
            fi
            printf 'SHA256 verified: %s\n' "$ACTUAL"
        fi
    fi
else
    printf 'Note: SHA256SUMS.txt not found for this release; skipping checksum verification.\n'
fi

mkdir -p "$INSTALL_DIR"
mv "$TMP_BIN" "$TARGET_BIN"
chmod 0755 "$TARGET_BIN"

DESKTOP_DIR="${HOME}/.local/share/applications"
DESKTOP_FILE="${DESKTOP_DIR}/gemini-dock.desktop"
DESKTOP_INSTALLED=""
if mkdir -p "$DESKTOP_DIR" 2>/dev/null; then
    if cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Type=Application
Name=gemini-dock
Comment=Lightweight pure-Rust AI sidebar for Gemini CLI, Antigravity & Local LLMs
Exec=${TARGET_BIN}
Terminal=false
Categories=Development;Utility;
StartupNotify=false
EOF
    then
        DESKTOP_INSTALLED="$DESKTOP_FILE"
    fi
fi

printf '\nInstalled gemini-dock to %s\n' "$TARGET_BIN"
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
printf 'Next: run '\''gemini-dock'\'' and press Alt+Space anytime to summon or hide it.\n'
