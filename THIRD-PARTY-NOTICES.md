# Avisos de terceiros

Este projeto **não distribui** nenhum core de emulação, ROM, BIOS ou arte. As
notas abaixo se aplicam quando você monta um binário que carrega esses
componentes.

## snes9x (core libretro)

O caminho de emulação usa o core `snes9x_libretro`. A licença do snes9x permite
uso, cópia, modificação e distribuição — em binário e em código — para fins
**não comerciais**, sem taxa, desde que o aviso de licença e o copyright
acompanhem **todas** as cópias.

Ao publicar um binário do SixteeN que embarque ou baixe o core do snes9x,
inclua o texto integral da licença do snes9x junto do binário. O texto oficial
está no repositório do snes9x (`snes9x.h` / `LICENSE`).

Se algum dia o projeto virar produto pago, o core precisa ser trocado — o
substituto natural é o **ares** (licença ISC, v121+).

## SDL3 (zlib)

A camada de plataforma usa [SDL3](https://www.libsdl.org/), sob a licença zlib.

## snes_ntsc (LGPL v2.1+)

`crates/ntsc/vendor/snes_ntsc/` contém `snes_ntsc` 0.2.2 de Shay Green (blargg),
sob **LGPL v2.1 ou posterior**. Fonte verbatim de
`github.com/libretro/snes9x/tree/master/filter`; só `shim.c` é nosso. O preset
`Rf` em `crates/ntsc/src/lib.rs` é uma parametrização nossa (composite + menos
resolução + mais artefato/franja/bleed, sem merge de campos).

A LGPL exige que o usuário possa recompilar/religar essa parte. Como o projeto é
código aberto e não comercial, distribuir o binário junto do fonte cobre isso.
Se um dia virar produto fechado, linkar `snes_ntsc` dinamicamente ou fornecer os
objetos para religação.

## libretro-database — pasta `cht` (Fase 4, revisão)

`crates/domain/src/cheats_data.txt` embute a pasta `cht` inteira do
[`libretro-database`](https://github.com/libretro/libretro-database) pro
SNES — `github.com/libretro/libretro-database/tree/master/cht/Nintendo%20-%20Super%20Nintendo%20Entertainment%20System`,
gerado por `scripts/gen_cheats_data.py` (revisão: antes era uma lista
curada de ~20 jogos escolhidos a dedo; agora é a base toda, ~2400 jogos,
pra cobrir qualquer ROM que o jogador adicionar, não só as poucas
testadas na hora). (O plano, §4.4, citava MIT de memória — o `LICENSE` do
repositório é na verdade **CC BY-SA 4.0**; corrigido aqui.)

Diferente da revisão anterior deste arquivo: desta vez tanto o código de
cada cheat (endereço/valor, fato bruto sem expressão autoral — do jeito
que uma lista de números de telefone não vira obra protegida por estar
arrumada numa tabela) quanto a **descrição** são reproduzidos como estão
na base, sem reescrever — na escala de milhares de linhas, reescrever
cada uma não seria viável nem teria sentido (são rótulos factuais curtos,
não prosa). Por isso `cheats_data.txt` em si é distribuído sob a mesma
licença da base (CC BY-SA 4.0 — o *share-alike* da licença já pede isso
de qualquer coleção derivada; ver `scripts/gen_cheats_data.py` pra como
foi gerado, prova de que não é uma cópia opaca).

> Cheats (códigos e descrições) adaptados de `libretro-database`
> (github.com/libretro/libretro-database), licenciado sob
> [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
> Copyright dos respectivos colaboradores do projeto libretro.
> `crates/domain/src/cheats_data.txt` é distribuído sob os mesmos termos.

## TOSEC — ano/editora embutidos (Fase 4, revisão)

`crates/domain/src/tosec_data.txt` embute um recorte do datfile SNES
"Games" do [TOSEC](https://www.tosecdev.org/) (The Old School Emulation
Center), gerado por `scripts/gen_tosec_data.py`. Só duas informações são
guardadas por CRC32: **ano** e **editora** — extraídas do nome que o
TOSEC dá a cada jogo (o formato usa parênteses, ex.
`"Chrono Trigger (1995)(Square)(US)"`), não copiadas do dat de outra
forma. O TOSEC não tem campos `<year>`/`<publisher>` próprios como um dat
Logiqx/No-Intro — o nome catalogado É a única fonte dessas duas datas.

Diferente da base de cheats acima, o TOSEC **não publica uma licença
explícita** para o conteúdo dos seus datfiles (o GPL mencionado no site é
da ferramenta de CMS Joomla, não dos dados). Por isso, só os dois fatos
nus (um ano, um nome de editora) são embutidos — nunca o nome catalogado
do TOSEC nem sua descrição completa; o título mostrado na estante e no
painel do app continua vindo do cabeçalho da própria ROM ou de um DAT
No-Intro opcional, exatamente como antes. Um DAT No-Intro do usuário, se
carregado, sempre tem prioridade sobre esse ano/editora embutido quando
os dois concordam em ter a mesma informação (`catalog.rs::info_lines`).

**Cobertura ampliada via DAT-o-MATIC (No-Intro), sem embutir nada dele.**
Um dump específico (ex. uma revisão "(Rev 1)") às vezes não bate com
nenhuma entrada catalogada pelo TOSEC por CRC32, mesmo quando o TOSEC
claramente conhece o jogo sob outro dump. `scripts/gen_tosec_data.py`
aceita opcionalmente o dat oficial do SNES do
[No-Intro](https://datomatic.no-intro.org/) (baixado manualmente pelo
site — sem link direto, mesma situação de sempre) só para ler a relação
`id`/`cloneofid` de cada `<game>` — "estes CRC32s são revisões/regiões do
mesmo jogo" — e propagar o ano/editora já extraído do TOSEC para outros
CRC32s da mesma família que o TOSEC não catalogou sozinho. Nenhum nome,
descrição ou outro texto do No-Intro é lido para o arquivo final; o valor
gravado continua sendo 100% o ano/editora que o TOSEC forneceu para
algum membro da família, só aplicado a mais hashes.



## Efeitos sonoros do console (Pixabay)

Os sons de inserir/ejetar cartucho e ligar/desligar/resetar (`crates/app/src/
sfx/*.wav`, embutidos no binário) são recortes de efeitos do usuário
[u_fom5qo8e5o](https://pixabay.com/users/u_fom5qo8e5o-48608561/) no Pixabay,
usados sob a [Pixabay Content License](https://pixabay.com/service/license-summary/)
(grátis para uso comercial, sem atribuição exigida — os créditos aqui são por
cortesia):

- "SNES cartridge insert" — pixabay.com/sound-effects/film-special-effects-snes-cartridge-insert-296151/
- "SNES Eject" — pixabay.com/sound-effects/film-special-effects-snes-eject-296153/
- "SNES power on" — pixabay.com/sound-effects/film-special-effects-snes-power-on-296158/
- "SNES POwer off" — pixabay.com/sound-effects/film-special-effects-snes-power-off-296155/
- "SNES reset" — pixabay.com/sound-effects/snes-reset-296152/

Os arquivos foram aparados (silêncio inicial removido, fade de ~120 ms no
corte) e convertidos para WAV mono 22 050 Hz; nenhum outro ajuste.



## Marcas

"Super Nintendo", "Super Famicom", "SNES" e o trade dress do console são marcas
da Nintendo. O console na cena é "inspirado em", não uma réplica (plano §7).

## lopdf (crate Rust)

Parser de PDF usado pelo leitor de manuais (`crates/app/src/manual.rs`):
[lopdf](https://github.com/J-F-Liu/lopdf), licenciado sob **MIT** — o app
apenas extrai as imagens de páginas embutidas dos PDFs que o próprio
usuário coloca em `assets/manual/`; nada de PDF é distribuído com o app.

## pdfium (biblioteca C)

A renderização completa de páginas do leitor de manuais/revistas usa o
[pdfium](https://pdfium.googlesource.com/pdfium/) via `pdfium-render`
(crate Rust, Apache-2.0/MIT); o binário `libpdfium` não é distribuído com o
app — ele é instalado pelo jogador junto ao executável (macOS) ou já
presente no sistema, e o app cai no extrator de imagens (lopdf) sem ele.

## flate2 + miniz_oxide (crates Rust)

Descompressão dos streams `FlateDecode` dos PDFs (com teto de expansão —
ver `crates/app/src/manual.rs`): [flate2](https://github.com/rust-lang/flate2_rust)
(MIT/Apache-2.0) sobre o backend Rust
[miniz_oxide](https://github.com/Frommi/miniz_oxide) (MIT/Zlib).

## sha2, sha1, crc32fast (crates Rust)

Hashes de ROMs para identificação (No-Intro) e a
verificação de integridade SHA-256 do core snes9x baixado (ver
`crates/app/src/core_update.rs`): [RustCrypto hashes](https://github.com/RustCrypto/hashes)
(MIT/Apache-2.0) e [crc32fast](https://github.com/srijs/rust-crc32fast)
(MIT/Apache-2.0).

## zstd (crates Rust + biblioteca C)

Compressão dos blocos do contêiner `.sixt` (ver `crates/domain/src/sixt.rs`):
os crates [zstd, zstd-safe e zstd-sys](https://github.com/gyscos/zstd-rs)
(MIT/Apache-2.0) compilam a biblioteca C
[Zstandard](https://github.com/facebook/zstd) da Meta, sob licença **BSD**
(BSD-3-Clause, com partes BSD-2-Clause).

## zip (crate Rust)

Abertura de ROMs `.zip` e do pacote do core snes9x: [zip](https://github.com/zip-rs/zip2)
(MIT) — o app nunca extrai zips para o disco; o conteúdo é lido em memória.

## font8x8 (domínio público)

A ROM do Cheat Genius (`crates/app/cheat_genius/`) usa a fonte bitmap 8x8
`font8x8_basic` de Daniel Hepper (`font8x8_basic.h`, domínio público, derivada
das fontes VGA de Marcel Sondaar / IBM, também domínio público).

## Inter (SIL Open Font License 1.1)

O texto da interface (painel, estante, configurações, pausa) usa a fonte
[Inter](https://github.com/rsms/inter) v4.1 — Copyright (c) 2016 The Inter
Project Authors — sob a **SIL Open Font License 1.1**. Os arquivos
`Inter-Regular.ttf`, `Inter-SemiBold.ttf` e `Inter-Bold.ttf` vão embutidos no
binário a partir de `crates/platform/assets/fonts/`, junto com o texto da
licença (`Inter-LICENSE.txt`).

## VT323 (SIL Open Font License 1.1)

Os dígitos de visor (o relógio da sessão e os números do canal da TV) usam a
[VT323](https://github.com/google/fonts/tree/main/ofl/vt323) — Copyright 2011,
The VT323 Project Authors — sob a **SIL Open Font License 1.1**.
`VT323-Regular.ttf` vai embutida no binário a partir de
`crates/platform/assets/fonts/`, com o texto da licença (`VT323-LICENSE.txt`).

## fontdue (crate Rust)

Rasterização da Inter e da VT323: [fontdue](https://github.com/mooman219/fontdue)
(MIT/Apache-2.0/Zlib).
