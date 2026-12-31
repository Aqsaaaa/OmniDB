#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"

install -m 0755 "${SCRIPT_DIR}/omnidb-native" "${BIN_DIR}/omnidb-native"
install -m 0755 "${SCRIPT_DIR}/omnidb-server" "${BIN_DIR}/omnidb-server"
install -m 0644 "${SCRIPT_DIR}/omnidb.desktop" "${APP_DIR}/omnidb.desktop"
if [[ -f "${SCRIPT_DIR}/omnidb.png" ]]; then
  install -m 0644 "${SCRIPT_DIR}/omnidb.png" "${ICON_DIR}/omnidb.png"
fi

echo "Installed OmniDB binaries to ${BIN_DIR}"
echo "Installed desktop entry to ${APP_DIR}/omnidb.desktop"
echo "Installed icon to ${ICON_DIR}/omnidb.png"
echo "Run 'omnidb-native' (desktop) or 'omnidb-server' (web GUI on http://127.0.0.1:7878)."

