#!/usr/bin/env bash
# Migra os dados do Flatpak antigo (dev.ticianocorral.sixteen, distribuído
# como bundle .flatpak até a v1.9.x) para o ID novo e definitivo
# io.github.ticianocorral.sixteen — o mesmo do Flathub.
#
# Por que um script: cada app Flatpak só enxerga o próprio ~/.var/app/<id>,
# então o app novo não consegue ler a pasta do antigo sozinho (e pedir essa
# permissão no manifest seria recusado pelo Flathub). Bundles .flatpak também
# não têm o "end-of-life-rebase" de um remote, que migraria automaticamente.
#
# O que faz: copia ~/.var/app/dev.ticianocorral.sixteen/data/SixteeN
# (roms/, saves/, core/, config/, assets/...) para o ID novo. Não apaga nada
# do antigo e não sobrescreve uma pasta já existente no novo (use --force
# para mesclar por cima). Depois de conferir que está tudo lá:
#   flatpak uninstall dev.ticianocorral.sixteen --delete-data
#
# Uso: migrar-de-dev-id.sh [--force]
set -euo pipefail

OLD_ID="dev.ticianocorral.sixteen"
NEW_ID="io.github.ticianocorral.sixteen"
OLD="$HOME/.var/app/$OLD_ID/data/SixteeN"
NEW="$HOME/.var/app/$NEW_ID/data/SixteeN"
FORCE=0
[[ "${1:-}" == "--force" ]] && FORCE=1

if [[ ! -d "$OLD" ]]; then
  echo "Nada a migrar: $OLD não existe."
  exit 0
fi

if [[ -d "$NEW" && -n "$(ls -A "$NEW" 2>/dev/null)" && $FORCE -eq 0 ]]; then
  echo "O ID novo já tem dados em $NEW." >&2
  echo "Rode com --force para mesclar os dados antigos por cima (arquivos" >&2
  echo "iguais no destino são sobrescritos pelos do ID antigo)." >&2
  exit 1
fi

# O app não pode estar aberto durante a cópia (saves/config em escrita).
if command -v flatpak >/dev/null && flatpak ps --columns=application 2>/dev/null | grep -qx "$OLD_ID\|$NEW_ID"; then
  echo "Feche o SixteeN antes de migrar." >&2
  exit 1
fi

mkdir -p "$NEW"
cp -a "$OLD/." "$NEW/"
echo "Dados copiados: $OLD -> $NEW"
echo "Confira abrindo 'flatpak run $NEW_ID'. Depois, para remover o antigo:"
echo "  flatpak uninstall $OLD_ID --delete-data"
