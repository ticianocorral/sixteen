# SixteeN — Manual Técnico

*Compatível com a versão 3.0.x do app. Última atualização deste manual: 26/12/2026.*

Este manual explica **como o sistema funciona por dentro**, em linguagem
acessível para quem não vive de código: a arquitetura, o fluxo de dados,
os arquivos que o app cria e mexe, os mecanismos de atualização e — como
este projeto é testado por QA — **as ferramentas de diagnóstico e teste**.

Se você quer apenas usar o app, leia o
[Manual do Usuário](manual-do-usuario.md). Para o histórico de mudanças,
veja o [`CHANGELOG.md`](../CHANGELOG.md) e as notas de implementação em
`docs/fase-0.md` … `docs/fase-4.md`.

---

## Sumário

1. [Visão geral](#1-visão-geral)
2. [A analogia que explica tudo](#2-a-analogia-que-explica-tudo)
3. [Organização do código](#3-organização-do-código)
4. [O ciclo de vida do app](#4-o-ciclo-de-vida-do-app)
5. [Como uma ROM vira jogo](#5-como-uma-rom-vira-jogo)
6. [A emulação e o core libretro](#6-a-emulação-e-o-core-libretro)
7. [A apresentação: gabinete, CRT e som](#7-a-apresentação-gabinete-crt-e-som)
8. [Persistência: cada arquivo do app](#8-persistência-cada-arquivo-do-app)
9. [Configuração (`sixteen.cfg`)](#9-configuração-sixteencfg)
10. [Atualizações: os três mecanismos](#10-atualizações-os-três-mecanismos)
11. [Compilar e rodar em desenvolvimento](#11-compilar-e-rodar-em-desenvolvimento)
12. [Testes e ferramentas de QA](#12-testes-e-ferramentas-de-qa)
13. [CI/CD e releases](#13-cicd-e-releases)
14. [Scripts auxiliares](#14-scripts-auxiliares)
15. [Decisões de projeto e armadilhas conhecidas](#15-decisões-de-projeto-e-armadilhas-conhecidas)

---

## 1. Visão geral

O SixteeN é um **emulador de Super Nintendo** cuja interface é um
console inteiro desenhado na tela (gabinete, TV de tubo com filtro NTSC,
painel de chaves, estante de cartuchos). É escrito em **Rust**, roda em
macOS, Windows e Linux, e se distribui como app de mesa (DMG, zip,
AppImage e Flatpak).

Princípios de projeto que explicam quase todas as decisões:

1. **Portátil e sem banco de dados.** Nada de instalação ou registro no
   sistema: o app vive em uma pasta (arquivos planos: JSON, TOML, TXT,
   PNG). Migrar = copiar a pasta.
2. **Sem raspagem online de metadados.** Ano, editora, região, nota da IGDB
   e tempos do HowLongToBeat vêm de uma tabela embutida no binário, por
   CRC32; um DAT No-Intro local, opcional, dá os nomes canônicos. A rede só
   é usada para baixar o núcleo, o DAT e as atualizações.
3. **O app não distribui conteúdo de jogo.** A ROM é do usuário; o core
   (snes9x) é baixado pelo próprio usuário pela interface. Por isso os
   pacotes de release não incluem nem um nem outro.
4. **Mouse ou gamepad** para operar; teclado existe para jogar e para
   digitar texto. A interface é um desenho próprio, sem toolkit — todo
   botão é um retângulo com teste de clique feito à mão.

---

## 2. A analogia que explica tudo

O sistema foi desenhado imitando um console real, e o código acompanha a
metáfora:

| No console de verdade | No SixteeN | Onde vive no código |
|---|---|---|
| A TV de tubo + o móvel | A janela desenhada: CRT, painel, estante | `crates/platform` (SDL3 desenha tudo) |
| A placa-mãe que roda o jogo | O **core** `snes9x` (um "chip" que o app carrega em tempo real) | `crates/emulation` |
| O cartucho | O `.sixt` ou a ROM solta e sua identidade (hash, nome, capa) | `crates/domain` |
| A pessoa ligando o console | A lógica do app: telas, menus, fluxos | `crates/app` |

Dois detalhes que valem ouro para entender o resto:

- O app **não sabe emular SNES**. Ele carrega em tempo de execução
  (via `dlopen` — a mesma mecânica de "encaixar um chip") um arquivo
  `snes9x_libretro.dylib/.dll/.so` que faz o trabalho pesado. Esse padrão
  se chama **libretro**: um contrato de funções que qualquer emulador pode
  implementar e qualquer frontend pode usar.
- Tudo que o usuário vê **não é um vídeo**: cada frame do jogo é
  processado (filtro NTSC + deformação de tubo) e redesenhado, e a
  interface inteira (botões, estante, caderno) é desenhada por código,
  quadro a quadro.

---

## 3. Organização do código

É um **workspace Cargo** com 5 *crates* (as "caixas" de código Rust; pense
nelas como módulos/bibliotecas). A versão é única para todo o workspace —
hoje **3.0.1** — e as dependências apontam **só para baixo**:

```
                sixteen-app   (binários + lógica de aplicação)
               /       |       \
              /        |        \
     emulation     platform     domain
                       |
                       |
            (ntsc — filtro NTSC, crate folha usado pela platform/app)
```

| Crate | Nome do pacote | Responsabilidade | Depende de |
|---|---|---|---|
| `crates/app` | `sixteen-app` | Os binários, as telas (idle, estante, álbum, configurações), o laço de jogo (`runner`), o Cheat Genius, atualizações | todos abaixo |
| `crates/domain` | `sixteen-domain` | Identificar ROMs (hashes), o contêiner `.sixt`, catálogo da estante, nomes No-Intro, tabela de infos, banco de cheats, gravação atômica | nada do app |
| `crates/emulation` | `sixteen-emulation` | Carregar o core libretro em runtime e conversar com ele (frames, áudio, saves, cheats) | nada (nem SDL) |
| `crates/platform` | `sixteen-platform` | SDL3: janela, desenho do gabinete/CRT, áudio, mouse/teclado/controle | `ntsc` |
| `crates/ntsc` | `sixteen-ntsc` | O filtro de TV antiga (blargg `snes_ntsc` vendorizado) | nada |

**Os binários** saem de `crates/app/src/bin/`:

- **`sixteen`** — o app completo (o que o usuário abre; o único nos pacotes
  de macOS e Linux).
- **`sixt`** — monta, edita, lista, confere e extrai arquivos `.sixt` (§5).
- **`migrar-2`** — transforma uma biblioteca da 1.x em `.sixt`. Sem
  argumentos só mostra o plano; `--aplicar` migra.
- **`emu-run`** — emulador puro para desenvolvimento: roda uma ROM solta
  sem estante nem catálogo (`emu-run --core <arquivo> --rom <jogo.sfc>`).
- **`selector`** — a estante sozinha, para testá-la isolada; ao escolher
  um jogo, imprime o caminho da ROM no terminal e sai.
- **`chave-update`** — gera o par de chaves que assina as atualizações (§10).

**Nota de build:** mesmo em desenvolvimento o projeto compila com
otimização (`opt-level = 2/3` no `Cargo.toml` do workspace), porque o laço
de emulação é inutilizável sem otimização — não precisa de `--release`
para testar jogando. O SDL3 vem do sistema (ex.: `brew install sdl3`) ou
é compilado junto com a feature `vendored-sdl` (exige CMake), que é o que
o CI usa.

---

## 4. O ciclo de vida do app

O `sixteen` é uma **máquina de estados** simples:

```
abertura ──► IDLE (tela inicial) ──"Estante de games"──► ESTANTE
                ▲   │                                      │
                │   └── "Configurações" ──► CONFIGURAÇÕES  │ escolheu jogo
                │                                          ▼
                └──────── EJETAR ──────────────── JOGO (console ligável)
```

No arranque, antes de qualquer janela, o app:

1. Migra dados de layouts antigos (o app já se chamou SNES Xperience e
   pastas mudaram de lugar; as migrações são idempotentes — rodam sempre e
   não fazem nada se já estiverem feitas).
2. Aplica um **pacote de atualização pendente** na pasta `update/`, se
   houver (rede de segurança da atualização automática).
3. Cria as pastas do app se faltam, semeia uma arte de exemplo em cada pasta
   de `assets/`, carrega `config/sixteen.cfg`, abre o catálogo (varre
   `roms/`), abre a janela única de 1280×800 e dispara em uma *thread*
   paralela a checagem de atualizações.

`sixteen --smoke` (§12) sai antes de tudo isso: nunca toca nos dados do
jogador.

Cada tela é uma função que roda seu próprio laço de frames e devolve um
enum de "para onde ir" (`IdleExit`, `Pick`, `GameExit`). Trocar de tela =
trocar de função.

**A janela é uma só.** Todas as telas — jogo, estante, configurações,
caderno, modais — são desenhadas na mesma janela, compostas pelo
"tubo CRT" (as bordas curvas e o brilho são deformação de imagem, não
elementos de janela do sistema operacional). O app abre em tela cheia por
padrão.

---

## 5. Como uma ROM vira jogo

Do arquivo no disco até o primeiro frame, este é o pipeline completo:

```
roms/Jogo (USA).sixt        (ou .sfc, .smc, .zip…)
   │  1. VARREDURA (ao abrir o app ou clicar "atualizar")
   │     caminha por roms/ (aceita subpastas, ignora links simbólicos).
   │     Do .sixt só lê o índice e o bloco da ROM; do .zip, a ROM de dentro
   ▼
hashes CRC32 + SHA1 (sempre DESCARTANDO o cabeçalho de 512 bytes
   │  que algumas copiadoras adicionam)
   │  (o resultado é lembrado em config/hashcache.json, por
   │   caminho + tamanho + data — um arquivo inalterado não é re-hasheado)
   ▼
   │  2. CATÁLOGO (config/library.json, chaveado por SHA1)
   │     guarda por jogo: quando foi adicionado, última vez jogado,
   │     contagem de partidas, favorito e título customizado
   ▼
   │  3. NOME DE EXIBIÇÃO — nesta ordem de prioridade:
   │       título customizado  →  nome do DAT No-Intro (por CRC32)
   │       →  nome interno do cabeçalho SNES  →  nome do arquivo
   │     INFOS por CRC32: ano, editora, região, nota e HowLongToBeat
   │     (tabela embutida; o DAT ganha em ano/editora quando traz o campo)
   ▼
   │  4. ESTANTE mostra a caixa (de dentro do .sixt, ou assets/cover/)
   ▼
   │  5. CHEAT GENIUS (se ligado): uma ROM própria roda no core e devolve
   │     os códigos escolhidos (§6)
   ▼
   │  6. JOGO: bytes da ROM vão para o core (retro_load_game)
   │     + SRAM anterior é reinjetada (saves/<nome>/sram.srm)
   │     + os cheats escolhidos são aplicados
   ▼
frames de vídeo (RGB) ──► filtro do visual ──► deformação CRT ──► TV
soma de áudio (S16)   ──► fila de áudio SDL ──► caixa de som
```

### O contêiner `.sixt`

Um arquivo por jogo, com a ROM, a arte, o manual e as infos. O formato vive
em `crates/domain/src/sixt.rs` (inteiros em little-endian):

| Parte | Conteúdo |
|---|---|
| Cabeçalho (16 bytes) | `SXTN`, versão, flags, tamanho e CRC32 do índice |
| Índice | por bloco: tipo, compressão, nome, posição, tamanho guardado e real, CRC32 do conteúdo |
| Blocos | `manifest.json`, a ROM (sem cabeçalho de copiadora, em zstd), a arte do cartucho, os assets (caixa, logo, contracapa, manual, `infos.json`) e o preset do emulador |

- Abrir lê só o cabeçalho e o índice; cada bloco é lido sob demanda e
  conferido pelo CRC32. Há tetos de tamanho por tipo de bloco, para um
  arquivo malformado não esgotar a memória.
- **O app só lê o `.sixt`.** Saves, notas e cheats ficam fora, em
  `saves/<jogo>/` e `notes/<jogo>/`.
- O resto do código trata o que está dentro como um caminho virtual
  (`Aladdin (USA).sixt/box.png`), resolvido em `sixt_src.rs`.
- O botão **"Criar .sixt"** da estante e o `migrar-2` usam o mesmo código
  (`migrar.rs`): montam o arquivo, releem, conferem que a ROM é idêntica e só
  então movem a ROM solta para `backup-2.0/roms/`.

```bash
sixt pack "Jogo (USA).sfc" --cover cartucho.png --add box.png=capa.png \
          --add manual.pdf=manual.pdf
sixt list "Jogo (USA).sixt"      # o que tem dentro
sixt verify roms/*.sixt          # confere os CRC32
sixt extract "Jogo (USA).sixt" pasta/
sixt infos "Jogo (USA).sixt"     # grava as infos da tabela embutida
```

### Pontos finos que costumam gerar dúvida em teste

- **A chave de tudo que é "por jogo" (saves, notas, cheats) é o nome do
  arquivo sem extensão** — não o título bonito do catálogo. Por isso trocar
  `Jogo.sfc` por `Jogo.sixt` não perde nada, e o botão "Renomear ROMs" move
  saves/notas/artes junto com o arquivo.
- **O catálogo sobrevive a renomeações** porque é chaveado por SHA1
  (conteúdo), não por nome.
- Um `.zip` nunca é descompactado no disco: a ROM é extraída em memória a
  cada uso.
- Arquivos ilegíveis, ROM solta ou `.zip` com mais de 64 MB e ROM de dentro
  de um `.zip` com mais de 32 MB não derrubam a varredura: são registrados no
  log e pulados.

---

## 6. A emulação e o core libretro

### O contrato libretro

Libretro é uma interface padronizada entre emuladores ("cores") e
frontends. O core snes9x é uma biblioteca comum (`.dylib` no macOS,
`.dll` no Windows, `.so` no Linux) que exporta funções com nome fixo.
O crate `emulation` carrega esse arquivo em runtime com `libloading`
(que por baixo usa `dlopen`/`LoadLibrary`) e resolve **24 símbolos** — os
mais importantes:

| Função do core | O que faz |
|---|---|
| `retro_init` / `retro_deinit` | liga/desliga o "chip" |
| `retro_load_game` / `retro_unload_game` | coloca/tira a ROM |
| `retro_run` | avança **um quadro** do jogo |
| `retro_reset` | botão Reset |
| `retro_serialize` / `retro_unserialize` | save state (a "foto" do instante) |
| `retro_get_memory_data` | acesso direto à memória: SRAM (save de bateria) e RAM do sistema |
| `retro_cheat_set` | aplica um cheat (Game Genie etc.) |
| `retro_set_video_refresh` / `retro_set_audio_sample_batch` / `retro_set_input_state` | registra os *callbacks* por onde o core **entrega** vídeo/áudio e **pergunta** o estado dos controles |

A conversa é invertida: o app registra funções de retorno (*callbacks*) e,
a cada `retro_run`, o core chama de volta — "aqui está o frame", "aqui
está o áudio", "o jogador 1 está apertando A?". É por isso que o app
consegue desenhar o frame com o próprio filtro NTSC: ele recebe o frame
cru e faz o que quiser com ele. (O filtro interno do snes9x fica
explicitamente desligado via a opção `snes9x_blargg = disabled`.)

### O laço de um quadro (o coração do app, em `runner.rs`)

Enquanto o console está **ligado**, a cada volta do laço:

1. Lê mouse/teclado/controles (SDL) e preenche a matriz de botões das 2
   portas de controle.
2. Chama `core.run()` → o core devolve frame + áudio.
3. O áudio entra numa fila com limite (~0,15 s) que **paca o laço** — é o
   áudio que define a velocidade do jogo, não um timer.
4. O frame passa pelo filtro do visual escolhido (§7) e vai para o tubo.
5. A cada ~10 s (600 quadros), a SRAM é gravada em disco, se mudou.

### O Cheat Genius (`genius.rs`)

É uma **ROM de SNES própria** (fonte em `crates/app/cheat_genius/`, montada
por `scripts/build_cheat_genius.sh` e versionada) que roda no core antes do
jogo, como um acessório de trapaça dos anos 90:

1. O app escreve a lista de códigos numa "caixa de correio" na memória
   (WRAM) do console emulado e liga a ROM.
2. O jogador liga, desliga, digita ou apaga códigos.
3. A ROM avisa que terminou; o app lê o resultado, descarrega a ROM, carrega
   o jogo e aplica os códigos com `retro_cheat_set`.

Volta a aparecer a cada **RESET**. Com `cheat_genius = false`, o jogo abre
direto e sem cheats; as escolhas continuam salvas.

### Mau contato (`contato.rs`)

Opcional. Ao encaixar o cartucho, há uma chance (1 em 15 no "raro", 1 em 5 no
"anos 90") de o POWER dar tela preta, lixo de tiles, abertura travada ou
gráficos embaralhados, até ejetar, soprar e inserir de novo. O jogo e os
saves não são tocados.

### As chaves do console



- **Power off** salva a SRAM, congela o cronômetro de sessão e suspende o
  core na memória. **Power on** retoma do mesmo ponto sem recarregar
  nada (enquanto o processo viver).
- **Reset** reinicia o jogo — passando de novo pelo Cheat Genius, se ligado.
- **Eject** só é aceito desligado (no desenho, o botão "trava") e devolve
  o controle para a tela inicial.

---

## 7. A apresentação: gabinete, CRT e som

Tudo é desenhado pelo crate `platform` sobre o SDL3 (GPU), nos módulos de
`crates/platform/src/cabinet/` (o "gabinete"). Não há toolkit de interface:
cada botão é um retângulo desenhado que se registra numa lista de áreas
clicáveis (*hit-testing*) refeita a cada frame. Por isso os mesmos botões
existem com ids (`PanelButton::Power`, `ShelfButton::Settings`…) e são as
"handles" dos testes de interface.

| Módulo | O que desenha |
|---|---|
| `mod.rs`, `geometry.rs` | a janela, as proporções e as malhas curvas |
| `chrome.rs`, `chin.rs`, `controls.rs` | a moldura da TV, os botões de janela, o queixo e suas setas de atualização |
| `tv.rs`, `looks.rs`, `rf.rs` | o menu de imagem, o burn-in, os visuais da tela e a interferência do canal 4 |
| `panel.rs`, `panel_game.rs`, `panel_shelf.rs`, `panel_art.rs` | o painel lateral, o console e o cartucho |
| `pause.rs`, `modal.rs`, `osk.rs`, `blow.rs` | o caderno, os diálogos, o teclado na tela e a cena de soprar |
| `ui_font.rs`, `ui_shapes.rs`, `text.rs` | letras e formas |

Componentes visuais que valem conhecer:

- **Tubo CRT:** o frame do jogo é aplicado numa **malha 3D curvada** (warp),
  com vinheta e brilho de vidro; a estática "fora do ar" é um ruído gerado em
  tempo real.
- **Visual da tela** (`looks.rs`): o sinal (`screen_look`) e as linhas
  (`screen_lines`) são escolhas separadas. O padrão é o **RF**, um ajuste
  próprio do app sobre o blargg NTSC ("composite mais suave e ruidoso: o
  visual de antena").
- **Painel do jogo** (`panel_game.rs`), de cima para baixo: logo, comandos,
  notas fixadas, console e, no rodapé, a sessão à esquerda e o aviso dos
  cheats à direita.
- **Logos escuras** (`logo.rs`): a que sumiria no fundo preto ganha um
  contorno claro. A escuridão é medida numa cópia reduzida; as legíveis não
  mudam.
- **Fontes:** **Inter** no painel e nas telas, **VT323** nos visores (relógio
  da sessão, número do canal), ambas rasterizadas sob demanda. As telas que
  ainda não passaram pelo acabamento novo usam um bitmap embutido (Noto Sans
  Mono).
- **Alta resolução:** a janela pede a densidade real do monitor (Retina).
- **Estante:** um móvel dentro do tubo, em cinco temas (`shelf_theme`), com as
  caixas em pé. As capas são decodificadas em segundo plano e as miniaturas
  ficam em `cache/art/`. Jogo sem arte vira um cartucho com etiqueta escrita
  à mão.
- **Caderno e modais:** desenhados dentro da TV, por cima do jogo.
- **Áudio:** dois caminhos — o áudio **do jogo** (fila S16 na taxa que o
  core declarou) e **foleys do console** (sons curtos: inserir,
  ejetar, power, reset). Sem dispositivo de áudio, o jogo segue mudo.
- **Idioma:** cada texto é escrito nas duas línguas no próprio código, com
  `tr!("inglês", "português")` (`tr.rs`). O padrão é inglês.
- **Entrada:** teclado mapeia só a porta 1 de jogo (padrão: setas, Z=B,
  X=A, A=Y, S=X, Q=L, W=R, Enter=Start, Shift dir.=Select); controles
  USB/Bluetooth ocupam as 2 portas, com hotplug e um
  mapa por controle. Todo o resto da interface
  é mouse + gamepad (A confirma, B volta). Digitação por teclado só
  existe nos campos de texto (anotações, busca), que o controle também
  preenche pelo teclado na tela. O
  **código Konami** (↑↑↓↓←→←→BA) é escutado apenas na tela inicial e liga
  o modo dev para a sessão.

---

## 8. Persistência: cada arquivo do app

Raiz por sistema (definida em `crates/app/src/dirs.rs`):

| SO | Raiz |
|---|---|
| macOS | `~/Library/Application Support/SixteeN` |
| Windows | pasta do executável |
| Linux | `$XDG_DATA_HOME/SixteeN` (padrão `~/.local/share/…`; no Flatpak, `~/.var/app/io.github.ticianocorral.sixteen/data/SixteeN`) |

No macOS a raiz já foi `~/Documents/SixteeN`. Saiu de lá porque o iCloud
Drive sincroniza Documentos e podia travar a leitura da ROM no meio do jogo.

```
<raiz>/
├── roms/                      jogos (.sixt, .sfc .smc .fig .swc .bs .st .bin, .zip)
│                              (subpastas são varridas)
├── core/
│   └── snes9x_libretro.*      o core (dylib/dll/so), baixado pela UI
├── assets/                    arte das ROMs SOLTAS — nome do arquivo = nome da ROM sem
│   │                          extensão (o .sixt traz a sua dentro)
│   ├── cover/<rom>.png|jpg    a caixa
│   ├── logo/<rom>.*           logo do painel
│   ├── cartridge/<rom>.*      cartucho do slot
│   ├── backcover/<rom>.*      contracapa
│   ├── manual/<rom>.pdf       manual escaneado (leitor da estante)
│   ├── manual/<rom>/          …ou uma imagem por página (001.jpg, 002.jpg…)
│   ├── console.png            (opcional) troca o logo do console
│   └── console-tag.png        (opcional) troca o wordmark do slot
├── saves/<nome da ROM>/       um diretório por jogo
│   ├── sram.srm               SRAM de bateria (o save do próprio jogo)
│   ├── 0.state … 9.state      save states (bytes crus do core)
│   ├── cheats.txt             cheats do banco ligados (0 ou 1 por linha)
│   ├── custom_cheats.txt      códigos digitados pelo jogador
│   └── playtime.txt           segundos totais com o console ligado (texto)
├── notes/<nome da ROM>/
│   ├── 01.png … 15.png        álbum de prints
│   ├── 01.txt … 15.txt        notas de texto (máx. 120 caracteres; as antigas, mais
│   │                          longas, continuam inteiras)
│   └── slots.json             metadados: o que está fixado, legenda do print
├── config/
│   ├── sixteen.cfg            preferências (TOML — ver §9)
│   ├── nointro.dat            DAT No-Intro (XML Logiqx ou clrmamepro)
│   ├── library.json           catálogo persistido (por SHA1: favorito,
│   │                          partidas, título custom, datas)
│   └── hashcache.json         cache de hashes (por caminho+tamanho+mtime)
├── cache/                     miniaturas da estante (pode apagar: o app refaz)
├── backup-2.0/                ROMs soltas que viraram .sixt
├── update/                    pacote de atualização baixado, pendente de aplicar
└── crash.log                  o último travamento, se houve
```

Regras gerais:

- **Gravação atômica** (`fsutil.rs`): SRAM, states, notas e configuração vão
  para um `.tmp`, descem ao disco e entram por rename. Uma queda no meio não
  deixa arquivo pela metade.
- **Um save que existe mas não pôde ser lido nunca é sobrescrito:** a sessão
  grava ao lado, em `sram-sessao-sem-leitura.srm`, e o app avisa.
- **`sixteen.cfg` quebrado não impede o app de abrir:** vai para
  `sixteen.cfg.bad` e um novo é criado com os padrões. Um caminho dado por
  `--config` ou `SIXTEEN_CONFIG`, ao contrário, dá erro.
- Apagar `library.json` perde favoritos, títulos e datas; apagar
  `hashcache.json` só custa refazer os hashes.

**Formatação de tempo:** `playtime.txt` guarda segundos crus (texto); a
estante formata ("nunca", "menos de 1min", "37min", "2h 05min"). O
cronômetro "sessão" do painel conta só o tempo com o console ligado e é
somado ao total ao sair do jogo.

**Manual em PDF:** nos pacotes publicados, o leitor extrai **a maior imagem
embutida de cada página** (é como manuais escaneados vêm); página só de texto
aparece como "não disponível". Se houver uma biblioteca **pdfium** em
`lib/libpdfium.dylib` na raiz do app, ao lado do executável ou no sistema, ela
desenha a página inteira. (`manual.rs`, com `lopdf` + `image` e
`pdfium-render`.)

---

## 9. Configuração (`sixteen.cfg`)

Arquivo TOML de texto em `config/sixteen.cfg`. A tela de Configurações
grava nele a cada mudança; nada de "Aplicar". Chaves:

| Chave | Padrão | O que é |
|---|---|---|

| `fullscreen` | `true` | abrir em tela cheia |
| `check_updates_on_start` | `true` | checar atualizações ao abrir |
| `lang` | `en` | idioma: `en` ou `pt` |
| `hiss_on_static` | `false` | chiado de fundo na estática |
| `cheat_genius` | `true` | a tela de cheats ao ligar o jogo |
| `bad_contact` | `off` | mau contato: `off`, `rare` ou `90s` |
| `blow_mic` | `false` | soprar no microfone de verdade |
| `shelf_theme` | `wood` | o móvel: `wood`, `metal`, `hifi`, `memphis` ou `arcade` |
| `night_pick` | `false` | o botão "sugestão" na estante |
| `screen_look` | `rf` | o sinal: `rf`, `composite`, `svideo`, `pvm`, `trinitron`, `lcd` ou `mono` |
| `screen_lines` | `auto` | linhas e máscara: `auto`, `off`, `light`, `pvm`, `grille` ou `grid` |
| `tv_picture` | `[50, 50, 50, 50]` | brilho, contraste, cor e nitidez (0–100) |
| `tv_speaker` | `false` | som pelo alto-falante da TV (mono) em vez do 3 em 1 |
| `flyback_whine` | `false` | o apito de ~15 kHz do tubo |
| `burn_in` | `false` | marca o HUD no tubo depois de horas |
| `[keyboard]` / `[gamepad]` / `[gamepad2]` | — | remapeamento dos botões de jogar: teclado, controle 1 e controle 2 (ação → tecla SDL / botão SDL) |

Ordem de resolução do arquivo: flag `--config` → variável de ambiente
`SIXTEEN_CONFIG` → `config/sixteen.cfg` (criado com padrões se
faltando). Chaves de versões antigas (`runahead`, `ra_*`) são ignoradas. No
macOS e no Linux o arquivo fica com permissão 0600.

---

## 10. Atualizações: os três mecanismos

Todos seguem o mesmo princípio: **nunca atrapalhar o usuário** — checagem
silenciosa em thread, resultado vira uma setinha verde no queixo da tela
inicial, e falha de rede é silenciosa.

### 1. O próprio app (`update_check.rs`, `update_sig.rs`)
Consulta `api.github.com/repos/ticianocorral/sixteen/releases/latest`,
compara versões por inteiro (`1.2.10 > 1.2.9`; uma beta vem antes da final) e
baixa o pacote da plataforma para `update/`.

**A atualização é assinada.** O release publica `SHA256SUMS` e
`SHA256SUMS.sig` (ed25519). O app só oferece um pacote cujo hash está num
`SHA256SUMS` assinado pela chave embutida nele (`update_pubkey.txt`), e
confere de novo antes de aplicar. A chave privada existe só como segredo do
GitHub Actions.

A aplicação acontece **na tela de update** (o botão vira "reiniciar agora")
ou, como rede de segurança, **no próximo arranque** (desiste depois de 3
falhas). Mecânica por plataforma:

- **macOS:** monta o DMG (`hdiutil`) e copia o `.app` por cima do atual
  (`ditto`). O processo vivo continua rodando do inode antigo.
- **Linux/AppImage:** copia para um temporário e entra por **rename**
  atômico (sobrescrever in-place um AppImage montado em FUSE corrompia a
  leitura — corrigido na 1.1.4).
- **Flatpak:** sem auto-update do app; quem atualiza é o próprio Flatpak.
- **Windows:** sem auto-update; a tela orienta a baixar do release.

### 2. O núcleo snes9x (`core_update.rs`)
Cada versão do app traz embutido o **SHA-256 do núcleo homologado** para cada
plataforma (`CORE_ASSETS`). O download vem de uma release fixa do próprio
repositório (`CORE_ASSET_TAG`), não mais do nightly do libretro, e só é
instalado se o hash bater. A instalação é por **rename atômico** —
sobrescrever o `.dylib` em uso derruba o app no macOS (corrigido na 1.1.3).

**Quando a seta acende:** quando o núcleo instalado é diferente do homologado.
É uma comparação local, sem rede; atualizar sempre apaga a seta. Um núcleo
posto à mão em `core/` funciona, mas a seta fica acesa.

Para homologar um núcleo novo: `packaging/prepare-core-asset.sh`, subir os
zips numa release e apontar `CORE_ASSETS` e `CORE_ASSET_TAG` para ela.

### 3. O DAT No-Intro (`dat_update.rs`)
Baixa o DAT do mirror oficial do libretro-database, valida o cabeçalho
(clrmamepro ou XML) e instala com `.part` + rename em
`config/nointro.dat`.

### Bônus: renomear ROMs (`rom_rename.rs`)
Ação manual (Configurações → sistema) que casa cada ROM pelo **CRC32** no
DAT e renomeia o arquivo para o nome canônico No-Intro, **movendo junto**
`saves/<antigo>/`, `notes/<antigo>/` e as artes em `assets/`. Falhas
individuais são puladas com aviso; ROM já canônica vira "nothing to do".

---

## 11. Compilar e rodar em desenvolvimento

Pré-requisitos: Rust estável (`rust-toolchain.toml` fixa a versão) e SDL3
do sistema (`brew install sdl3` no macOS; no Linux, os pacotes de dev do
SDL3) — ou CMake para usar `vendored-sdl`.

```bash
# o app completo
cargo run --bin sixteen

# com overrides pontuais (todas opcionais)
cargo run --bin sixteen -- \
  --core ~/caminho/snes9x_libretro.dylib \
  --config ~/outro.cfg --save-dir DIR --system-dir DIR --notes-dir DIR \
  --order name|shelf

# emulador puro, sem estante (bom para isolar problemas de emulação)
cargo run --bin emu-run -- --core <core> --rom <jogo.sfc> \
  [--shot tela.bmp --shot-frame 180]

# só a estante (imprime a ROM escolhida e sai; --frames N limita os quadros)
cargo run --bin selector -- [--order name] [--theme metal] [--shot tela.bmp]

# montar e conferir contêineres; migrar uma biblioteca da 1.x
cargo run --bin sixt -- help
cargo run --bin migrar-2 -- [--aplicar]

# sondar um core sem ROM (nome/versão/extensões)
cargo run -p sixteen-emulation --example probe -- <core>
```

Variáveis de ambiente:

| Variável | O que faz |
|---|---|
| `SIXTEEN_CORE` | caminho do núcleo |
| `SIXTEEN_CONFIG` | caminho do `sixteen.cfg` |
| `SIXTEEN_LANG` | força o idioma (`en` ou `pt`), acima da configuração |
| `RUST_LOG` | nível de log |
| `SIXTEEN_TRACE=1`, `SIXTEEN_PERF` | diagnóstico de desempenho (§12) |
| `SIXTEEN_MAU_CONTATO=1` | força o mau contato |
| `SIXTEEN_BURN_RAPIDO=N` | acelera o burn-in N vezes |
| `SIXTEEN_DEBUG_GENIUS=1` | abre o Cheat Genius nas capturas do `emu-run` |

No macOS, `scripts/install-macos.sh` compila e instala em
`/Applications/SixteeN.app` (assinatura ad-hoc) — o caminho rápido
"compilar e testar no meu Mac".

---

## 12. Testes e ferramentas de QA

### Suíte de testes

```bash
# exatamente o que o CI roda
cargo test --workspace --features sixteen-platform/vendored-sdl

# testes de rede reais (marcados #[ignore], rodam só sob pedido)
cargo test -p sixteen-app --lib -- --ignored
```

Cobrem: identificação de ROM (cabeçalho, hashes), o `.sixt` (inclusive
arquivos malformados), a migração para a 2.0, catálogo (ordens,
títulos), DAT (XML e clrmamepro), cheats (inclui **regressões de
segurança**: códigos com placeholder ou acima de 96 caracteres são
excluídos na geração porque estouravam um buffer no core), config
(roundtrip), remapeamento e atualizações (comparação de
versões, assinatura, instalação atômica).

### Regressão visual (golden images)

`crates/app/tests/visual/` renderiza 11 cenas headless
(gabinete: caminho 2D, gameplay com a TV ligada e desligada, estática, inserção do
cartucho, pausa, modal; estante: madeira, metal, filtrada, histórico) e
compara cada uma com o PNG em `crates/app/tests/visual/golden/`, no
estilo do `toHaveScreenshot` do Playwright. Roda dentro do
`cargo test --workspace` do CI.

```bash
cargo test -p sixteen-app --test visual              # todas
cargo test -p sixteen-app --test visual -- shelf     # filtro por nome
scripts/update-goldens.sh [filtro...]                # regerar goldens
# (= SIXTEEN_UPDATE_GOLDENS=1 cargo test -p sixteen-app --test visual)
```

- **Tolerância:** um pixel conta como diferente se algum canal RGB muda
  mais que 16; a cena falha com mais de 10 pixels diferentes (troca de
  uma letra ≈ 25 px). Ajustável por cena em `scenes.rs`.
- **Determinismo:** só compara no **Linux**, com SDL em
  `SDL_VIDEO_DRIVER=offscreen`, `SDL_RENDER_DRIVER=software` e
  `SDL_CPU_FEATURE_MASK=-all` (rasterizador em C escalar, sem GPU nem
  SIMD); HOME/XDG em pasta temporária, `SIXTEEN_LANG=pt`, nameplate fixa
  e ROMs/arte sintéticas. No macOS/Windows o teste se declara pulado.
- **Falhou?** `target/visual/` traz `actual/`, `expected/` e `diff/`
  (vermelho = pixel fora da tolerância). No CI isso sobe como artifact
  `visual-diff`; se a mudança é intencional, copie `actual/*.png` para a
  pasta dos goldens (é o caminho para quem não está no Linux).
- **Nova cena:** função de render em `scenes.rs`, registro em `all()`,
  e `scripts/update-goldens.sh <nome>`.

### Teste de fumaça dos pacotes

```bash
sixteen --smoke --core <core>        # [--smoke-frames N], padrão 120
```

Sobe o SDL, a janela e o núcleo, roda a ROM de demonstração embutida pelo laço
de jogo de verdade e sai com 0. Usa a configuração de fábrica e saves numa
pasta temporária. O release roda isso de dentro de cada pacote final e não
publica se um deles falhar.

### Capturas de tela automatizadas (sem clicar em nada)

Vários bins/examples desenham telas reais e gravam **BMP**:

```bash
cargo run --bin sixteen -- --debug-settings main --shot tela.bmp
cargo run --bin sixteen -- --debug-settings controls --shot tela.bmp
#   seções: controls, game, video, shelf, sistema
cargo run --bin sixteen -- --debug-idle-shot --shot tela.bmp
cargo run --bin emu-run -- --core <core> --rom <rom> \
    --shot-frame 300 --shot tela.bmp          # frame 300 do jogo
cargo run --bin emu-run -- --core <core> --rom <rom> \
    --debug-shot-modal save --shot modal.bmp
cargo run --bin emu-run -- --core <core> --rom <rom> \
    --debug-shot-pause --shot pausa.bmp
cargo run --bin selector -- --debug-history-shot --shot historico.bmp
```

### Diagnóstico ao vivo

- **Logs:** saem no **stderr**; só um travamento (panic) vai também para
  `<raiz>/crash.log`. Nível padrão
  `info`; para o detalhe todo, rode com `RUST_LOG=debug`. Para capturar:
  `…/sixteen 2> log.txt`. O log registra: carregamento de config,
  contagem de ROMs, versão do core, identificação de cada ROM (crc32,
  sha1, mapper), SRAM salva/carregada, cheats aplicados, updates aplicados, migrações.
- **Performance:** `SIXTEEN_TRACE=1` emite avisos quando uma fase do
  frame passa de ~2 ms (`poll`, `present`, atraso de pacing) — é o jeito
  rápido de localizar travadas de frame. `SIXTEEN_PERF=1` mostra o monitor de
  fps, temperatura e memória do modo dev.
- **Sintomas clássicos e onde olhar:**
  - "a seta do núcleo não apaga" → o núcleo em `core/` não é o homologado
    (§10.2); baixe pela tela de Configurações.
  - "a estante não mostra meu jogo" → o jogo pulou na varredura (log de
    aviso na varredura: ilegível, grande demais, link simbólico, `.sixt`
    corrompido ou zip sem ROM dentro). Num `.sixt`, rode `sixt verify`.
  - "perdi save ao renomear ROM" → conferir se a pasta `saves/<nome
    antigo>/` foi movida (o renomear só move quando o CRC32 casa no DAT).

### Exemplos (`examples/`) úteis para reproduzir bugs

| Exemplo | Serve para |
|---|---|
| `core_refresh_probe` (app) | reproduzir o diagnóstico de "sobrescrever dylib em uso" (histórico da 1.1.3) |
| `fav_deck_repro` (app) | reproduzir o layout da estante em 1280×800 com favoritos (histórico da 1.1.2), com cliques sintéticos |
| `strip_click_repro` (app) | repro das setas de rolagem das faixas |
| `setup_shot`, `devmode_shot`, `painel_shot`, `console_manual_shot` (app) | telas de setup, do modo dev, do painel do jogo e do manual do console |
| `site_screens_real` (app) | os prints do site, com jogos e núcleo de verdade |
| `cheat_genius_probe` (app) | roda a ROM do Cheat Genius no núcleo, sem janela |
| `manual_dump` (app) | despejar as páginas de um PDF como PNG (diagnóstico do leitor de manuais) |
| `state_check` (emulation) | sanidade de save state + SRAM: roda 600 quadros diretos vs salvar no 300 e carregar, compara os frames |
| `cart_scene` (platform) | frames da animação do cartucho |

---

## 13. CI/CD e releases

- **`ci.yml`** — a cada push/PR, matriz nos 3 sistemas: `cargo fmt
  --check`, `cargo clippy -D warnings`, `cargo build` e `cargo test`
  (sempre com `vendored-sdl`), mais um job de cobertura de testes no Linux.
- **`supply-chain.yml`** — `cargo-deny` (regras em `deny.toml`):
  vulnerabilidades, licenças e origem das dependências. Roda em PR, em `main`
  e uma vez por dia.
- **`release.yml`** — disparado por **tag `vX.Y.Z`**:
  1. compila e empacota `SixteeN-<v>-macos.dmg`, `…-windows-x86_64.zip`,
     `…-linux-x86_64.AppImage` e o `.flatpak`;
  2. abre cada pacote numa máquina limpa e roda `sixteen --smoke`;
  3. confere que os zips do núcleo homologado existem;
  4. gera e assina `SHA256SUMS`, cria o GitHub Release e anexa os 6 arquivos.

  **O core e ROMs comerciais nunca entram nos pacotes** (licença
  não-comercial do snes9x) — o README e os avisos legais explicam isso ao
  usuário.
- **`deploy-pages.yml`** — push em `main` que toque `site/**` publica a
  pasta `site/` no GitHub Pages.

Versionamento: **SemVer**, versão única no workspace (`[workspace.package]`
em `Cargo.toml`), cada release gera tag + entrada no `CHANGELOG.md`
(formato Keep a Changelog, em pt-BR).

---

## 14. Scripts auxiliares

Em `scripts/`, Python/bash de manutenção — não fazem parte do app:

| Script | O que faz |
|---|---|
| `gen_infos_data.py` | gera `infos_data.txt`, a tabela embutida por CRC32 (nome, ano, editora, região, nota e tempos), a partir de `scripts/dados/` |
| `gen_tosec_data.py`, `gen_hltb_data.py` | preparam as fontes TOSEC (ano/editora) e HowLongToBeat da tabela acima |
| `gen_cheats_data.py` | gera `cheats_data.txt` (~2,7 MB) do libretro-database; **exclui** códigos com placeholder (`X`/`?`) e códigos > 96 caracteres (regressão de segurança do `retro_cheat_set`) |
| `sync_art_with_roms.py` | mantém `assets/*/` consistentes com `roms/` (arte sem ROM vai para `assets/<tipo>-extra/` e volta se a ROM retornar) |
| `rename_art_to_nointro.py` | renomeia pastas de arte para o padrão No-Intro casando títulos normalizados |
| `build_cheat_genius.sh` | monta a ROM do Cheat Genius (precisa do `cc65`); o build do app usa a versão já montada |
| `gen_example_assets.py` | gera o jogo de demonstração e suas artes |
| `update-goldens.sh` | regera as imagens da regressão visual (Linux) |
| `install-macos.sh` | compila e instala o app em `/Applications` no macOS |

Fora de `scripts/`: `packaging/manual-console/gerar-manual.py` gera o manual do
console que abre no app, e `docs/pdf/gerar-pdfs.py` gera os PDFs de `docs/pdf/`.
Os dois usam o Chrome.

---

## 15. Decisões de projeto e armadilhas conhecidas

Coisas que pareceriam bugs mas são decisões (ou foram bugs reais, já com
regressão coberta) — leitura recomendada antes de abrir uma ocorrência:

1. **Instalação sempre atômica (`.new` + rename).** Tudo que sobrescreve
   arquivo em uso — core, AppImage, app do macOS — entra por rename.
   Sobrescrever biblioteca/binário mapeado derruba o processo (macOS
   SIGKILL) ou corrompe a leitura (AppImage/FUSE).
2. **Ejetar é privilégio do console desligado.** O clique com console
   ligado é propositalmente ignorado (com um "clunk" de trava).
3. **Saves, notas e cheats são chaveados pelo nome do arquivo da ROM.**
   Renomear a ROM por fora do app "desconecta" o progresso. O botão de
   renomear existe exatamente para mover tudo junto.
4. **Cheats do banco são pré-filtrados.** Códigos com valor variável ou
   muito longos não existem no banco (risco de estourar buffer no core);
   um jogo pode legítimamente não ter cheats.
5. **A seta de update do núcleo não acompanha o snes9x upstream.** Ela
   compara com o núcleo homologado da versão do app (§10.2).
6. **O modo dev (Konami) é efêmero**: vale só para a sessão, nada é
   persistido.
7. **Links simbólicos em `roms/` são ignorados.** A varredura só aceita
   arquivos de verdade.
8. **Criar um `.sixt` nunca apaga a ROM.** Ela vai para `backup-2.0/roms/`;
   se ficasse em `roms/`, o jogo apareceria duas vezes.
9. **Um jogo por vez.** Só existe um cartucho no slot: ejetar é o caminho
    para trocar de jogo (e ejetar exige desligar).
10. **Sem logs em arquivo, por projeto** (fora o `crash.log`). Tudo vai ao
    stderr; para
    capturar, rode o binário pelo terminal com `2> arquivo.log`.

---

*Referências cruzadas: [Manual do Usuário](manual-do-usuario.md) ·
[CHANGELOG](../CHANGELOG.md) · [Avisos de terceiros](../THIRD-PARTY-NOTICES.md) ·
Plano de implementação: `docs/plano-emulador-moldura.md` e `docs/fase-0.md` … `docs/fase-4.md`.*
