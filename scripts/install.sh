#!/bin/sh
# Install storingUnicorns on Linux (x86_64) or macOS (Apple Silicon):
#
#   curl -fsSL https://ajustor.github.io/storingUnicorns/install.sh | sh
#
# Installs into ~/.local/bin, added to the PATH if needed (NO_MODIFY_PATH=1 to
# leave the shell's startup file alone; override the folder with STORINGUNICORNS_INSTALL_DIR).
# The download is checked against the SHA-256 published with the release.
set -eu

BASE="https://ajustor.github.io/storingUnicorns"
DIR="${STORINGUNICORNS_INSTALL_DIR:-$HOME/.local/bin}"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) ASSET="storingUnicorns-linux-x64" ;;
  Darwin-arm64) ASSET="storingUnicorns-macos-arm64" ;;
  *) echo "Plateforme non prise en charge : $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

curl -fsSL "$BASE/SHA256SUMS" -o "$tmp/SHA256SUMS"
line=$(grep "/$ASSET\$" "$tmp/SHA256SUMS" || true)
if [ -z "$line" ]; then
  echo "Aucun binaire $ASSET dans la dernière version." >&2
  exit 1
fi
expected=${line%% *}
path=${line##* }

echo "Téléchargement de $path…"
curl -fL --progress-bar "$BASE/$path" -o "$tmp/$ASSET"

if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmp/$ASSET" | cut -d' ' -f1)
else
  actual=$(shasum -a 256 "$tmp/$ASSET" | cut -d' ' -f1)
fi
if [ "$actual" != "$expected" ]; then
  echo "Empreinte SHA-256 incorrecte (attendu $expected, obtenu $actual)." >&2
  exit 1
fi

mkdir -p "$DIR"
install -m 755 "$tmp/$ASSET" "$DIR/storingUnicorns"
echo "storingUnicorns installé dans $DIR/storingUnicorns"

# Put $DIR on the PATH of future shells: a line in the startup file of the
# user's shell (bash, zsh, fish), added once. NO_MODIFY_PATH=1 skips it.
add_to_path() {
  case "$(basename "${SHELL:-}")" in
    zsh) rc="$HOME/.zshrc"; line="export PATH=\"$DIR:\$PATH\"" ;;
    bash)
      # macOS terminals start login shells, which read .bash_profile.
      if [ "$(uname -s)" = Darwin ]; then rc="$HOME/.bash_profile"; else rc="$HOME/.bashrc"; fi
      line="export PATH=\"$DIR:\$PATH\"" ;;
    fish) rc="$HOME/.config/fish/conf.d/storingUnicorns.fish"; line="fish_add_path --global \"$DIR\"" ;;
    *) return 1 ;;
  esac
  if [ ! -f "$rc" ] || ! grep -qxF "$line" "$rc"; then
    mkdir -p "$(dirname "$rc")"
    printf '\n# Added by storingUnicorns: the `storingUnicorns` command\n%s\n' "$line" >> "$rc"
  fi
  echo "$DIR ajouté au PATH dans $rc : ouvrez un nouveau terminal."
}

case ":$PATH:" in
  *":$DIR:"*) echo "Lancez : storingUnicorns   (ou storingUnicorns tui)" ;;
  *)
    if [ "${NO_MODIFY_PATH:-0}" != 1 ] && add_to_path; then
      echo "Lancez : storingUnicorns   (ou storingUnicorns tui)"
    else
      echo ""
      echo "$DIR n'est pas dans votre PATH. Ajoutez à votre ~/.bashrc ou ~/.zshrc :"
      echo "    export PATH=\"$DIR:\$PATH\""
    fi
    ;;
esac
