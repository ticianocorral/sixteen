#!/usr/bin/env bash
# Baixa o núcleo snes9x homologado para o smoke test dos pacotes de release
# (`sixteen --smoke`). É o mesmo zip que o app baixa pela tela de
# configurações: tag (CORE_ASSET_TAG) e SHA-256 (CORE_ASSETS) são lidos de
# crates/app/src/core_update.rs, então o smoke usa exatamente o núcleo que o
# jogador recebe — e falha se o hash não bater.
#
# Usage: fetch-core.sh <target-triple> <dest-dir> [repo]
#   repo: owner/name da release (padrão: $GITHUB_REPOSITORY ou o repo do app)
# Imprime o caminho do núcleo extraído na última linha do stdout.
# Bash 3.2 ok (macOS); Git Bash ok (Windows).
set -euo pipefail

TARGET="${1:?usage: fetch-core.sh <target-triple> <dest-dir> [repo]}"
DEST="${2:?usage: fetch-core.sh <target-triple> <dest-dir> [repo]}"
REPO="${3:-${GITHUB_REPOSITORY:-ticianocorral/sixteen}}"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$HERE/../../crates/app/src/core_update.rs"

TAG="$(grep -o 'CORE_ASSET_TAG: &str = "[^"]*"' "$SRC" | cut -d'"' -f2)"
# A linha do hash vem logo depois da linha do target em CORE_ASSETS.
SHA="$(grep -A1 "\"$TARGET\"," "$SRC" | grep -o '"[0-9a-f]\{64\}"' | tr -d '"' | head -1)"
[[ -n "$TAG" ]] || { echo "erro: CORE_ASSET_TAG não encontrado em $SRC" >&2; exit 1; }
[[ -n "$SHA" ]] || { echo "erro: sem SHA-256 para $TARGET em CORE_ASSETS" >&2; exit 1; }

case "$TARGET" in
  *-linux-*)  CORE="snes9x_libretro.so" ;;
  *-darwin*)  CORE="snes9x_libretro.dylib" ;;
  *-windows*) CORE="snes9x_libretro.dll" ;;
  *) echo "erro: target desconhecido '$TARGET'" >&2; exit 1 ;;
esac

mkdir -p "$DEST"
ZIP="$DEST/snes9x_libretro-$TARGET.zip"
URL="https://github.com/$REPO/releases/download/$TAG/snes9x_libretro-$TARGET.zip"
echo "núcleo: $URL" >&2
curl -fsSL --retry 3 -o "$ZIP" "$URL"

if command -v unzip >/dev/null 2>&1; then
  unzip -o -q "$ZIP" -d "$DEST"
else
  7z x -y -o"$DEST" "$ZIP" >/dev/null
fi
rm -f "$ZIP"

# O zip pode trazer o binário na raiz ou numa subpasta — o app procura por
# extensão; aqui também.
BIN="$(find "$DEST" -type f -name "$CORE" | head -1)"
[[ -n "$BIN" ]] || { echo "erro: $CORE não veio dentro do zip" >&2; exit 1; }

if command -v sha256sum >/dev/null 2>&1; then
  GOT="$(sha256sum "$BIN" | cut -d' ' -f1)"
else
  GOT="$(shasum -a 256 "$BIN" | cut -d' ' -f1)"
fi
if [[ "$GOT" != "$SHA" ]]; then
  echo "erro: SHA-256 do núcleo não bate ($GOT, esperado $SHA)" >&2
  exit 1
fi
echo "núcleo ok ($TARGET, sha256 $SHA)" >&2
echo "$BIN"
