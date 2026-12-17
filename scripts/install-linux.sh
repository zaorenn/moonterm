#!/usr/bin/env bash
set -euo pipefail

# MoonTerm Linux Installer
# Usage: curl -fsSL https://raw.githubusercontent.com/zaorenn/moonterm/main/scripts/install-linux.sh | bash

REPO="zaorenn/moonterm"
INSTALL_DIR="${MOONTERM_INSTALL_DIR:-$HOME/.local/bin}"

die() {
  echo "Error: $*" >&2
  exit 1
}

log() {
  echo "==> $*"
}

require_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "'$1' is required but not found"
}

json_string_values() {
  local key="$1"
  { grep -Eo "\"${key}\"[[:space:]]*:[[:space:]]*\"[^\"]*\"" || true; } \
    | sed -n 's/.*"[[:space:]]*:[[:space:]]*"\([^"]*\)"$/\1/p'
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

# Prints the checksum listed for a file name in a sha256sum-style manifest
# ("<hash>  name", "<hash>  ./name" or "<hash> *name").
expected_sha256() {
  local manifest="$1" name="$2"
  awk -v name="$name" '{
    file = $2
    sub(/^\*/, "", file)
    sub(/^\.\//, "", file)
    if (file == name) { print tolower($1); exit }
  }' "$manifest"
}

detect_arch() {
  local arch
  arch="$(uname -m)"
  case "$arch" in
    x86_64|amd64) echo "x86_64" ;;
    aarch64|arm64) echo "aarch64" ;;
    *) die "Unsupported architecture: $arch" ;;
  esac
}

require_cmd curl
require_cmd tar
require_cmd grep
require_cmd sed
require_cmd awk
if ! command -v sha256sum >/dev/null 2>&1 && ! command -v shasum >/dev/null 2>&1; then
  die "'sha256sum' or 'shasum' is required to verify the download"
fi

log "Detecting system architecture..."
ARCH="$(detect_arch)"
log "Architecture: $ARCH"

log "Fetching latest release from GitHub..."
RELEASE_JSON="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest")"

TAG="$(printf '%s\n' "$RELEASE_JSON" | json_string_values "tag_name" | head -n1)"
if [[ -z "$TAG" ]]; then
  die "Could not determine latest release tag"
fi
log "Latest version: $TAG"

DOWNLOAD_URL="$(
  printf '%s\n' "$RELEASE_JSON" \
    | json_string_values "browser_download_url" \
    | grep -E "linux.*${ARCH}.*\.tar\.gz$" \
    | head -n1 \
    || true
)"

if [[ -z "$DOWNLOAD_URL" ]]; then
  DOWNLOAD_URL="$(
    printf '%s\n' "$RELEASE_JSON" \
      | json_string_values "browser_download_url" \
      | grep -E "linux.*\.tar\.gz$" \
      | grep -Ev 'linux.*(x86_64|amd64|aarch64|arm64).*\.tar\.gz$' \
      | head -n1 \
      || true
  )"
fi

if [[ -z "$DOWNLOAD_URL" ]]; then
  die "Could not find Linux tarball for architecture '$ARCH' in release $TAG"
fi

log "Download URL: $DOWNLOAD_URL"

CHECKSUMS_URL="$(
  printf '%s\n' "$RELEASE_JSON" \
    | json_string_values "browser_download_url" \
    | grep -E '/checksums\.txt$' \
    | head -n1 \
    || true
)"

if [[ -z "$CHECKSUMS_URL" ]]; then
  die "Release $TAG has no checksums.txt; refusing to install an unverified download"
fi

TEMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TEMP_DIR"' EXIT

TARBALL_PATH="$TEMP_DIR/moonterm.tar.gz"

log "Downloading MoonTerm $TAG..."
curl -fsSL "$DOWNLOAD_URL" -o "$TARBALL_PATH"

log "Verifying checksum..."
CHECKSUMS_PATH="$TEMP_DIR/checksums.txt"
curl -fsSL "$CHECKSUMS_URL" -o "$CHECKSUMS_PATH"
TARBALL_NAME="${DOWNLOAD_URL##*/}"
EXPECTED_SHA256="$(expected_sha256 "$CHECKSUMS_PATH" "$TARBALL_NAME")"
if [[ -z "$EXPECTED_SHA256" ]]; then
  die "checksums.txt has no entry for $TARBALL_NAME; refusing to install"
fi
ACTUAL_SHA256="$(sha256_of "$TARBALL_PATH")"
if [[ "$ACTUAL_SHA256" != "$EXPECTED_SHA256" ]]; then
  die "Checksum mismatch for $TARBALL_NAME (expected $EXPECTED_SHA256, got $ACTUAL_SHA256)"
fi
log "Checksum OK"

log "Extracting..."
tar -xzf "$TARBALL_PATH" -C "$TEMP_DIR"

BINARY_PATH=""
if [[ -f "$TEMP_DIR/moonterm/moonterm-bin" ]]; then
  BINARY_PATH="$TEMP_DIR/moonterm/moonterm-bin"
elif [[ -f "$TEMP_DIR/moonterm/moonterm" ]]; then
  BINARY_PATH="$TEMP_DIR/moonterm/moonterm"
elif [[ -f "$TEMP_DIR/moonterm-bin" ]]; then
  BINARY_PATH="$TEMP_DIR/moonterm-bin"
elif [[ -f "$TEMP_DIR/moonterm" ]]; then
  BINARY_PATH="$TEMP_DIR/moonterm"
else
  BINARY_PATH="$(find "$TEMP_DIR" \( -name "moonterm-bin" -o -name "moonterm" \) -type f -executable 2>/dev/null | head -n1)"
fi

if [[ -z "$BINARY_PATH" || ! -f "$BINARY_PATH" ]]; then
  die "Could not find moonterm binary in downloaded tarball"
fi

CLI_BINARY_PATH=""
if [[ -f "$TEMP_DIR/moonterm/moonterm-cli" ]]; then
  CLI_BINARY_PATH="$TEMP_DIR/moonterm/moonterm-cli"
else
  CLI_BINARY_PATH="$(find "$TEMP_DIR" -name "moonterm-cli" -type f -executable 2>/dev/null | head -n1)"
fi

if [[ -z "$CLI_BINARY_PATH" || ! -f "$CLI_BINARY_PATH" ]]; then
  die "Could not find moonterm-cli binary in downloaded tarball"
fi

mkdir -p "$INSTALL_DIR"

log "Installing to $INSTALL_DIR/moonterm..."
rm -f "$INSTALL_DIR/moonterm" "$INSTALL_DIR/moonterm-bin" "$INSTALL_DIR/moonterm-cli"
cp "$BINARY_PATH" "$INSTALL_DIR/moonterm-bin"
cp "$CLI_BINARY_PATH" "$INSTALL_DIR/moonterm-cli"
cat > "$INSTALL_DIR/moonterm" <<'LAUNCHER'
#!/usr/bin/env bash
set -euo pipefail

if [[ "${MOONTERM_LINUX_BACKEND:-x11}" == "x11" && -n "${DISPLAY:-}" ]]; then
  unset WAYLAND_DISPLAY
fi

exec "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/moonterm-bin" "$@"
LAUNCHER
chmod +x "$INSTALL_DIR/moonterm" "$INSTALL_DIR/moonterm-bin" "$INSTALL_DIR/moonterm-cli"

if [[ -d "$TEMP_DIR/moonterm/file-manager" ]]; then
  SHARE_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
  mkdir -p \
    "$SHARE_HOME/applications" \
    "$SHARE_HOME/kio/servicemenus" \
    "$SHARE_HOME/kservices5/ServiceMenus" \
    "$SHARE_HOME/nemo/actions" \
    "$SHARE_HOME/nautilus/scripts" \
    "$SHARE_HOME/caja/scripts"
  if [[ -f "$TEMP_DIR/moonterm/file-manager/moonterm.desktop" ]]; then
    cp "$TEMP_DIR/moonterm/file-manager/moonterm.desktop" "$SHARE_HOME/applications/moonterm.desktop"
  fi
  if [[ -f "$TEMP_DIR/moonterm/file-manager/moonterm-open-tab.desktop" ]]; then
    cp "$TEMP_DIR/moonterm/file-manager/moonterm-open-tab.desktop" "$SHARE_HOME/kio/servicemenus/moonterm-open-tab.desktop"
    cp "$TEMP_DIR/moonterm/file-manager/moonterm-open-tab.desktop" "$SHARE_HOME/kservices5/ServiceMenus/moonterm-open-tab.desktop"
  fi
  if [[ -f "$TEMP_DIR/moonterm/file-manager/moonterm-open-tab.nemo_action" ]]; then
    cp "$TEMP_DIR/moonterm/file-manager/moonterm-open-tab.nemo_action" "$SHARE_HOME/nemo/actions/moonterm-open-tab.nemo_action"
  fi
  if [[ -f "$TEMP_DIR/moonterm/file-manager/nautilus-open-tab.sh" ]]; then
    install -m 755 "$TEMP_DIR/moonterm/file-manager/nautilus-open-tab.sh" "$SHARE_HOME/nautilus/scripts/Open new MoonTerm tab here"
    install -m 755 "$TEMP_DIR/moonterm/file-manager/nautilus-open-tab.sh" "$SHARE_HOME/caja/scripts/Open new MoonTerm tab here"
  fi
fi

log "MoonTerm $TAG installed successfully!"

if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
  echo ""
  echo "NOTE: $INSTALL_DIR is not in your PATH."
  echo "Add it to your shell config:"
  echo ""
  echo "  # For bash (~/.bashrc):"
  echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
  echo ""
  echo "  # For zsh (~/.zshrc):"
  echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
  echo ""
  echo "  # For fish (~/.config/fish/config.fish):"
  echo "  set -gx PATH \$HOME/.local/bin \$PATH"
  echo ""
fi

echo ""
echo "Run 'moonterm' to start the terminal."
