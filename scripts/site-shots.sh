#!/usr/bin/env bash
# Regera as capturas e o GIF de site/assets/ pelo app de verdade, em modo
# headless, com uma biblioteca de jogos inventados (scripts/gen_site_art.py).
# Só no Linux. Precisa de Python 3 + Pillow, fontes DejaVu, ffmpeg e do core
# snes9x (pacote libretro-snes9x, ou aponte SIXTEEN_CORE).
#
#   scripts/site-shots.sh
#   KEEP_SHOTS=pasta scripts/site-shots.sh   # guarda também os BMPs
#
# Sem SDL3 instalado no sistema, rode com VENDORED_SDL=1.
set -euo pipefail

cd "$(dirname "$0")/.."
repo=$PWD
core=${SIXTEEN_CORE:-/usr/lib/x86_64-linux-gnu/libretro/snes9x_libretro.so}
[[ -f "$core" ]] || { echo "site-shots: core não encontrado em $core" >&2; exit 1; }

features=()
if [[ "${VENDORED_SDL:-0}" == "1" ]]; then
  features=(--features sixteen-platform/vendored-sdl)
fi
cargo build --release -p sixteen-app "${features[@]}" --bins --example site_shots
bin="${CARGO_TARGET_DIR:-$repo/target}/release"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
python3 scripts/gen_site_art.py "$tmp/lib"

export SDL_VIDEO_DRIVER=offscreen SDL_RENDER_DRIVER=software SDL_AUDIO_DRIVER=dummy
export SIXTEEN_LANG=en TZ=UTC HOME="$tmp/home" XDG_DATA_HOME="$tmp/data"
export XDG_CONFIG_HOME="$tmp/home/.config"
root="$XDG_DATA_HOME/SixteeN"
shots="$tmp/shots"
mkdir -p "$HOME" "$root/core" "$shots"
cp -r "$tmp/lib/roms" "$tmp/lib/assets" "$root/"
cp "$core" "$root/core/snes9x_libretro.so"
# Janela em vez de tela cheia (senão vale o 1024x768 do vídeo offscreen), e um
# DAT vazio para a tela inicial não abrir nas boas-vindas do primeiro uso.
mkdir -p "$root/config"
echo 'fullscreen = false' > "$root/config/sixteen.cfg"
# (o app só considera instalado um DAT com mais de 1 KB)
printf '<?xml version="1.0"?><datafile><!--%2000s--></datafile>\n' '' > "$root/config/nointro.dat"

# Primeiro com ROMs soltas: é quando o painel oferece "Criar .sixt".
"$bin/selector" --frames 240 --shot "$shots/create-sixt.bmp"
# O resto com a biblioteca já em .sixt, como a 2.0+ recomenda.
"$bin/migrar-2" --aplicar >/dev/null

"$bin/sixteen" --debug-idle-shot --shot "$shots/home.bmp"
"$bin/sixteen" --debug-settings controls --shot "$shots/controls.bmp"
for theme in wood metal hifi memphis arcade; do
  "$bin/selector" --theme "$theme" --frames 240 --shot "$shots/shelf-$theme.bmp"
done
"$bin/selector" --debug-night-shot --frames 240 --shot "$shots/tonights-pick.bmp"
"$bin/selector" --debug-pad osk:comet --frames 240 --shot "$shots/keyboard.bmp"

"$bin/examples/site_shots" "$tmp/lib" "$shots"

# A inserção do cartucho e o ritual do sopro, pelos ganchos do próprio emu-run.
for mode in cart-anim blow; do
  "$bin/emu-run" --core "$root/core/snes9x_libretro.so" \
    --rom "$tmp/lib/roms/Comet Courier.sfc" \
    --logo "$tmp/lib/assets/logo/Comet Courier.png" \
    --cartridge "$tmp/lib/assets/cartridge/Comet Courier.png" \
    "--debug-$mode" "$shots/$mode"
done

# BMP -> os nomes e tamanhos que o site e o README já usam.
jpg() { ffmpeg -loglevel error -y -i "$1" ${3:+-vf "$3"} -q:v 3 "site/assets/$2.jpg"; }
for name in create-sixt home controls tonights-pick keyboard hero dracula \
  shelf-wood shelf-metal shelf-hifi shelf-memphis shelf-arcade; do
  jpg "$shots/$name.bmp" "$name"
done
jpg "$shots/blow/falha_tiles.bmp" glitch
jpg "$shots/blow/sopro_3_soprando.bmp" blow
# Os visuais são um recorte 720x480 do tubo, sem o painel.
for look in rf composite svideo pvm trinitron lcd mono; do
  jpg "$shots/look-$look.bmp" "look-$look" "crop=720:480:126:180"
done
ffmpeg -loglevel error -y -framerate 100/13 -i "$shots/cart-anim/cart_%02d.bmp" \
  -vf "scale=960:600:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse" \
  -loop 0 site/assets/cartucho.gif

if [[ -n "${KEEP_SHOTS:-}" ]]; then cp -r "$shots/." "$KEEP_SHOTS/"; fi
git status --short site/assets/
