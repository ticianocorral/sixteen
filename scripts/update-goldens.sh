#!/usr/bin/env bash
# Regera os goldens da regressão visual (crates/app/tests/visual/golden/).
#
#   scripts/update-goldens.sh            # todas as cenas
#   scripts/update-goldens.sh shelf chin # só as cenas cujo nome contém o filtro
#
# Só no Linux: os goldens vêm do renderer software do SDL, que é o que o CI
# usa. No macOS/Windows, baixe o artifact `visual-diff` do job do CI que
# falhou e copie `actual/*.png` para a pasta dos goldens.
#
# Sem SDL3 instalado no sistema, rode com VENDORED_SDL=1 (compila o SDL do
# fonte, como o CI).
set -euo pipefail

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "update-goldens: só roda no Linux (veja o comentário no topo do script)." >&2
  exit 1
fi

cd "$(dirname "$0")/.."
features=()
if [[ "${VENDORED_SDL:-0}" == "1" ]]; then
  features=(--features sixteen-platform/vendored-sdl)
fi

SIXTEEN_UPDATE_GOLDENS=1 cargo test -p sixteen-app "${features[@]}" --test visual -- "$@"
git status --short crates/app/tests/visual/golden/
