# Changelog

Todas as mudanças relevantes deste projeto são registradas aqui.

O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o
versionamento segue [SemVer](https://semver.org/lang/pt-BR/). Enquanto a versão
for `0.x`, a API das crates e a interface de linha de comando podem mudar sem
aviso — só o incremento de _minor_ marca um conjunto de mudanças.

## [Não lançado]

### Alterado

- Botão **"Jogar"** no painel da estante, logo abaixo da logo. Clicar de novo
  na capa não abre mais o jogo: o clique só escolhe. No histórico é igual, com
  a logo do jogo da linha no painel. No controle, o A continua abrindo.
- Ejetar o cartucho volta para a estante, não mais para a tela inicial.

### Corrigido

- `sixteen --help` mostra a pasta de dados de hoje em cada sistema, cita o
  `.sixt` e não fala mais do run-ahead, que saiu do app.

## [3.0.1] - 2026-12-26

### Alterado

- O aviso dos cheats ligados saiu de cima do console e foi para a faixa de
  baixo do painel, à direita, só com a quantidade, sem os nomes; o visor da
  sessão ficou menor, à esquerda.
- Manual do console refeito com o visual da 3.0, em português e inglês, com o
  Cheat Genius, o mau contato e o formato `.sixt`. Os manuais do
  repositório (PDFs, texto e técnico) também foram atualizados.

### Corrigido

- As logos escuras (Mortal Kombat 3, RoboCop, FIFA 97) ganham um contorno
  claro no painel do jogo e no da estante; antes sumiam no fundo preto. As
  que já se leem bem ficam iguais.
- As logos de letra fina (Batman Forever, Stargate) apareciam com os traços
  comidos; agora saem inteiras.
- No painel da estante, as logos altas não ficam mais achatadas.

## [3.0.0] - 2026-12-22

A sala redesenhada: a TV, o painel e o console foram refeitos, mantendo a
simulação de sempre (cartucho, POWER, RESET, tubo).

### Adicionado

- **Várias notas fixadas.** Dá para fixar mais de um print e mais de uma
  anotação; o painel mostra um de cada, com setas para trocar.
- **Cheats à vista.** Logo acima do console, uma luz diz quantos e quais
  cheats estão valendo, ou que não há nenhum. No Cheat Genius ela acende na
  hora e mostra qual botão do seu controle ou teclado liga o código.
- **Cheat Genius opcional**: a tela pode ser desligada em Configurações →
  jogo; o jogo abre direto e a escolha salva continua guardada.
- Botão de maximizar ao lado de fechar e minimizar; os três aparecem em
  todas as telas, em janela e em tela cheia.
- Tela em alta densidade (Retina): textos e formas na resolução do monitor.

### Alterado

- **TV**: o mesmo vidro 4:3 em todas as telas (jogo, desligada, estante e
  configurações), imagem maior e controles maiores no queixo.
- **Painel do jogo** em nova ordem: logo, comandos, notas fixadas, console
  e tempo de sessão. Cresce até 500 px em telas altas.
- **Console** redesenhado, com o cartucho entrando no slot, POWER que fica
  na posição e RESET que volta.
- Caderno de anotações e as janelas de salvar, carregar, print e menu agora
  ficam dentro da TV, no estilo do sistema.
- Configurações, controles e estante no novo visual, com as fontes Inter e
  VT323 (SIL Open Font License).
- Anotações novas têm até 120 caracteres; as antigas maiores continuam
  inteiras.

### Corrigido

- Print fixado aparecia cortado no painel e no caderno.
- A primeira troca da opção "Tela cheia" não tinha efeito quando o app já
  abria em tela cheia.
- Minimizar não respondia em algumas telas (manual do console, sugestão da
  noite, sair).
- O painel contava os cheats salvos mesmo quando não estavam valendo.

## [2.0.0] - 2026-12-11

Primeira versão final da 2.0: um arquivo `.sixt` por jogo (ver a
2.0.0-beta, abaixo), mais o que a auditoria de
performance e segurança pediu antes do lançamento.

### Adicionado

- `sixteen --smoke`: sobe a janela, carrega o núcleo e roda a ROM de
  exemplo embutida por N quadros; o release abre cada pacote final (DMG,
  zip, AppImage, Flatpak) num runner limpo e roda o smoke antes de
  publicar.
- Regressão visual com golden images do gabinete e da estante, e cobertura
  com `cargo llvm-cov` no CI.
- Formulários de issue para bug e sugestão.
- `chave-update` (ferramenta de desenvolvimento): gera e usa a chave que
  assina os releases.

### Corrigido

- A seta de atualização do núcleo acendia todo dia: comparava o núcleo
  instalado com o último commit do snes9x, e "atualizar" reinstalava o
  mesmo build. Agora ela só acende quando o núcleo instalado difere do
  build homologado desta versão, e a checagem não usa mais a rede.
- Vazamento de memória de vídeo: toda textura recriada (capa ampliada,
  página de manual, móvel da estante, tela e ruído a cada redimensionar,
  capturas) ficava presa até fechar o app. Numa sessão medida a memória
  subia de 258 MB para 947 MB; agora fica estável.
- Capas, páginas de manual e fotos do álbum entram num cache com teto de
  256 MB; o leitor de manual libera as páginas ao fechar.
- Álbum: depois de um print novo, as miniaturas apareciam trocadas.
- Abrir um jogo lia o `.sixt` inteiro (capa, manual, fotos) só para usar a
  ROM; agora lê só o índice e a ROM. No primeiro arranque, sem cache, isso
  era a diferença entre ler ~2 GB ou ~300 MB numa biblioteca grande.
- Um `.sixt` acima de 64 MB (manual grande embutido) sumia da estante sem
  aviso.

### Alterado

- Binários de release com LTO e uma unidade de codegen; o `crash.log`
  continua com backtrace legível.
- Flatpak: um único app ID, `io.github.ticianocorral.sixteen` (o exigido pelo
  Flathub), também no bundle `.flatpak` das Releases. O ID antigo
  `dev.ticianocorral.sixteen` (domínio inexistente) foi aposentado; a
  metainfo declara a substituição (`provides`/`replaces`) e o desktop file
  traz `X-Flatpak-RenamedFrom`. Dados de quem usava o bundle antigo:
  `packaging/flatpak/migrar-de-dev-id.sh` copia
  `~/.var/app/dev.ticianocorral.sixteen/data/SixteeN` para o ID novo.
- Manifest do Flathub: os ícones 256/512/1024 eram instalados com `-t`
  apontando para o nome do arquivo, o que criava um diretório
  `….png/sixteen.png`; agora vão para o caminho certo.

### Segurança

- **Atualização assinada.** O app só aceita uma atualização cujo hash venha
  de um `SHA256SUMS` assinado (ed25519) pela chave embutida; o release
  assina, confere a própria assinatura antes de publicar e anexa
  `SHA256SUMS` e `SHA256SUMS.sig`. Antes, o hash conferido vinha da mesma
  resposta da API do GitHub que dava o arquivo. Um pacote com nome de
  versão diferente da tag é recusado (sem downgrade).
- `.sixt` hostil não derruba mais o app por falta de memória: cada tipo de
  bloco tem teto de tamanho descomprimido (e o arquivo todo, 1 GB).
- Release e CI: actions fixadas por commit, token só de leitura (escrita só
  no job que publica), tag do disparo manual validada antes de virar
  comando.
- `cargo-deny` volta a passar com as dependências da 2.0: a licença
  BSD-2-Clause (parte da biblioteca C do zstd, usada pelo `.sixt`) entra na
  lista permitida e o `serde` 1.0.229, retirado do crates.io, vai para a
  1.0.230.
- CI de supply chain com `cargo-deny` (`deny.toml`, workflow
  `supply-chain.yml`, também diário): RustSec (vulnerabilidades, yanked,
  sem manutenção), licenças permitidas e só crates.io como origem. A
  primeira passada achou e este release corrige: `url` 2.5.9
  (RUSTSEC-2026-0592), `serde_json` 1.0.157 (RUSTSEC-2026-0649/0650) e
  `pin-project-lite` 0.2.19 (0.2.17 yanked). `cargo-sources.json` do
  Flathub regenerado.

### Removido

- `dist/SixteeN-1.3.2-macos.dmg` (8 MB) saiu do repositório; `dist/` agora é
  ignorado — os pacotes vivem só nas Releases do GitHub.

## [2.0.0-beta] - 2026-12-08

### Alterado

- **2.0: um arquivo `.sixt` por jogo.** O contêiner leva a ROM (sem
  cabeçalho de copiadora, em zstd), a arte do cartucho, a capa, o logo, a
  contracapa, o manual (PDF ou páginas em imagem) e o preset do emulador,
  cada bloco conferido por CRC32. O app lê arte e manual direto de dentro
  dele. Os saves continuam fora, em `saves/<jogo>/`. ROMs soltas em
  `roms/`, com arte em `assets/`, continuam funcionando.

### Adicionado

- `sixt`: monta (`pack`), edita (`add`), lista (`list`), confere (`verify`)
  e extrai (`extract`) arquivos `.sixt`. `sixt infos` grava no `.sixt` um
  `infos.json` com ano, publisher, região, notas e tempos do HowLongToBeat
  da tabela embutida.
- Estante: jogo que ainda não é `.sixt` (ROM solta ou `.zip`) ganha o
  botão "Criar .sixt" no painel. Ele monta o arquivo com as artes e o
  manual de `assets/` e as infos da tabela embutida, em segundo plano;
  a ROM solta vai para `backup-2.0/roms/` e a estante recarrega.
- `migrar-2`: transforma a biblioteca da 1.x em `.sixt`. Sem argumentos só
  mostra o plano; `--aplicar` migra. Nada é apagado — as ROMs soltas vão
  para `backup-2.0/roms/`, e as artes e os manuais ficam em `assets/`.
- Manual em imagens: além do PDF, `assets/manual/<nome da rom>/` pode ter
  uma imagem por página (`001.jpg`, `002.jpg`...; JPEG, PNG ou BMP, em
  ordem natural), ou uma imagem só (`<nome da rom>.jpg`). Aparece na aba
  manual e abre no mesmo leitor do PDF, com a mesma navegação; só as
  páginas pedidas são decodificadas.

### Removido

- RetroAchievements: a seção "conquistas" das configurações (login,
  token, modo hardcore), o selo "RA ATIVADO" no queixo da TV, o aviso e o
  som de conquista, o botão e o progresso de conquistas na estante e o
  comando "Conquistas" no menu do jogo. Save states, cheats e run-ahead
  não têm mais bloqueio de hardcore. As chaves `ra_*` de um
  `sixteen.cfg` antigo são ignoradas, e a pasta `retroachievements/`
  pode ser apagada.

### Corrigido

- Estante: as capas em alta resolução enchiam a tela aos poucos. Agora são
  decodificadas em até 4 threads, as miniaturas ficam em cache em
  `cache/art/` (refeito sozinho quando a arte muda) e as linhas logo acima
  e abaixo da tela são carregadas antes da rolagem chegar nelas.
- Painel: o tamanho do cartucho ("megs") de um `.zip` ou `.sixt` agora é
  o da ROM, não o do arquivo inteiro.

## [1.9.0] - 2026-11-11

### Alterado

- Painel: as chaves POWER e RESET ganharam rótulos em glifos vetoriais no
  estilo da serigrafia do SNES (sans condensada, negrito e inclinada), e o
  RESET agora leva a setinha ▲ como no console. O EJETAR/EJECT usa a mesma
  fonte, e o LED de power virou um disco suave (antialiasing, degradê e
  brilho) em vez de retângulos empilhados. Os rótulos são rasterizados uma
  vez por tamanho e guardados em cache.
- TV: a tecla "CH 3-4" do queixo virou um seletor de canal giratório, com
  o 3 e o 4 impressos no plástico, a barra prateada apontando o canal e o
  "clunk" mecânico ao girar. Um clique em qualquer ponto do botão alterna.
- TV: as teclas VOL –/+, MENU e POWER passaram a ser do mesmo plástico
  escuro do seletor, com a gravação prateada; o alumínio ficou só na barra
  do seletor. O seletor ganhou o rótulo "CH", como o "VOL" do volume.

## [1.8.1] - 2026-11-05

### Alterado
- **Menos bateria no Steam Deck**: telas paradas (tela inicial, estante,
  ajustes, livro de pausa, Menu do jogo, TV desligada) caem para ~20–30
  quadros por segundo sem input e voltam a 60 no primeiro botão; janela
  minimizada pausa o jogo e não desenha; os streams de áudio fecham ou
  pausam o dispositivo quando não há som, para o PipeWire poder desligar a
  saída; a neve e o filtro NTSC não são calculados quando não aparecem.
- O descanso de tela do sistema volta a funcionar fora do jogo.
- Conectar ou desconectar um controle não conta mais como input.

### Corrigido
- Jogo que não abre (ROM sumida, ROM ou núcleo ruim) mostra um aviso e
  volta à tela inicial em vez de fechar o app; sem saída de áudio, o jogo
  roda mudo.
- Saves: um save que existe mas não pode ser lido nunca é sobrescrito — a
  sessão grava num arquivo ao lado e avisa. A checagem de update do núcleo
  não libera mais a memória do jogo em andamento.
- Controles: quem desconecta e reconecta durante a partida volta à mesma
  porta; um terceiro controle não rouba a vaga.
- RetroAchievements: conquistas desbloqueadas ficam pendentes até o
  servidor confirmar e são reenviadas no login; um token inválido não
  apaga mais conquistas da fila.
- macOS: estouro de pilha na leitura de memória do processo.
- Update: o AppImage passa a ser trocado de fato (antes nunca aplicava);
  no Windows o update automático não é oferecido.
- `sixteen.cfg` quebrado é guardado como `.cfg.bad` e o app abre com os
  padrões; um `crash.log` é gravado na raiz do app se ele cair.

### Segurança
- Update só de `github.com/ticianocorral/sixteen/releases`, com o SHA-256
  publicado conferido no download e de novo antes de aplicar; download em
  `.part` com gravação atômica; DMG e manual em PDF fora do `/tmp`.
- Limites de tamanho para ROMs zipadas, o zip do núcleo, imagens (capas,
  artes, badges, PDF) e respostas da API do RetroAchievements.
- `sixteen.cfg` (que guarda o token do RA) fica privado (0600) e as
  mensagens de erro não citam mais o conteúdo dele.

## [1.8.0] - 2026-11-04

### Adicionado
- **Sugestão da noite** (opcional): Configurações → estante → "Sugestão da
  noite" (chave `night_pick`, desligada por padrão) põe o botão "sugestão"
  no cabeçalho da estante. Sorteia um jogo com ROM presente, favorecendo os
  nunca abertos e os parados há mais tempo (e os de pouco tempo de jogo), e
  mostra um cartão com capa, título e o motivo; **A** joga, **X** sorteia
  outra, **B** fecha. Tudo no controle. Prévia headless:
  `selector --debug-night-shot`.
- **Jogo 100% no controle**: segurar **Select + Start** por ~0,8 s abre o
  "Menu do jogo" (Continuar, Salvar/Carregar estado, Print, Anotações,
  Conquistas, Reset, Desligar/Ligar, Ejetar, Sair do app) com o jogo
  congelado e sem vazar Select/Start para ele. Nos modais (salvar, carregar,
  print, conquistas) o direcional move um destaque, **A** escolhe, **B**
  cancela e **LB/RB** saltam de página; no livro de pausa, ←/→ passam os
  prints, LB/RB as anotações, **X** fixa, **Y** nomeia, **Start** escreve e
  **B** volta. Uma dica na TV avisa do acorde ao começar o jogo.
  Prévia headless: `emu-run --debug-shot-modal menu|print-pad`.
- **Visual da tela**: nova opção em Configurações → imagem e som (e a chave
  `screen_look` do `config.toml`) com sete looks — TV de antena (RF, o
  padrão e idêntico ao de antes), Composite, S-Video, RGB / PVM, Trinitron,
  LCD nítido e Preto e branco. Cada um combina um preset do filtro NTSC
  (novo: `Sharp`, sem artefatos) com scanlines, máscara de aberturas, grade
  de pixels de LCD ou brilho suave, desenhados sobre a mesma malha curva
  da imagem, e com a curvatura do tubo própria (o LCD é plano).
- **Linhas e máscara** (`screen_lines`: `auto`, `off`, `light`, `pvm`,
  `grille`, `grid`): as scanlines e a máscara passam a ser escolhidas à
  parte do sinal, então dá para ter a TV de antena (RF) com as scanlines
  do monitor RGB. `auto` (padrão) usa as do próprio visual.
- **Álbum de prints**: botão "álbum" na estante (ou **Y** no controle) que
  junta os prints de todos os jogos numa página de couro, em polaroides com
  a legenda à mão, o jogo e a data. Direcional move, **A** abre a foto
  grande, **B** volta, **L/R** filtram por jogo; também responde a mouse e
  toque. As imagens carregam em segundo plano, só as visíveis. Sem prints,
  mostra uma dica. Prévia headless: `selector --debug-album-shot --shot
  out.bmp [--notes-dir D] [--album-view] [--album-filter]`.
- **Cheat Genius**: ao ligar o console com o cartucho (e ao apertar RESET),
  uma ROM própria — carregada no mesmo core, antes do jogo — mostra uma tela
  de carregamento e lista os cheats do jogo. **A** liga/desliga, **START**
  joga com os marcados, **B** cancela e joga sem nenhum (o que estava salvo
  continua salvo). **Y** abre um teclado de códigos (Game Genie
  `XXXX-XXXX`, RAM `XXXXXXXX`, vários com `+`) para o que não está no banco;
  **X** marca um código seu para apagar. Os códigos próprios ficam em
  `saves/<jogo>/custom_cheats.txt`. Agora é o único jeito de usar cheats
  (fica de fora só no hardcore das conquistas). A tela de carga tem uma
  logo própria no clima das caixas de acessório dos anos 90 — o disco de
  quatro cores do Genius (verde, vermelho, azul e amarelo, as cores dos
  botões do Super Famicom), com os gomos acendendo um de cada vez, e
  "CHEAT GENIUS" em letras gordas, em itálico e em arco, com degradê
  amarelo → vermelho — e a lista mostra a versão pequena no topo (gerada por
  `gen_logo.py`). A ROM é original (fonte 8x8 de domínio público);
  o fonte está em `crates/app/cheat_genius/` e é montado com
  `scripts/build_cheat_genius.sh` (precisa de `cc65` só para recompilar).
- **Brilho do vidro da TV**: uma mancha de luz difusa no alto à esquerda,
  uma faixa diagonal bem fraca e um aro claro na borda, acompanhando a
  curva do tubo — ligada ou desligada.
- **Controle 2 com mapa próprio** (`[gamepad2]` no `sixteen.cfg`): cada
  controle tem os seus botões.
- **Tela de controles nova**: o controle de Super Nintendo desenhado na TV,
  com o botão escolhido marcado e o que você aperta acendendo; a primeira
  linha escolhe o que mapear — **teclado**, **controle 1** ou
  **controle 2** (com o nome do aparelho conectado). Os botões aparecem com
  o nome impresso no controle (Xbox, PlayStation ou Nintendo) e as teclas
  com nome de gente ("Seta cima", "Enter"). Novas ações: **Configurar tudo
  em sequência**, **Testar botões** e **Restaurar padrão**.
- **Fora do jogo, 100% no controle** (pensado no Steam Deck; nada exige
  Guide/Steam, L4/R4/L5/R5, trackpads nem L3/R3):
  - **Teclado na tela**: onde antes só se digitava no teclado (filtro da
    estante, usuário/chave/senha das conquistas — a senha aparece mascarada
    —, legenda de print) aparece uma grade de letras, números e símbolos
    (`@ . _ - : / +`, acentos). Direcional move, **A** digita, **X** apaga,
    **Y** alterna maiúscula/símbolos, **LB/RB** movem o cursor do texto,
    **Start** confirma, **B** cancela. Abre sozinho quando a última entrada
    foi do controle; o teclado de verdade e o do Steam (Steam+X) seguem
    funcionando e escondem a grade ao digitar.
  - **Estante**: **X** favorita, **Y** álbum, **Select** histórico,
    **Start** configurações, **LT/RT** trocam a aba do painel. Cima no topo
    da grade foca o cabeçalho (álbum, atualizar, histórico, filtro — **A**
    abre o teclado) e Direita na última coluna foca o painel lateral
    (favoritar, conquistas, capa traseira, cartucho, manual, configurações,
    voltar). Legenda de botões no pé da tela e anel lavanda no foco.
  - **Configurações**: **LB/RB** (ou LT/RT) trocam de seção, **Start** abre
    a partir da estante e da tela inicial.
  - **Tela inicial**: o direcional percorre os botões do painel, as setas
    de update e o POWER da TV (antes só o mouse ligava a TV); **A** ativa,
    **X** baixa o núcleo quando falta, **Start** abre as configurações. Na
    tela de primeira execução, Cima/Baixo escolhem núcleo, DAT ou "bora
    jogar". A tela de update do app agora também age com **A**.
  - **Controles**: a captura de um botão se cancela segurando **B** por ~1 s
    (com barra de progresso na dica) ou sozinha após 5 s; o botão
    Guide/Steam nunca é mapeado.
  Prévia headless do teclado: `sixteen --debug-settings osk --shot
  out.bmp` e `selector --debug-pad osk:texto --frames 30 --shot out.bmp`
  (também `header:filter` e `panel:N` para os focos).
- **Analógico como direcional**: o analógico esquerdo anda como o D-pad
  (além de ~40% de inclinação por eixo, com diagonais) no jogo, nos menus e
  no testador da tela de controles — controles de Xbox e PlayStation
  funcionam no analógico sem remapear nada.

### Alterado
- **Configurações reorganizadas** em seis seções: controles (agora a
  primeira), jogo, imagem e som, estante, conquistas e sistema. O tema da
  estante e o "Renomear ROMs" foram para **estante**; Voltar sai das
  configurações de qualquer seção.
- **Trocar um botão já usado troca os dois** (a outra ação fica com o botão
  antigo) e avisa embaixo do controle — antes a outra ação ficava vazia.
- **B na tela inicial pede confirmação** ("Sair do SixteeN? A confirma, B
  volta") em vez de fechar o app na hora; o X da janela segue fechando
  direto. Os botões **X**/**Y**/**Select**/**Start**/**LT**/**RT** dos
  menus (antes sem função) ganharam usos — ver "Jogar só com o controle" no
  manual.

### Corrigido
- **Controle clone de "Switch Pro Controller" (RetroFlag de SNES) no macOS
  voltou a não travar a interface**: os hints `SDL_JOYSTICK_HIDAPI_SWITCH=0`
  e `SDL_JOYSTICK_MFI=0` (da 7465cba) tinham sumido numa limpeza; voltaram,
  agora só no macOS. Com o clone em modo Switch o macOS ainda o derruba e
  reconecta a cada ~1,5 s (fora do app), então ele não manda botões — use o
  modo XInput/DInput ou outro controle; no Steam Deck ele entra como Xbox.
- Na tela de controles, dar a uma ação a tecla de outra fazia a outra
  sumir da lista e desalinhava a coluna do controle, que passava a mostrar
  e gravar o botão da ação errada.
- **Jogos sem nota da IGDB e sem tempos do HowLongToBeat no painel** — o
  Aladdin era o caso mais visível. A tabela embutida agora usa a IGDB do
  SNES (plataforma 19) além da do Super Famicom, e casa os títulos que a
  caixa escreve diferente do No-Intro: o possessivo do licenciador
  ("Disney's Aladdin"), o "&" ("Battletoads & Double Dragon"), o subtítulo
  americano ("Choplifter III - Rescue-Survive") e os jogos renomeados no
  ocidente (Final Fantasy II/III = IV/VI, Bust-A-Move = Puzzle Bobble).
  São +627 jogos com nota e +124 com tempos.
- **Jogos com "&" no nome sem cheats** (Adventures of Batman & Robin, Joe
  & Mac, Pocky & Rocky, Lufia & the Fortress of Doom, Ren & Stimpy… 24 no
  total): o libretro-database grava o "&" como "_" no nome do arquivo de
  cheats, e a busca agora faz a mesma troca.

### Removido
- **Luz do quarto pela hora do dia** (`room_light`): o reflexo da janela,
  a luz do fim de tarde e o quarto escuro. Configs antigas com
  `room_light` continuam abrindo normalmente.
- **Modal "Cheats" do painel** (a lista com busca e filtros
  Todos/Ligados/Desligados): os cheats agora são escolhidos só no Cheat
  Genius, ao ligar o console. O contador "N cheats ativados" do painel
  continua.
- **Opção de ligar/desligar o Cheat Genius** (`cheat_genius`, em
  Configurações → jogo). Configs antigas com `cheat_genius` continuam
  abrindo normalmente.

## [1.7.0] - 2026-10-31

### Adicionado
- **Menu de imagem da TV** (tecla **MENU** no queixo, à esquerda do POWER): brilho, contraste,
  cor e nitidez em letras verdes de TV dos anos 90, ajustados com VOL –/+
  e aplicados no filtro NTSC de verdade. Salvos em `tv_picture`.
- **Burn-in leve** (opcional, `burn_in`): horas no mesmo jogo marcam o HUD
  de leve no tubo; a marca some com o tempo.
- **Chiado do flyback** (opcional, `flyback_whine`): o apito de ~15 kHz da
  TV ligada. E o vidro estala de leve nos primeiros minutos depois de
  ligar.
- **Som da TV vs. 3 em 1** (`tv_speaker`): o alto-falante da TV, pequeno,
  mono e abafado, ou o estéreo cheio de sempre.
- **Luz do quarto pela hora do dia** (`room_light`, ligada por padrão): o
  reflexo da janela no vidro de dia, a luz alaranjada no fim da tarde e,
  à noite, o quarto escuro com o brilho azul do tubo na moldura.
- **Três temas novos para a estante** (Configurações → Estante):
  - **rack de som preto**: laminado preto, frisos prateados e prateleiras de
    vidro fumê;
  - **quarto anos 90**: papel de parede Memphis, móvel laqueado branco e fita
    turquesa;
  - **fliperama**: carpete com desenho fluorescente e neon rosa e azul.

### Alterado
- **Notas fixadas no painel**: o print fixado aparece grande, na largura do
  painel, numa moldura com o nome embaixo; o texto fixado aparece inteiro num
  papel amarelo, não mais cortado em 120 caracteres. Sai o contador
  "N slots fixados". Em janelas menores, a foto encolhe para dividir o espaço
  com o texto.
- **Queixo da TV**: o MENU aparece sempre; em janelas estreitas, a marca
  SIXTEEN vai para a esquerda para dar lugar aos botões.

## [1.6.1] - 2026-10-31

### Alterado
- **Jogo sem arte vira cartucho com etiqueta escrita à mão** — em vez da
  caixa escura (ou da lista numerada, quando não havia arte nenhuma), a
  estante mostra um cartucho cinza genérico com uma etiqueta de papel
  torta, o nome e o ano escritos à caneta (azul, preta ou vermelha) e às
  vezes um pedaço de durex. O sorteio vem do próprio jogo, então ele
  aparece sempre igual. A estante fica sempre em grade, mesmo sem
  nenhuma arte instalada.

### Corrigido
- **Baixar o core voltou a funcionar** — de 1.4.0 a 1.6.0 o botão de baixar
  o core dava erro (404) em todas as plataformas, porque procurava os
  arquivos na release da versão do app. Agora baixa sempre da release que
  guarda o core homologado, e a publicação de uma release confere que ele
  está lá.

## [1.6.0] - 2026-10-31

### Adicionado
- **Mau contato: soprar o cartucho** (opcional, desligado por padrão) — em
  Configurações → jogo → Mau contato do cartucho (*raro* ≈ 1 em 15, *anos
  90* ≈ 1 em 5; `bad_contact = "off" | "rare" | "90s"` no `sixteen.cfg`).
  Um encaixe ruim faz o POWER cair numa falha: tela preta com zumbido,
  lixo de tiles feito dos bytes da própria ROM, abertura travada com o som
  em loop, ou o jogo rodando com os gráficos embaralhados (um "pino de
  dados" grudado corrompendo a VRAM de verdade) até travar. Desligar e
  ejetar traz o cartucho para a frente da TV, em 3D, com a placa e os
  contatos à vista: segurar o clique (ou Y/B) sopra a poeira e doura os
  contatos, com barra de fôlego (soprar demais embaça os pinos). Desligar
  e religar às vezes resolve sozinho. Nunca mais de duas falhas seguidas,
  depois de um boot bom nunca falha, e a SRAM do encaixe volta ao core ao
  sair da falha — o save nunca é tocado. `SIXTEEN_MAU_CONTATO=1` força o
  primeiro encaixe ruim (testes); `emu-run --debug-blow DIR` captura as
  telas em BMP.
- **Soprar no microfone** (opcional, desligado por padrão) — Configurações
  → jogo → Soprar no microfone (`blow_mic = true`): na cena do sopro, o
  sopro de verdade no microfone limpa os contatos — no Steam Deck e no ROG
  Ally é soprar no próprio portátil. O detector separa o vento contínuo do
  sopro do ruído do ambiente (piso adaptativo, com teto) e de estalos
  curtos; uma barrinha MIC mostra o nível. O microfone só abre durante a
  cena e nada é gravado; com ele aberto o "ffff" sintetizado fica mudo
  (não realimenta). macOS: `NSMicrophoneUsageDescription` no Info.plist.
- **Manual do console** — botão na tela inicial, acima de Configurações:
  o manual do SixteeN (10 páginas, pt-BR e inglês, embutido no binário)
  abre no tubo, no idioma da interface.
- **Canal 4 de verdade** — no lugar dos pontinhos por cima da imagem, o
  sinal do jogo é degradado antes do tubo, como a TV no canal vizinho do
  modulador: sinal fraco com quedas, neve esticada e riscos brancos,
  vertical no limite (com uma volta de vez em quando), linhas tremendo e
  rasgos, fantasma, cor sumindo e batimento. O som acompanha: abafado, com
  chiado e o zumbido de 60 Hz. Dá para jogar.

### Alterado
- **Ícone novo** — o cartucho de SNES que o app desenha no slot, com a
  marca SixteeN na etiqueta (macOS, Windows, Linux e Flathub).

### Desempenho
- **Canal 4 mais leve** — a conversão para YIQ usa tabelas no lugar de
  divisões, decodifica só a linha que o laço usa (em vez de três planos
  do quadro inteiro, ~1,6 MB por quadro) e pula a croma quando o color
  killer está ligado.
- **Cena do sopro sem alocação por quadro** — a arte do cartucho vai numa
  chamada de desenho só (era uma por célula da grade) e as faces e os
  contatos usam arrays fixos; os botões e o som do sopro reaproveitam os
  buffers.
- **Falhas de mau contato** — o som travado e o zumbido não copiam nem
  alocam por quadro.
- **Manual do console** — o PDF não é regravado a cada abertura e as
  páginas que já estão em textura não são renderizadas de novo.

## [1.5.0] - 2026-10-30

### Adicionado
- **Expositor de metal da locadora** — alternativa ao móvel de madeira da
  estante: chapa perfurada no fundo, montantes com cremalheira, prateleiras
  de aço com canaleta e etiquetas de preço, e um arame cromado segurando as
  caixas em pé. Escolha em Configurações → vídeo → Estante (gravado como
  `shelf_theme = "wood" | "metal"` no `sixteen.cfg`); madeira segue o
  padrão.

## [1.4.1] - 2026-10-29

### Corrigido
- **Build da release** — a ROM sintética do pacote de exemplo (embutida
  pelo menu dev) estava fora do repositório por causa do `*.sfc` no
  `.gitignore`: compilava só na máquina de dev, e o CI e os pacotes da
  1.4.0 quebravam. Mesmo conteúdo da 1.4.0, agora com os pacotes.

## [1.4.0] - 2026-10-29

### Adicionado
- **Monitor de performance no modo dev** (igual ao do PolystnX) — botão
  "infos de desempenho" no menu dev (Konami na tela inicial; Confirm/Cima/
  Baixo no gamepad) liga uma linha "N FPS  CPU T  RAM M MB" no topo da TV
  durante o jogo. Leituras de sistema best-effort (macOS: só fps e RAM;
  Linux: temperatura via hwmon/thermal). `SIXTEEN_PERF=1` liga já na
  largada.

### Segurança
- **Senha e token do RetroAchievements saem da URL** — login, conquistas e
  envio de desbloqueio (rotas Connect) mandam os parâmetros no corpo do
  POST, e os erros de rede nunca mais mostram a URL (que carrega a chave
  nas rotas da API web): só o tipo da falha ou o `Error` do servidor.
- **sixteen.cfg sempre 0600** — a permissão era aplicada só na criação; um
  cfg antigo (0644) agora é fechado no próximo salvamento.

- **Saves não se perdem mais num travamento** — SRAM, savestates, notas,
  tempo de jogo, library.json, catálogo, cfg e cache do RA são gravados
  de forma atômica (arquivo temporário + `sync` + `rename`); antes o
  `fs::write` truncava o arquivo e uma queda no meio deixava o save
  cortado ou zerado.
- **Nome de pasta "." ou ".." recusado** — títulos e nomes do DAT viram
  "___" em vez de apontar para a pasta de cima; pontos/espaços finais
  somem e o nome tem teto de 200 bytes.
- **Cache do RA sem panic** com resposta que não é objeto JSON.
- **"Instalar assets de exemplo" não sobrescreve** arquivos já existentes.

### Desempenho
- **Lista de conquistas sem stat por frame** — os badges que faltam são
  procurados no disco 4×/s, não a 60 Hz na thread de UI.
- **Estante: busca de capas com teto por frame** — no máximo 8 buscas no
  disco por frame, mesmo quando a capa local não existe.
- **Capas decodificadas em segundo plano** — busca e decode das artes da
  estante (capa, logo, cartucho, contracapa) saem da thread de UI para um
  worker: rolar a estante não engasga mais a cada capa nova.
- **Badge de conquista sem travar o jogo** — quando o badge ainda não
  estava em cache, o download acontecia dentro do laço do jogo (o jogo
  congelava por uma fração de segundo). Agora vai numa thread; o aviso sai
  na hora e a imagem entra quando chega.
- **Capas 3D preparadas no worker** — a limpeza da arte vazada (matte
  cinza e sangria de borda, varreduras pixel a pixel) saiu da thread de
  UI: `prepare_art` roda junto do decode, e a UI só sobe a textura.
- **Móvel da estante em cache** — fundo, laterais e prateleiras são
  desenhados uma vez num buffer (quando a grade muda) e colados como uma
  imagem só, em vez de ~150 retângulos por quadro.
- **Configurações gravam ao sair** — o `sixteen.cfg` é gravado uma vez ao
  deixar a tela, se algo mudou (antes, cada passo de um ajuste gravava).
  Login e token do RA seguem gravando na hora.
- **Fades sem recriar a malha do CRT** — a estante e as telas 2D surgindo
  da estática reaproveitam a malha em cache e só reescrevem o alpha.
- **Filtro NTSC lê o frame direto** — sem remontar ~57 mil pixels por
  frame antes do blit.

### Interno
- **`cabinet.rs` (8 mil linhas) dividido em módulos** — `geometry`
  (proporções e malhas), `chrome` (mobília da TV), `chin` (queixo: RA,
  OSD, placa), `panel_art`, `panel`, `text`, `controls` e `pause` (livro e
  modais). Só mudança de lugar, sem mudança de comportamento.
- **Estante: estado das artes num `ShelfArt`** — worker, pastas e o
  "já tentei" de capa/logo/cartucho/contracapa num lugar só, com métodos
  (`request_covers`, `request_focus`, `request_zoom`); o zoom de 2048 px
  também vai pelo worker (abre na hora com a miniatura).
- **Estante (`shelf::run`, ~1.650 → ~1.100 linhas)**: o estado do RA, da
  lista de conquistas e dos manuais virou `ShelfRa`, `AchView` e
  `ShelfManual`, cada um com seu `poll`/`handle_input`; o painel do jogo
  focado saiu para `focused_panel_info`.
- **Jogo (`run_game`, ~1.300 → ~1.180 linhas)**: `FpsMeter`,
  `preview_modal`, `queue_game_audio` (volume da TV) e `notify_unlock`
  (aviso de conquista) extraídos.
- **Clippy zerado** em todo o workspace (inclui os exemplos) e `cargo fmt`.

### Modificado
- **Estante redesenhada para capas 2D e 3D** — toda capa fica EM PÉ na
  prateleira, encaixada pela altura do conteúdo (as margens
  transparentes da caixa 3D não contam mais) e pousada na madeira; sem
  tile cinza nem faixas em volta de capa retrato. Capa 2D ganha volume de
  caixa (lateral, quina e topo); a 3D só a sombra de contato.
- **Cursor visível no gamepad** — a capa selecionada sobe, com contorno e
  halo violeta e um filete aceso no tampo (antes a grade não mostrava
  seleção nenhuma).
- **Grade ocupa a altura toda** — as fileiras crescem para preencher a
  TV (sobrava uma fileira inteira de vão vazio embaixo).
- **A estante é um móvel** — painel de fundo em madeira escura com veios,
  montantes laterais, travessa no topo, tampo com profundidade e a
  sombra das capas na parede; cada capa fica num suporte de acrílico
  transparente (base no tampo e aba na frente). A seleção: a
  capa escolhida acende (contorno e filete quentes) e as outras ficam um
  tom abaixo. O móvel começa na listagem geral; os favoritos ficam soltos
  acima dele.
- Jogo sem capa vira uma caixa escura com o título.
- Contagem em português: "12 jogos".

### Removido
- **Faixa "jogados recentemente" da estante** — o Histórico, no
  cabeçalho, já lista os últimos jogados. De quebra, Esquerda/Direita na
  faixa de favoritos voltam a andar nela (antes moviam o cursor da grade).
- **Livraria Retro (revistas) e Museu do Console (manuais do console)** —
  telas, botões e pastas `docs/magazines`/`docs/console-docs` saem do app
  (os PDFs já baixados ficam no disco, intocados). O manual de cada jogo,
  na estante, continua.

## [1.3.2] - 2026-10-13

### Corrigido
- **A raiz dos dados sai de ~/Documents no macOS** — Documents é
  sincronizado pelo iCloud Drive e o file provider trava de forma
  intermitente: um stall no meio da leitura da ROM congela o jogo e a
  thread presa em leitura ininterruptível torna o processo imortal em TX
  (nem kill -9 colhe; diagnosticado no irmão PolystnX). A raiz nova é
  `~/Library/Application Support/SixteeN` (nunca sincroniza) e a pasta
  antiga migra sozinha no primeiro boot.
- **Renderer e vídeo com padrões à prova de gamescope** — OpenGL na
  frente no Linux/macOS, vsync fora explicitamente e vídeo x11 no Linux:
  o caminho wayland/SDL_GPU travava ou derrubava o tick à metade no modo
  de jogo. O ambiente (SDL_RENDER_DRIVER/SDL_RENDER_VSYNC/
  SDL_VIDEODRIVER) vence.

### Adicionado
- Linha `estado:` no log a cada 10 s durante o jogo (ramo do loop,
  in_flight, frames) — a bússola de diagnóstico do irmão PolystnX.
## [1.3.1] - 2026-10-12

### Removido
- **Run-ahead** — o recurso rodava o core frames especulativos à frente
  (serializando savestate por frame) para esconder lag de input. Custo de
  CPU/energia sem benefício perceptível (snes9x é leve para o hardware
  alvo). A opção `runahead` sai do `sixteen.cfg`, da CLI e do runner — o
  jogo roda sempre à velocidade cheia, com o menor gasto possível.

## [1.3.0] - 2026-10-11

### Adicionado
- **Infos unificadas embutidas, offline** — nome canônico, ano, editora,
  região, **nota (IGDB)**, **nota de crítica** e os tempos do
  HowLongToBeat numa tabela única por CRC32 (4.268 jogos de SNES),
  gerada de DAT No-Intro + TOSEC + Wikidata + IGDB e compilada dentro do
  binário: instala, solta a ROM e as infos estão lá — **sem DAT e sem
  rede**. `tosec` e `hltb` saem do domínio, absorvidos por `infos.rs`.
- **Estante de madeira na grade "todos os jogos"** — prateleiras com fita
  LED, mão francesa e capas 3D transparentes pousadas com um suporte de
  acrílico na base; as faixas de favoritos e jogados recentemente ficam
  planas, sem prateleira.
- **Botão de play no hover** — ícone de CD com seta no canto inferior
  direito da capa sob o mouse; o contorno amarelo de seleção sai.
- **Seções no painel de infos** — **Informações Gerais**, **IGDB** (com a
  logo branca do press kit) e **HowLongToBeat** (com o ícone do site),
  títulos em negrito (duplo impacto da fonte) e todo o conteúdo
  centralizado; as barras do HLTB saem, ficando os valores centrados.

### Modificado
- **Site: capa preta de manual de SNES** — a capa do manual do proprietário
  agora é preta como a capa dos manuais de SNES clássicos: faixa da marca
  SixteeN ladeada por réguas vermelhas no topo, título "manual do
  PROPRIETÁRIO" empilhado em duas cores e o print emoldurado sobre o
  preto. As seções internas ganham a faixa vermelha lisa das páginas
  internas do manual (número e título em branco, rótulo "SixteeN" à
  direita), e o favicon passa ao losango de quatro cores com o "N" da
  marca. Os textos deixam claro que o SixteeN é um frontend de console
  para o snes9x — não um emulador novo.
- **Site: prints de verdade, sem mocks** — todas as imagens do site agora
  são capturas reais do app (`site_screens_real`): a tela inicial, a
  estante com a biblioteca do autor (os dois Power Rangers), jogo comercial real
  rodando no núcleo snes9x de verdade (herói, animação do cartucho e fotos
  de conquistas — OSD do RA sobre o frame real do jogo), pelo novo exemplo
  `site_screens_real`.
- **Sem console na tela inicial** — igual ao PolystnX: o painel do idle
  vira só a logo do app, o botão flutuante "Estante de games" e o
  "Configurações" no rodapé. O slot de cartucho e as chaves Power/Reset/
  Eject saem da tela inicial — a face do console vive só na tela de jogo
  (a TV continua na estática do CH 3, e o resto do fluxo — eject, Power,
  código Konami, aviso de núcleo — segue igual).

### Corrigido
- **Sem janela de console no Windows** — o `sixteen.exe` agora é um
  aplicativo de interface gráfica de verdade (`windows_subsystem = "windows"`
  no release): abrir o app não levanta mais um terminal preto junto com
  a janela na tela inicial. Builds de desenvolvimento continuam com console
  (logs do `env_logger` visíveis no terminal), e as ferramentas de CLI
  (`emu-run`, `selector`) não mudam.
- **Capa 3D transparente: franja cinza** — a matte do render não contamina
  mais o contorno da caixa (limpeza no upload + sangria de borda), e a
  transparência sobrevive a voltar de um jogo.

## [1.2.0] - 2026-10-08
- **Site: capa preta de manual de SNES** — a capa do manual do proprietário
  agora é preta como a capa dos manuais de SNES clássicos: faixa da marca
  SixteeN ladeada por réguas vermelhas no topo, título "manual do
  PROPRIETÁRIO" empilhado em duas cores e o print emoldurado sobre o
  preto. As seções internas ganham a faixa vermelha lisa das páginas
  internas do manual (número e título em branco, rótulo "SixteeN" à
  direita), e o favicon passa ao losango de quatro cores com o "N" da
  marca. Os textos deixam claro que o SixteeN é um frontend de console
  para o snes9x — não um emulador novo.
- **Site: prints de verdade, sem mocks** — todas as imagens do site agora
  são capturas reais do app (`site_screens_real`): a tela inicial, a
  estante com a biblioteca do autor (os dois Power Rangers), jogo comercial real
  rodando no núcleo snes9x de verdade (herói, animação do cartucho e fotos
  de conquistas — OSD do RA sobre o frame real do jogo), pelo novo exemplo
  `site_screens_real`.
- **Sem console na tela inicial** — igual ao PolystnX: o painel do idle
  vira só a logo do app, o botão flutuante "Estante de games" e o
  "Configurações" no rodapé. O slot de cartucho e as chaves Power/Reset/
  Eject saem da tela inicial — a face do console vive só na tela de jogo
  (a TV continua na estática do CH 3, e o resto do fluxo — eject, Power,
  código Konami, aviso de núcleo — segue igual).

### Corrigido
- **Sem janela de console no Windows** — o `sixteen.exe` agora é um
  aplicativo de interface gráfica de verdade (`windows_subsystem = "windows"`
  no release): abrir o app não levanta mais um terminal preto junto com a
  janela na tela inicial. Builds de desenvolvimento continuam com console
  (logs do `env_logger` visíveis no terminal), e as ferramentas de CLI
  (`emu-run`, `selector`) não mudam.

## [1.2.0] - 2026-10-08

### Adicionado
- **Artes de exemplo na pasta de dados** — no arranque (sempre que o
  arquivo estiver faltando) o app semeia `exemplo.png`/`exemplo.pdf` em
  `assets/{cover,cartridge,backcover,manual}`: os mocks embutidos no
  binário servem de molde do tamanho e formato de cada slot para o
  jogador criar as artes dos seus jogos — o cartucho é um shell cinza
  sem rótulo, pronto pra receber uma label. Arquivo do jogador nunca é
  sobrescrito, e `assets/logo/` fica de fora (o app já tem logo padrão
  própria). `assets/manual/`, que o leitor de manual espera, agora
  também é criada no arranque.
- `packaging/exemplo-mock/` — os mocks fonte (capa, cartucho sem
  rótulo, contracapa e manual em PDF) com o script que os gera.

### Modificado
- O pacote de exemplo que o app baixa pelo menu Dev
  (`exemplo-platformer-example.zip`) vem com as artes novas — capa,
  cartucho, contracapa e manual — no lugar das antigas, que ainda
  carregavam a marca "SNES Xperience"; o LEIA-ME do pacote também está
  no nome novo e explica os tamanhos de cada arte.

## [1.1.7] - 2026-10-07

### Corrigido
- Overrides antigos da marca (`assets/console.png` e
  `assets/console-tag.png` na raiz de dados, da época em que essas
  imagens vinham soltas na pasta) faziam a logo "SNES XPERIENCE"
  continuar na tela depois do rebrand — arquivo local vence a imagem
  embutida. Na primeira execução dessa versão eles são renomeados para
  `.bak` (nada é apagado); overrides instalados depois disso ficam
  intocados.

## [1.1.6] - 2026-10-07

### Modificado
- O app agora se chama **SixteeN** (era SNES Xperience) — nome novo na
  interface, janela, binário (`sixteen`), crates, `sixteen.cfg`, variáveis
  `SIXTEEN_*` e empacotamento (`SixteeN.app`/dmg/zip/AppImage/Flatpak). A
  pasta de dados antiga (`~/Documents/SNES Xperience` no macOS,
  `XDG_DATA_HOME/SNES Xperience` no Linux) e o `xperience.cfg` migram
  sozinhos no primeiro arranque — saves, notas e configuração ficam onde
  sempre estiveram, só com o nome novo.
- Logo nova, gerada do wordmark SixteeN com a faixa "Retroconsole System"
  em recorte: vermelha na tela inicial (como era) e cinza na base do
  cartucho (como era).
- O repositório mudou de `ticianocorral/snes-xperience` para
  `ticianocorral/sixteen` (o GitHub redireciona o endereço antigo —
  instalações 1.1.5 continuam recebendo o aviso de update).

### Adicionado
- Empacotamento **Flatpak** para Linux: `packaging/flatpak/` com o
  manifest `dev.ticianocorral.sixteen`, e o pipeline de release publica o
  bundle `.flatpak` junto com dmg, zip e AppImage.

## [1.1.5] - 2026-09-30

### Modificado
- A pasta de updates do app saiu de `saves/update/` e agora é
  `<raiz>/update/` (plan revision: "colocar o update na raiz das pastas
  do app nao dentro dos saves" — saves guardam progresso de jogo, não
  pacote do app). Um pacote pendente na pasta antiga migra sozinho no
  arranque, antes do apply; a pasta antiga sai se restar vazia.

## [1.1.4] - 2026-09-30

### Corrigido
- "Ao clicar em atualizar o app, ele faz o download mas nao atualiza
  nada": o pacote baixado só era aplicado no arranque **seguinte**, sem
  aplicar nem sinalizar — se o app reabria por outra via (ex.: build de
  dev), nem isso. Agora a tela de update aplica o download **na hora**
  (o apply é seguro com o app rodando: o macOS troca o bundle e o inode
  vivo segue) e o botão vira **"reiniciar agora"**, que relança o app já
  atualizado e encerra a sessão. Falha na aplicação mostra o motivo e o
  apply do arranque seguinte continua como rede de segurança.
- Linux/AppImage (Steam Deck incluído): o apply sobrescrevia o próprio
  AppImage **in-place** — com o app rodando de um mount FUSE, que lê o
  arquivo sob demanda, o conteúdo podia sair misturado. Agora a cópia vai
  para um temporário e entra por rename, mesmo padrão da instalação do
  núcleo na 1.1.3.

## [1.1.3] - 2026-09-29

### Modificado
- O check de update do **núcleo** agora é por **commit**: compara o hash que
  o próprio binário reporta (`library_version`, ex. `snes9x 1.63 fae2fea`)
  com o HEAD do `libretro/snes9x` na API do GitHub. Antes comparava o ETag
  do zip do buildbot, que muda a cada recompilação noturna **mesmo sem o
  snes9x mudar** — por isso a seta verde de update do núcleo acendia todo
  dia e a atualização nunca trazia nada de novo. Agora ela só acende quando
  existe commit novo de verdade (e funciona também para núcleo colocado à
  mão, já que o baseline vem do binário, não do download). O sidecar
  `core/.core_meta.json` deixou de ser gravado; o arquivo existente pode
  ser apagado.

### Corrigido
- A instalação do núcleo gravava o `.dylib`/`.dll`/`.so` **por cima** do
  arquivo anterior. O nameplate do arranque já carrega (`dlopen`) o núcleo
  no mesmo processo, e sobrescrever uma biblioteca mapeada em uso pode
  derrubar o app no macOS (SIGKILL na revalidação de code signature —
  reproduzido em `examples/core_refresh_probe.rs`). Agora o download é
  gravado num arquivo temporário dentro de `core/` e entra no lugar por
  **rename** atômico: o inode antigo permanece intacto para quem o tem
  mapeado e o arquivo novo chega sempre consistente.
- Nota sobre o relato "atualizo o núcleo mas a versão e o commit não
  mudam": o texto exibido (`snes9x 1.63 fae2fea`) é o `library_version`
  do próprio núcleo — versão upstream + hash do commit do
  `libretro/snes9x`. O buildbot recompila nightly, mas a string só muda
  quando existe **commit novo upstream**; entre 19/09 e 29/09 não houve
  nenhum, então atualizações sucessivas nesse período baixam builds da
  mesma revisão de propósito. O download em si está funcionando (o
  arquivo troca; ex.: a build de 19/09 desligou LTO e ficou menor).

## [1.1.2] - 2026-09-28

### Corrigido
- Steam Deck (e qualquer janela 1280×800): ao favoritar um jogo, a faixa
  "favoritos" aparecia **junto** com a de "jogados recentemente" e os
  tiles da grade desabavam para 125×94 — a estante parecia
  desconfigurada. Agora favoritos tem prioridade: em tela baixa, a faixa
  de jogados recentemente cede a vez e a grade mantém os tiles grandes
  (ela volta quando a janela cresce ou um favorito é removido).

## [1.1.1] - 2026-09-28

### Corrigido
- As setas verdes de update no nameplate **não eram clicáveis** na tela
  inicial: o caminho de desenho estático (o que o idle usa) descartava os
  rects clicáveis das setas — só o caminho de gameplay os guardava — e o
  clique sempre ia para o vazio. Agora o clique acerta, com todo o
  feedback de download no painel (progresso, sucesso, motivo de falha).

## [1.1.0] - 2026-09-28

### Adicionado
- Modo dev: o menu (atrás do código Konami) ganhou a ação "instalar
  assets de exemplo" — baixa um pacote zip (uma ROM + cover/logo/
  cartridge/back-cover) e o descompacta na raiz do app, para demonstrar o
  emulador funcionando numa instalação nova. Só instala o que está sob
  `roms/` e `assets/` (com guarda contra caminhos `..`/absolutos); depois
  de instalar, "Atualizar" na estante traz o jogo. O pacote
  (`exemplo-platformer-example.zip`) é commitado no repositório e a URL
  aponta para ele; `SIXTEEN_EXEMPLO_ZIP_URL` sobrepõe para testes.
- Feedback do download do núcleo na seta verde do nameplate: o painel da
  tela inicial mostra "baixando… X MB" ao vivo, "núcleo atualizado!" ao
  concluir (e a seta se apaga) ou o motivo da falha — que antes era
  silenciosa na tela inicial (o rótulo só existia na tela de setup), com a
  seta permanecendo acesa para tentar de novo.
- Título customizado por jogo no `library.json` (campo `"title"` na
  entrada do SHA1): para hacks/traduções cujo cabeçalho do ROM traz o
  carimbo do site de origem (ex.: "SNESFOREVER.COM.BR") em vez de um nome
  de jogo. O override vale para a estante, a ordenação por nome e o
  painel, e sobrevive a renomear o arquivo — é ligado ao conteúdo do ROM.

### Alterado
- Nova pasta `config/` na raiz do app reunindo os arquivos de
  configuração/identificação: `sixteen.cfg`, `nointro.dat`,
  `library.json` e `hashcache.json` (migrados sozinhos no primeiro
  arranque; um `--config` explícito nunca é tocado).
- Os dados do RetroAchievements (`ra-cache/`, `ra-earned/`,
  `ra-progress/`, `ra-pending.jsonl`) saíram de `saves/` e foram para a
  nova pasta `retroachievements/` na raiz do app — `saves/` fica só com os
  saves dos jogos. A mudança é migrada sozinha no primeiro arranque (nada
  é re-baixado nem perdido).
- Estante: o painel de detalhes abre na aba "informações" por padrão, e as
  abas seguiram a ordem informações | capa traseira / manual | cartucho.
- Modo dev, ultra secreto: o código Konami (↑↑↓↓←→←→BA — teclado ou
  controle) na tela inicial liga o modo para a sessão inteira (nada é
  persistido) e o painel passa a mostrar o botão "Dev" logo acima do
  "Configurações". O menu em si, por ora, é um placeholder em branco com
  apenas o botão "voltar". O código só é escutado na tela inicial — em
  qualquer outra tela os mesmos botões seguem fazendo o que sempre
  fizeram (com um detalhe: o "B" do controle que fecha o código não
  encerra o app por acidente).

## [1.0.1-beta] - 2026-09-25

A retrocompatibilidade do dia a dia: controles USB clones sem travar a
interface, RetroAchievements funcionando de ponta a ponta pela rota
Connect (login por senha), estante adaptada para telas pequenas (Steam
Deck), cadastro de botões do controle, chime de conquista e abertura
direto em tela cheia.

### Corrigido
- Conquistas de ROM marcada "Unsupported Game Version" no RA (caso do
  Batman Forever Rev 1): o botão Conquistas da estante aparece
  **desativado**, com o motivo no próprio rótulo ("Conquistas (versão
  sem suporte)"), e o clique nele não faz nada (plan revision: "mostrar
  mas deixar desativado").
- Ao abrir em tela cheia, a janela não aparece mais no tamanho bruto
  1280×800 antes de dar o zoom do fullscreen (o macOS aplicava o
  fullscreen depois de mostrar a janela): agora ela nasce oculta e só
  aparece quando já está no formato final.
- RetroAchievements: as conquistas voltam a funcionar de ponta a ponta. A
  RetroAchievements mudou a web API — a rota que o app usava
  (`API_GetGameExtended`) passou a entregar o campo `MemAddr` **hashado**
  (MD5 sem a lógica), então o runtime não ativava condição nenhuma e nada
  desbloqueava, em jogo nenhum. O app agora usa a rota Connect
  autenticada: `r=login2` troca usuário+senha por um token de longa
  duração, e `r=achievementsets` (que aceita o hash da ROM direto)
  devolve identificação + lógica real das conquistas; o envio de unlock
  passou para `r=awardachievement` (mesmo token). A senha não é gravada —
  só o token. Configurações → conquistas → **Senha** faz o login.
- Batman Forever (Rev 1) não mostrava conquistas: o hash dele é
  registrado no RA (GameID 1100000418), mas a rota velha falhava no
  game id de 11 dígitos e o cache ficava vazio. Pela rota Connect o
  conjunto carrega direto pelo hash.
- Controle USB clone de "Switch Pro Controller" (RetroFlag de SNES e
  similares, VID/PID 057e:2009) não trava mais a interface: o driver hidapi
  do SDL reivindicava o pad com handshake e um watchdog que envia um comando
  ForceUSB **síncrono** na thread principal quando o pad fica 100 ms sem
  mandar input — e cada write travava ~1 s até o timeout do USB, engasgando
  a UI em ondas enquanto o controle estivesse plugado. O app agora desliga
  o hidapi para pads Switch (`SDL_JOYSTICK_HIDAPI_SWITCH=0`) e o macOS os
  atende pelo caminho nativo (GCController/IOKit), sem write síncrono;
  medido com o pad plugado: stall máximo caiu de ~1,1 s para ~10 ms. Não
  afeta rumble/giro, que o app não usa.
- Conectar um controle USB não trava mais a interface em cascata de
  reaberturas: cada evento de hotplug reabria **todos** os gamepads na
  thread principal (`SDL_OpenGamepad` custa dezenas de ms via IOKit), então
  um controle com conexão oscilante engasgava a UI a cada flap. Agora a
  sincronização é incremental — só o controle que saiu/entrou é fechado ou
  aberto, os estáveis preservam a porta — e um flap que devolve o mesmo
  conjunto entre dois frames não mexe em nada; hotplug chegando durante a
  digitação (editor de anotações) também não é mais engolido.

### Adicionado
- Update pelas setas verdes do nameplate (plan revision: "ao clicar no
  icone verde de atualizar (tanto do app quanto o nucleo), atualizar"):
  - **core**: o clique baixa e instala o snes9x na hora — o nameplate
    passa a mostrar a versão nova e a seta apaga, sem reiniciar;
  - **app**: o clique abre na TV a tela com o **changelog do release**
    e o botão **atualizar** — baixa o asset da plataforma (dmg/AppImage)
    com percentual vivo e avisa que **será atualizado ao reiniciar**;
    no arranque seguinte o app aplica (monta o dmg e substitui o bundle
    no macOS; troca o AppImage/binário no Linux) antes de qualquer SDL.
- Manuais em PDF (plan revision: "colocar suporte para abrir manual pdf /
  criar pasta para colocar manual / mostrar botao do manual junto com os
  botões de cartucho, info etc / mostrar primeira pagina do manual igual
  mostra o back cover e cartucho / ao clicar abrir nele visualização"):
  coloque `assets/manual/<nome da rom>.pdf` — o painel ganha uma quarta
  aba **manual** ao lado de capa traseira/cartucho/informações, cujo
  corpo mostra a primeira página do documento (igual às artes); clicar
  nela abre o leitor na TV, página a página, com `‹ página`/`página ›`,
  `voltar` e Back do controle. Manuais escaneados (imagem por página, o
  padrão dos packs) são renderizados nítidos; página vetorial sem
  imagem mostra "página não disponível".
- Notificação sonora ao ganhar uma conquista (plan revision): um chime
  ascendente sintetizado no próprio repositório (arpejo C5-E5-G5-C6, 0,9 s,
  mesmo formato dos foley), tocado sobre o áudio do jogo no momento do
  desbloqueio, junto com o selo na tela.
- Estante em telas pequenas (Steam Deck, 1280×800): a grade de "todos os
  jogos" nunca mostra menos que **3 colunas × 2 linhas** — o tile encolhe
  mantendo o 4:3 antes de perder coluna/linha, e a grade fica centrada na
  área dela (antes: 2 tiles por fileira em 1280 de largura).
- Painel da estante em abas (plan revision: "a ideia é mostrar um info de
  cada vez mesmo em resolução grande, mudar ao clicar"): no lugar das
  setas "^ Cima"/"v Baixo", três botões fixos no topo do painel — **capa
  traseira**, **cartucho** e **informações** — e o corpo mostra só a seção
  ativa, em qualquer resolução (antes, em telas grandes tudo empilhava e
  os botões nem apareciam). Clicar de novo em "informações" avança campo
  a campo quando a lista transborda; aba sem conteúdo mostra aviso dim.
- Zoom no cartucho (plan revision: "colocar zoom igual ao backcover no
  cartucho"): o cartucho na aba dele ganhou borda e clique, abrindo a
  arte ampliada no tubo com "voltar"/Back para fechar — mesmo fluxo do
  back cover.
- Cadastro de botões do controle na tela de configurações ("controles"):
  cada ação agora mostra `tecla | controle`, e clicar na linha aceita a
  primeira entrada que chegar — tecla do teclado **ou** botão do controle
  (antes o cadastro só ouvia o teclado). O layout do pad é persistido no
  `[gamepad]` do `sixteen.cfg` e vale na hora, sem sair das configurações.
- Diagnóstico de engasgos: `SIXTEEN_TRACE=1` ao rodar acusa qual fase
  estourou o budget do frame (`poll_*`, `present` ou frame atrasado no
  `pace_frame`), e o log de startup passa a mostrar driver de vídeo e
  renderer (cocoa/metal).

## [1.0.0-beta] - 2026-09-23

Primeira versão beta: o RetroAchievements completo (conta, identificação,
runtime, notificações, estante e sincronização com o servidor) e o app
pronto para uso diário.

### Adicionado
- RetroAchievements:
  - badge fixo "RA ATIVADO" no queixo da TV (logo oficial do RA), com o
    modo hardcore/softcore — em todas as telas; a notificação de conquista
    cede o lugar e o badge volta ao expirar;
  - sincronização com o servidor pelo completion progress: o painel mostra
    "X de Y (Z%)" com os counts do perfil, e os ids das conquistas ganhas
    (`API_GetGameInfoAndUserProgress`) são unidos ao arquivo local — a
    lista da estante e a modal no jogo marcam o que foi conquistado em
    qualquer lugar, sem re-submeter nada;
  - medalha de prêmio ao lado do número de conquistas no painel (pixel
    art própria): dourada = 100% (cheia no hardcore, vazada no softcore),
    prateada = zerou o jogo (cheia/vazada pelo modo);
  - badges de todas as conquistas do set baixados em background e exibidos
    na lista da estante;
  - lançamento e editora que o RA tem e o DAT não, preenchendo o painel.
- Copiar e colar nos inputs (⌘C/⌘V e botão direito do mouse) — pensado
  para o token do RA.
- Fixação da versão no `Cargo.toml` do workspace: 1.0.0-beta.

### Corrigido
- Badge do RA não aparecia com a conta configurada (gating pela sessão do
  jogo em vez da conta).
- Identificação de jogo no servidor: resolve em dois passos (dorequest
  `r=gameid` + `API_GetGameExtended`), com User-Agent do app; hash
  desconhecido fica em cache como "não é jogo do RA".
- Pontos das conquistas saíam zerados na lista ("0 de 0") — o campo
  `Points` do cache vem como número e o parser só aceitava string.
- Lista de conquistas só marcava as ganhas no servidor na segunda
  abertura do mesmo jogo (o resultado chegava casando com o jogo errado).
- Painel da estante: texto das infos vazava sobre os botões quando o
  botão "Conquistas" preenchia a pilha (corte no primeiro botão real).
- "jogado" no painel saía e o "zero" de conquistas para quem já tinha
  ganhas fora do app foi resolvido pelo completion progress.
- sixteen-ra: slot de contexto do `tick` era global — corrida entre
  testes paralelos; agora é `thread_local`.

### Removido
- Sincronização via `API_GetUserUnlocks` (endpoint morto no servidor do
  RA — 404), substituída pelo completion progress e pela busca de earned
  por jogo.

## [0.17.0] - 2026-09-22

### Adicionado
- RetroAchievements (plano em `docs/plano-retroachievements.md`):
  - conta na configuração (usuário + token de web API, teste de login,
    modo hardcore);
  - identificação do jogo pelo hash oficial do rcheevos (MD5 com skip de
    header copier), cache de conquistas/badges em `saves/ra-cache/`;
  - runtime de avaliação (rcheevos vendido, `crates/ra`) rodando por frame
    contra a WRAM do snes9x, com envio de unlocks e progresso por jogo;
  - notificação "CONQUISTA DESBLOQUEADA" com badge no queixo da TV (fila
    com tempo), som de reset por power e trava de cheats/savestates/
    run-ahead no hardcore;
  - lista "Conquistas" no painel da estante e modal no jogo, com estado de
    cada conquista;
  - sincronização com o servidor (unlocks hardcore+softcore) para refletir
    conquistas ganhas em qualquer lugar.
- Tamanho do cartucho em megas no painel da estante (abaixo do arquivo),
  com header copier descontado e arredondado às máscaras reais; a linha de
  tamanho em KB/MB saiu.

### Mudado
- Marcador de update no nameplate virou uma seta verde pra cima (pixel
  art com sombra), no lugar do ponto quadrado.

## [0.16.0] - 2026-09-22

### Adicionado
- Favoritos: botão "Favoritar"/"Remover favorito" no painel, estrela
  vermelha no tile, faixa "favoritos" acima de "jogados recentemente"
  (ordem alfabética) e marcador persistido no library.json.
- Rolagem horizontal nas faixas de favoritos e de jogados recentemente
  (máximo 8 na de recentes), com botões "<"/">" no cabeçalho de cada uma.
- Botão "Atualizar" movido para o cabeçalho da TV, ao lado de "histórico".

### Mudado
- Cliques dentro da TV desfazem a curvatura do tubo CRT — antes um clique
  perto das bordas caia alguns pixels fora (as setas das faixas é que
  denunciaram).
- Painel da estante: "Voltar" é sempre o último botão; acima dele
  "Configurações" e depois "Favoritar".
- Bordas do back cover em preto; botão da tela inicial renomeado para
  "Estante de games".
- O catálogo relê o DAT a cada "Atualizar" da estante.
- CI: clippy limpo com a toolchain nova (as_chunks, is_multiple_of,
  allow de aridade).

## [0.15.0] - 2026-09-21

### Adicionado
- Tela de primeira configuração dentro da TV no padrão da casa (tubo com
  proporção normal + painel lateral): quando faltar o núcleo snes9x ou o
  `nointro.dat`, um botão de download para cada, com progresso ao vivo,
  retry em caso de falha e "continuar" pra entrar no console.
- Download automático do `nointro.dat` do mirror `libretro-database`
  (mesma fonte e licença CC BY-SA dos cheats embutidos) — não depende mais
  de o usuário conseguir o arquivo por conta própria.
- Parser de DAT aceita o formato clrmamepro (o do mirror) além do XML
  Logiqx de um export do DAT-o-MATIC.
- Ponto verde de "tem update" no nameplate, ao lado da versão do app e da
  do snes9x — substitui a modal de atualização em tela cheia.

### Mudado
- Sem o núcleo snes9x, "Inserir cartucho" e "Configurações" ficam inertes
  até o download terminar.
- O nameplate recarrega a linha do snes9x na hora em que um download de
  núcleo termina, sem precisar sair da tela.
- O catálogo relê o DAT a cada "Atualizar" da estante — o DAT baixado na
  primeira execução vale sem reiniciar o app.
- `scripts/install-macos.sh`: build release + instalação em /Applications
  para testes locais.

## [0.14.0] - 2026-09-19

### Adicionado
- Efeitos sonoros reais do console (Pixabay, embutidos no binário): inserir
  cartucho, ejetar, ligar, desligar e resetar — aparados para caber no tempo
  de cada ação, com os bipes sintetizados antigos como fallback.
- Chiado de TV fora do ar opcional (configurações > vídeo, desligado por
  padrão), com volume acompanhando o nível da neve.
- Banner "CH 3" na TV fora do ar e flash de 3 segundos ao ligar o console.
- Botão "Baixar núcleo snes9x" na tela inicial (com aviso e progresso ao
  vivo) quando a pasta core/ está vazia.

### Mudado
- Configurações redesenhadas no layout da casa (tubo + painel lateral) com
  seções: jogo, vídeo, sistema, controles.
- Nameplate em duas linhas: versão do app e, abaixo, a do snes9x.
- Janela nasce direto no modo configurado (sem flash de redimensionamento).
- Botão de minimizar ao lado do fechar, visíveis e funcionais em todas as
  telas.

## [0.13.0] - 2026-09-19

### Adicionado
- Suporte a ROMs em formato `.zip`: a varredura reconhece arquivos zip em
  `roms/`, identifica o jogo pela ROM interna (hash, DAT e arte seguem
  funcionando) e o núcleo recebe os bytes extraídos na hora de jogar.
- Botão "Atualizar" na estante: reescaneia `roms/` e atualiza a lista sem
  precisar abrir e fechar o app (também disponível na tela de "nenhuma rom
  encontrada").

## [0.12.0] - 2026-09-19

### Adicionado

- **Clique na contracapa abre a imagem ampliada** — no painel da estante,
  a contracapa (com contorno sutil de affordance) abre em tamanho maior na
  tela inteira, com botão "Fechar"; a ampliada re-decodifica o arquivo em
  resolução cheia para ficar nítida.
- **Marca do console embutida no binário** — `console.png` (logo da tela
  inicial) e `console-tag.png` (wordmark na base do slot) vão dentro do
  executável; os arquivos em `assets/` viram override opcional, e um
  override quebrado cai para a embutida em vez de sumir.
- **Exemplo headless da cena do cartucho** — `cargo run -p
  sixteen-platform --example cart_scene` renderiza o encaixe com arte
  real em BMPs, sem abrir janela.

### Alterado

- **Steam Deck (1280×800, 16:10) usa a resolução nativa** — o gabinete não
  fica mais travado em 16:9: displays na faixa 16:10..16:9 desenham o
  gabinete na tela inteira (um pouco mais alto, tubo maior); ultrawide
  mantém o letterbox 16:9 documentado.
- **Performance** (fases 1-4 da análise): a estante não re-ordena nem
  realoca a lista a 60fps (cache por filtro, títulos pré-calculados); as
  capas decodificam no máximo uma por frame (scroll sem engasgo); o boot
  tem cache de hash por (caminho, tamanho, mtime) em `hashcache.json` —
  acervo inalterado não relê nem re-hasheia ROM nenhuma; a tela de estática
  reusa a malha CRT cacheada, regenera o ruído a ~30Hz, e o ruído não
  para o laço; MD5 removido da identificação (nunca era usado); pacing
  híbrido (sleep + spin curto) nos quatro laços.
- **README resumido** com capturas novas (gameplay, tela inicial) e um gif
  da animação do cartucho.

## [0.11.1] - 2026-09-18

### Documentação

- README reescrito e enxuto, com capturas novas: gameplay real rodando no
  CRT, tela inicial e um gif do cartucho entrando e saindo do slot do
  console. As capturas saem headless (`emu-run --shot` e o exemplo
  `cart_scene`), e o runner também carrega a `console-tag.png` agora.

## [0.11.0] - 2026-09-18

### Adicionado

- **Animação do cartucho no slot do console, no painel** — o bloco do
  cartucho virou o console visto de frente: base de carga cinza com a boca
  escura do slot, e a arte real do jogo entrando de verdade nele ao inserir
  (e voltando para fora ao ejetar), com o som de sempre.
- **Encaixe fiel à arte** — o cartucho é dimensionado pelo conteúdo opaco
  da imagem (ignorando margens transparentes), ocupa 96% da largura da base
  e fica com metade do corpo dentro do console quando encaixado.
- **Tela inicial com a cara da tela de jogo** — o mesmo encaixe do console
  com um botão compacto "Inserir cartucho" no lugar do cartucho, e os
  controles POWER/EJETAR/RESET apagados (decorativos) abaixo.
- **Console-tag** — wordmark opcional `assets/console-tag.png` impresso na
  base do console, alinhado à esquerda, em toda tela que mostra o slot.
- **Exemplo headless da cena** — `cargo run -p sixteen-platform
  --example cart_scene` renderiza o encaixe com arte real em BMPs, sem
  abrir janela, para inspeção e ajustes.

## [0.10.0] - 2026-09-18

### Adicionado

- **Rolagem no painel da estante quando o conteúdo não cabe** — back
  cover, cartucho, lançamento e o resto das informações do jogo agora
  rolam (botões "^ Cima"/"v Baixo", que só aparecem quando fazem falta)
  em vez de simplesmente cortar o que não coube.
- **Tela cheia por padrão numa instalação nova** — sem `sixteen.cfg`
  ainda (primeira execução), o app já abre em tela cheia; "Tela cheia" em
  Configurações continua desligando/religando quando quiser.
- **Botão de fechar o app**, canto superior esquerdo, presente na tela
  inicial, na estante (grade, filtro, histórico) e nas configurações —
  clicável a qualquer momento, sem precisar de barra de título do sistema
  (relevante agora que o padrão é tela cheia). Ausente durante uma
  partida de propósito: Desligar/Ejetar já cobrem sair de um jogo, e um
  botão a mais ali só aumentaria o risco de fechar o app inteiro por
  engano.
- **`assets/backcover/` também é criada sozinha na primeira execução**,
  junto das outras três pastas de arte local — antes só existia se o
  usuário criasse à mão.
- **Back cover no painel da estante**, maior que o cartucho e logo
  acima dele (mesmo esquema de arte local já usado por capa/logo/
  cartucho, `assets/backcover/<rom>.*`, independente dos outros três;
  nada aparece se não houver arquivo).
- **Animação de inserir/ejetar cartucho** — a arte do cartucho no painel
  (quando existe uma local) desliza de cima para baixo revelando aos
  poucos ao escolher um jogo na estante, com um som de deslize suave e um
  clique firme no final; ejetar (com o console já desligado) faz o
  inverso, um clique seco e a arte recolhendo de baixo para cima. Sem
  cartucho local nenhum, nada muda — a animação não teria o que mostrar.
- **Estante: filtro de busca por título** — uma caixa no canto superior
  direito da estante; clicar nela e digitar filtra a grade/lista por
  título (substring, sem diferenciar maiúsculas), com Enter aplicando e
  Esc cancelando o rascunho. Mostra "N de M games" enquanto filtrado.
- **Estante: "jogados recentemente"** — uma faixa própria acima da
  grade/lista com os últimos 5 jogos jogados (por `last_played_at`),
  navegável e clicável como qualquer tile; some enquanto um filtro está
  ativo (o objetivo ali é achar um jogo específico, não recapitular o
  que já foi jogado).
- **Estante: indicador de rolagem** — uma barra fina na borda direita da
  grade, com posição/tamanho proporcionais ao quanto ainda falta rolar;
  a rolagem em si (roda do mouse, d-pad, page up/down) já funcionava,
  só não tinha nenhuma pista visual de que a lista continuava.
- **Painel da estante mostra informações extras do DAT No-Intro**, quando
  o arquivo carregado tiver campos além do nome canônico (`<description>`/
  `<year>`/`<publisher>`/`<manufacturer>`/`<category>`) — nada aparece se
  o DAT não tiver essa informação ou não estiver carregado.
- **Painel da estante ganhou a arte de cartucho**, mesma exibida durante
  o jogo, quando existir `assets/cartridge/<rom>.*` (antes só usada na
  hora de jogar, nunca mostrada na própria estante).
- **Ícone do app e logo do console novos** — um ícone de verdade
  (macOS/Windows/Linux, gerado a partir de uma arte fornecida pelo
  usuário) substitui o anterior; a tela idle ganhou um logo padrão
  embutido no binário (`assets/console.png`, se existir, continua tendo
  prioridade — mesma regra de "arquivo local vence" das outras artes).
- **Versão do app e do núcleo snes9x na plaqueta do gabinete** — o mesmo
  texto que já mostrava "SixteeN" no rodapé da tela (em toda tela,
  não só a estante) agora inclui a versão do app e, com um núcleo
  carregado, a versão que o próprio snes9x reporta.
- **Verificação de atualização ao abrir o app** — checa o GitHub por uma
  release mais nova e o buildbot do libretro por uma build mais recente
  do núcleo instalado (só quando esse núcleo foi baixado pelo próprio
  app — um núcleo colocado à mão não tem base de comparação e nunca é
  sinalizado); acha algo, mostra um aviso de tela cheia na tela idle,
  dispensável com um clique/botão. Roda em segundo plano, sem bloquear a
  abertura do app, e falha em silêncio em qualquer problema de rede.
- **Nova opção em Configurações**: "Verificar atualizações ao abrir"
  (sim/não, ligada por padrão) — desliga a checagem acima.
- **Cartucho maior no painel** (durante o jogo e na estante) — de 150px
  pra 210px de altura, mesma proporção do resto da arte, só maior.
- **LED vermelho de power em cima do botão Ejetar**, igual o console
  original: aceso enquanto o console está ligado, apagado (vermelho
  escuro) enquanto desligado.
- **Estante: título "todos os jogos"** acima da grade/lista geral,
  mesmo tratamento que "jogados recentemente" já tinha.
- **Painel da estante ganhou mais informações do jogo** mesmo sem DAT
  ou arte local: tamanho do arquivo, há quanto tempo foi jogado pela
  última vez (ou "nunca") e o nome interno do cabeçalho da ROM quando
  difere do título mostrado.
- **Data de lançamento no painel** — quando o No-Intro DAT carregado
  tiver o ano do jogo, aparece logo no topo do painel (onde antes ficava
  a contagem de partidas).
- **Ano e editora embutidos no app, sem precisar de DAT nenhum** — uma
  tabela CRC32 → ano/editora gerada a partir do datfile SNES do
  [TOSEC](https://www.tosecdev.org/) (que não tem esses campos como
  atributos próprios — foram extraídos do nome que o TOSEC dá a cada
  jogo, ex. `"Chrono Trigger (1995)(Square)(US)"`) vem junto do binário.
  Um No-Intro DAT carregado pelo usuário continua tendo prioridade
  quando concorda em ter a mesma informação; sem DAT nenhum, o painel
  já mostra "lançamento"/"editora" pra praticamente qualquer ROM de
  SNES, de fábrica. Ver `THIRD-PARTY-NOTICES.md` pra o porquê de só o
  ano/editora (fatos nus) serem embutidos, não o nome/descrição do
  TOSEC em si.
- **Cobertura de ano/editora ampliada com o dat oficial do No-Intro** —
  algumas revisões/regiões de ROM (ex. "(Rev 1)") não batem com nenhuma
  entrada que o TOSEC catalogou por CRC32, mesmo conhecendo o jogo sob
  outro dump. Usando a relação `id`/`cloneofid` do dat do No-Intro (só
  essa relação, nenhum texto dele) pra agrupar CRC32s do mesmo jogo, o
  ano/editora que o TOSEC já tinha pra uma revisão passa a valer também
  pras outras que ele não catalogou sozinho — mais 578 CRC32 cobertos
  (de 3893 pra 4471 no total).
- **Tempo total de jogo**: o painel da estante mostra quanto tempo cada
  jogo já foi jogado no total (acumulado entre sessões), gravado num
  sidecar `playtime.txt` na pasta de cada jogo, mesmo esquema dos outros
  arquivos por jogo (`cheats.txt`, `sram.srm`).
- **Botão "Histórico"** na estante, ao lado do filtro de busca: lista
  todos os jogos com tempo de jogo registrado, do mais jogado pro menos
  jogado (tempo total, todo o período), clicável pra lançar direto
  qualquer um deles.
- **Botão "Renomear ROMs para o padrão No-Intro" em Configurações** —
  renomeia (por CRC32, contra o `nointro.dat` carregado) todo arquivo em
  `roms/` cujo nome não bate com o nome canônico do DAT; move junto
  qualquer save/anotação/cheat/tempo de jogo e capa/logo/cartucho local
  já associados ao nome antigo, pra nada ficar órfão. Ação manual, sob
  clique — não roda sozinho ao escanear.

### Removido

- **"categoria"/"descrição" (do DAT No-Intro) e "nome interno" (do
  cabeçalho da ROM) sumiram do painel** — informação bruta demais pra
  quem só quer jogar; o painel volta a ter espaço garantido pras linhas
  que sobram (tamanho, jogado, tempo total).

### Alterado

- **O relógio da sessão passou a contar só com o console ligado** — antes
  contava desde o momento em que o jogo era inserido, incluindo tempo
  desligado (tela de estática); agora pausa no "Desligar" e retoma de
  onde parou no "Ligar", igual ao tempo total de jogo que ele alimenta.

- **Estante: listagem geral sempre em ordem alfabética**, independente
  da opção `--order` — a faixa "jogados recentemente" já cobre achar o
  que foi jogado há pouco, então a grade principal virou uma navegação
  A-Z simples e previsível.

### Corrigido

- **Linhas de "editora"/"ano" do painel da estante podiam desenhar por
  cima dos botões Voltar/Configurações** — o corte de espaço só
  verificava se cabia a linha do rótulo, não a do valor logo abaixo;
  descoberto ao aumentar o back cover (mais alto = menos sobra antes do
  limite). Agora as duas linhas são verificadas juntas antes de
  desenhar qualquer uma.
- **O painel da estante ficava dentro do "tubo" da TV**, sofrendo o mesmo
  warp/curvatura da grade de jogos — texto e capas distorcidos como se
  fossem sinal de vídeo. Agora é desenhado fora do tubo, plano, igual ao
  painel lateral já usado durante o jogo (mesma área/mesmos botões
  Voltar/Configurações, só que agora sem distorção).
- **Acentuação e ortografia em todos os textos do app** — "Configuracoes"
  virou "Configurações", "Nucleo" virou "Núcleo", "sessao" virou "sessão",
  e por aí vai, em toda tela (idle, estante, configurações, painel do
  jogo, caderno de anotações, aviso de atualização). De brinde, um bug
  real encontrado no processo: o texto que quebra linha (`text_wrapped`)
  media a largura em *bytes*, não em caracteres — um acento (2 bytes,
  1 caractere visível) fazia a conta de quebra de linha errar, e uma
  palavra acentuada bem no ponto de corte podia derrubar o app (`split_at`
  cortando no meio de um caractere multi-byte). Corrigido antes de gerar
  qualquer novo texto acentuado.

## [0.9.0] - 2026-09-17

### Adicionado

- **Filtro ativado/desativado na modal de Cheats**: três botões
  ("Todos"/"Ligados"/"Desligados") ao lado da busca, filtrando pelo
  estado atual de cada cheat em vez de (ou junto com) o texto digitado.
- **Painel: até uma nota de texto e/ou uma imagem fixada** — o bloco
  "notas" do painel lateral, que já mostrava uma imagem fixada, agora
  também pode mostrar uma anotação de texto fixada (as duas são
  independentes: pode aparecer só uma, as duas juntas, ou nenhuma).

### Alterado

- **Painel: cheats ativos viram só uma contagem** ("1 cheat ativado" /
  "15 cheats ativados") em vez de listar a descrição de cada um — a
  lista completa (com checkbox) já vive na modal de Cheats; repeti-la no
  painel só ocupava espaço que podia faltar pra outras seções num jogo
  com vários cheats ligados ao mesmo tempo.

### Corrigido

- **A contagem de cheats ativos no painel nunca aparecia** — um bug real,
  de antes desta sessão: `set_cheats` (que grava a lista no painel) era
  chamado *antes* de `set_panel`, e `set_panel` sempre recria o bloco do
  zero (inclusive a lista de cheats, voltando a ficar vazia) — o painel
  achava que nenhum cheat estava ligado, sempre, mesmo com vários
  ativados de verdade. Corrigido invertendo a ordem das duas chamadas.

## [0.8.0] - 2026-09-16

### Adicionado

- **Anotações de texto viram 15 slots visíveis, iguais aos prints**: a
  página esquerda do caderno (antes só um botão "Escrever anotacao" que
  sempre acrescentava uma página nova a um arquivo só, sem jeito nenhum
  de ver o que já tinha sido escrito) agora mostra o conteúdo salvo,
  com `< anterior`/`proxima >` pra navegar entre as 15, "Fixar" (protege
  de sobrescrita e exclusão, igual já funcionava pros prints),
  "Escrever"/"Editar" (pré-preenchido com o texto já salvo) e um "Apagar"
  novo (desabilitado num slot fixado ou vazio). Anotações escritas antes
  dessa revisão (no antigo `notas.txt`) são migradas automaticamente pros
  slots numerados na primeira vez que o jogo abre depois da atualização.

- **Busca na modal de Cheats**: um campo "Buscar..." filtra a lista pelo
  texto digitado (case-insensitive, em qualquer parte da descrição) —
  necessário depois da base crescer pra milhares de códigos por jogo em
  alguns casos.

### Corrigido

- **Textos quebrados/sobrepostos nas modais** (Cheats, mas o bug valia
  pra qualquer botão): um rótulo maior que a caixa desenhava por cima da
  coluna vizinha em vez de cortar — inofensivo enquanto todo rótulo era
  curto ("Slot 3"), virou visível assim que a modal de Cheats passou a
  mostrar descrições da base do libretro-database. Rótulo longo demais
  agora corta com reticências (`...`); a coluna também ficou bem mais
  larga por padrão (calculada a partir do rótulo mais comprido da lista,
  não mais um valor fixo de 200px), então a maioria nem chega a cortar.
- Descrições de cheat que vinham com `&quot;`/`&amp;`/etc. escapado (HTML)
  na base agora aparecem com o caractere de verdade.

## [0.7.0] - 2026-09-16

### Adicionado

- **Cheats ganharam seu próprio menu**: um botão "Cheats" na lista de
  comandos (ausente quando a cartucho não tem nenhum código curado) abre
  uma modal com a lista de códigos — clicar num deles liga/desliga na
  hora, sem fechar a modal, igual ao antigo checklist do caderno.
- **Sistema de pin no painel**: o bloco "notas" do painel lateral só
  aparece quando pelo menos um dos 15 slots está fixado — antes mostrava
  a miniatura do slot mais recentemente visto/capturado mesmo sem
  ninguém ter pedido pra featurar aquilo ali.
- **Rolagem na modal de Cheats** (e, embutido de graça, em qualquer
  modal futura com muitas linhas): listas de até ~1200 linhas por coluna
  mostram só uma página por vez, com botões "Cima"/"Baixo" e um contador
  ("1-12/1209") — necessário depois da base de cheats crescer (ver
  Alterado).

### Alterado

- **Base de cheats cresceu de ~20 jogos curados pra base inteira do
  `libretro-database`** (~2400 jogos, ~67 mil códigos) — antes só um
  punhado de jogos escolhidos a dedo tinham cheat nenhum; agora qualquer
  ROM cujo nome de arquivo bate com a convenção usual
  (`Titulo (Regiao).sfc`) tem uma chance real de ter cheats prontos. Como
  a base não tem como saber o título interno do cabeçalho de 2000+
  cartuchos sem possuí-los, o casamento mudou de "título do cabeçalho
  SNES" pra "título do arquivo da ROM" (mesma string que `saves/`/`notes/`
  já usam) — ver `crates/domain/src/cheats.rs`.
- **Cheats saíram do caderno de anotações**: a lista de códigos (com
  checkbox) que vivia na página esquerda do caderno agora é a modal
  acima — o caderno voltou a ser só "anotacoes" (texto livre + álbum de
  prints).
- **Corrigido: desligar um cheat não desligava o efeito.** Um único
  `retro_cheat_set(indice, false, ...)` não é suficiente pra desfazer um
  patch de memória sustentado em todo core — a linha aparecia como
  desligada mas o jogo continuava com o cheat ativo. Agora todo toggle
  reseta e reaplica o estado inteiro de cheats (mesma sequência que o
  carregamento inicial já usava).
- **Corrigido: um código de cheat longo o bastante travava o app** —
  reproduzido de verdade durante o desenvolvimento (`SIGABRT`, estouro de
  buffer na pilha dentro do `retro_cheat_set` do core snes9x-libretro,
  com um código de 602 caracteres/67 endereços encadeados). A geração da
  base agora descarta qualquer código acima de 96 caracteres, e
  `cheats.rs` tem um teste de regressão fixando esse limite.

### Removido

- **"Avancar quadro" do caderno de anotações** — um botão de depuração
  (avançar um quadro com o jogo pausado) que não tinha uso real pra quem
  joga; o "Continuar" que sobrou ocupa a largura toda no lugar dos dois
  meio-a-meio.

## [0.6.0] - 2026-09-15

### Adicionado

- **Modais de Salvar/Carregar/Printscreen**: clicar em qualquer um dos três
  pausa o jogo e abre uma tela dedicada com os slots pra escolher — 10 pra
  save state, 15 pro print — em vez de um contador que precisava ser
  clicado várias vezes antes. O print ganhou uma etapa a mais: depois de
  escolher o slot, um campo de texto (opcional, até 40 caracteres) nomeia
  a captura.

### Alterado

- **Botão "Pausar" removido — "Nota" virou "Anotacoes"**: agora é o único
  caminho pro caderno (pausa o jogo e já abre a tela de anotações/cheats).
  A captura de tela que "Nota" fazia direto virou o botão "Printscreen"
  (ver Adicionado).
- **`saves/` organizado por jogo**, mesma convenção de `notes/`:
  `saves/<título>/0.state` .. `9.state`, `sram.srm`, `cheats.txt` — antes
  eram arquivos soltos direto em `saves/`, nomeados pelo hash SHA1 da ROM
  (`<hash>.state0`, `<hash>.srm`, `<hash>.cheats`), ilegíveis por quem
  fosse abrir a pasta a mão. Efeito colateral bem-vindo: uma ROM que falha
  a identificação (hash indisponível) agora salva normalmente — antes
  ficava sem save state nenhum ("no state slot (unidentified ROM?)"),
  já que não tinha hash pra nomear o arquivo.

### Removido

- **Botão "Turbo"** e o fast-forward que ele ligava — junto com o próprio
  conceito de rodar quadros extra sem áudio/run-ahead
  (`FF_SPEED`/`Input::fast_forward`).

## [0.5.0] — 2026-09-15

### Adicionado

- **Botão "Configuracoes" na tela inicial**, ao lado de "Inserir cartucho"
  — antes configurações só abria pela tecla `O` na estante, sem caminho
  nenhum por mouse/gamepad a partir da tela inicial.
- **Comandos novos no painel, em jogo**: Pausar, Nota, Nota slot,
  Salvar/Carregar (slot atual), Slot (cicla) e Turbo — todos clicáveis, ao
  lado dos já existentes Power/Ejetar/Reset.
- **Caderno de pausa interativo**: botões "Continuar" e "Avancar quadro" —
  antes era só leitura, exigia a tecla `P` pra sair.
- **Botões "Voltar"/"Configuracoes" na estante**, no rodapé da ficha.
- **Arte de cartucho no painel** (`assets/cartridge/<rom>.*`, mesma
  convenção de nome do logo/capa) — mostrada abaixo do logo, independente
  dele.
- **15 slots fixos de captura por jogo** (`notes/<nome do jogo>/01.png` ..
  `15.png`, botão "Nota slot" escolhe qual): o caderno de pausa pagina por
  eles ("< anterior"/"proxima >", contador "N/15", "vazio" pros que não
  têm nada ainda).
- **Anotação por texto no caderno de pausa**: botão "Escrever anotacao" na
  página esquerda abre um editor de texto livre (até 240 caracteres,
  contador ao vivo), salvo à parte em `notes/<nome do jogo>/notas.txt`.
- **Fixar e nomear slots de nota**: "Fixar" trava o slot mostrado contra
  sobrescrita — "Nota" pula pro próximo slot livre em vez de gravar em
  cima; com os 15 fixados, o próprio botão avisa "sem espaco" em vez de
  falhar em silêncio. "Nomear print" dá um título curto (até 40
  caracteres) ao slot, mostrado junto da imagem — mesmo editor de texto da
  anotação livre, reaproveitado.
- **Feedback "(feito!)"** nos botões Nota/Salvar/Carregar — clicar mostrava
  zero indicação na tela antes (um usuário clicou Nota sete vezes achando
  que não tinha funcionado — tinha, todas as vezes).
- **Dica "(pausar pra editar)"** no texto informativo de cheats do painel —
  sem ela não havia como saber que o interruptor de verdade mora no
  caderno de pausa.
- **Logo do console na tela inicial** (`assets/console.png`, opcional) —
  mostrado no lugar do logo do jogo; sem o arquivo, cai pro nome
  "SixteeN" em texto, mesmo comportamento do logo por jogo faltando.

### Alterado

- **Fonte maior e antisserrilhada** em todo o app (Noto Sans Mono, ~2.5×
  maior que o bitmap 8×8 original) — também ganhou suporte a acentos
  (á, ã, ç, é, õ...), que antes viravam `?`.
- **Nenhum comando usa mais teclado** — Power/Ejetar/Reset/Pausar/save-load
  state/slot/turbo/nota e toda navegação de menu (estante, configurações,
  tela inicial, caderno de pausa) são só mouse/gamepad agora. A única
  exceção deliberada é a anotação por texto (ver acima) — escrever texto
  exige teclado por definição. O único OUTRO teclado que sobra por padrão
  é o D-pad/botões do próprio SNES (nem todo mundo tem gamepad pra jogar).
  A tela de configurações ganhou clique de verdade (não tinha nenhum
  antes).
- **Cheats saíram do painel, foram pro caderno de pausa**: no painel (jogo
  rodando) agora são só texto informativo — os que estão ligados, sem
  clique; o interruptor de verdade (clique liga/desliga) mudou pro caderno
  de pausa, que tinha espaço de sobra e já parava o jogo de consumir
  input. Abriu espaço no painel pra arte de cartucho e os comandos novos.
- **Busca por digitação removida da estante** — não sobra pra que serviria
  sem teclado.
- **Capas da estante em paisagem, não retrato** (200×150, ~30% maiores) —
  a arte que os jogadores realmente têm é capa de frente horizontal, não
  retrato estilo lombada; o tile antigo (150×200) deixava a imagem
  espremida numa moldura alta com sobra de espaço vazio.
- **Arte de cartucho maior no painel** (90px → 150px de altura).
- **Power e Reset viraram chaves gangorra roxas**, estilizadas como as do
  console de verdade, no lugar de mais duas linhas de texto — Power é um
  alternador de verdade (fica onde foi deixado), Reset é momentâneo (sobe
  no clique, desce sozinho logo em seguida). Ejetar ficou entre as duas,
  no mesmo espaço que o slot do cartucho ocupa no hardware real.
- **Escolher um jogo só insere o cartucho, não liga o console sozinho** —
  igual ao hardware de verdade: a tela mostra o cartucho encaixado e o TV
  ainda apagado até o jogador clicar Power. (A captura headless de
  desenvolvimento, `emu-run --shot` sem `--shot-off`/`--debug-shot-pause`,
  seguiu ligando sozinha — não há como clicar Power num teste sem tela.)
- **Tela inicial = tela de "cartucho ejetado"**, a mesma tela agora nos
  três casos (abrir o app, voltar da estante, ejetar um jogo): logo do
  console no lugar do logo do jogo, "Inserir cartucho" no lugar da arte
  de cartucho, "Configuracoes" movido pro rodapé do painel (mesmo lugar
  do relógio de sessão durante o jogo) em vez de empilhado com "Inserir
  cartucho".

### Removido

- **Botão "Screenshot"** (BMP da janela inteira) — não sobrou uso real pra
  ele depois que "Nota" passou a servir de registro do jogo.

Ver `docs/fase-0.md`/`fase-2.md`/`fase-3.md`/`fase-4.md`, seções
"Revisão (2026-09-14)", pelo detalhe completo desta leva.

## [0.4.1] — 2026-09-14

### Corrigido

- **Pastas no macOS**: a raiz portátil (`roms/`, `core/`, `assets/`,
  `saves/`, `notes/`, `sixteen.cfg`) ficava ao lado do `.app` — na
  prática, dentro de `/Aplicativos` depois de instalar pelo DMG, o que não
  é gravável/esperado nesse SO. No macOS a raiz agora é sempre
  `~/Documents/SixteeN` (criada no primeiro uso), independente de
  onde o `.app` foi parar; Windows/Linux continuam com a pasta ao lado do
  executável. Uma migração automática (mesmo espírito da migração de
  `saves`/`notes` do local antigo pré-portátil) copia o conteúdo da raiz
  antiga ao lado do `.app` pra dentro de `~/Documents/SixteeN`, uma
  vez, se esta ainda estiver vazia — quem já rodou o DMG 0.4.0 e colocou
  ROMs lá não perde nada.

## [0.4.0] — 2026-09-14

### Adicionado

- **Tela inicial** (TV off + botão "Inserir cartucho" no lugar do logo):
  agora é o estado raiz do app — aparece na abertura, depois de ejetar um
  jogo e ao dar Esc na estante (que antes fechava o app direto).
- **Botões clicáveis** de Power/Ejetar/Reset no painel lateral, no lugar da
  legenda de texto — primeiro suporte a clique de mouse no app.
- **Estante clicável**: clicar numa capa/linha seleciona, clicar de novo
  lança o jogo.
- **Lista estilo multicart** quando nenhum jogo da estante tem capa
  carregada ainda, em vez de uma grade de tiles vazios.
- A estante agora mostra o chuvisco de sinal off levemente por baixo o tempo
  todo (antes só durante a entrada vinda de um eject).

### Corrigido

- Depois de ejetar, o painel ficava com os botões do jogo anterior em vez do
  botão "Inserir cartucho" — não dava pra abrir a estante de novo por
  clique. `Cabinet::clear_panel` (novo) limpa o painel ao entrar na tela
  inicial.
- **Ligar de novo**: desligar o console (`Esc`/botão Power) era uma via de
  mão única — só dava pra ejetar depois. `Esc`/Power agora alternam os dois
  sentidos; ligar de novo retoma o jogo exatamente de onde parou (sem
  recarregar), com um chuvisco espelhado (`power_on_burst`) subindo até um
  pico breve. O botão do painel também troca a legenda pra "Ligar" e fica
  aceso nesse estado, em vez de ficar preso em "Desligar" apagado.

### Alterado

- O cartucho não aparece mais encaixado no console durante a partida.

### Removido

- **ScreenScraper**: sem raspagem online — capa e logo agora vêm de arte
  local em `assets/cover/`/`assets/logo/`, casada pelo nome do arquivo da
  ROM. A ficha da estante perdeu ano/desenvolvedora/gênero/sinopse; sobrou
  título + contagem de jogadas.
- **Catálogo SQLite**: sem banco — o app escaneia `roms/` a cada abertura e
  guarda só contagem de jogadas/datas num `library.json` ao lado do
  executável. Binários `library` e `scrape-test` removidos (sem banco pra
  popular/inspecionar, sem ScreenScraper pra testar).

### Adicionado (continuação)

- **App portátil**: `roms/`, `core/`, `assets/{cover,logo,cartridge}/`,
  `saves/`, `notes/`, `sixteen.cfg` e `library.json` moram ao lado do
  executável (do `.app` no macOS, não dentro dele) — sem instalação, sem
  `~/.local/share`. Uma cópia única do `saves/`/`notes/` antigo migra
  sozinha na primeira execução, se existir.
- **Nomes via No-Intro**: um `nointro.dat` opcional ao lado do executável dá
  o título canônico de cada jogo (casado pelo CRC32 headerless), resolvido
  no scan — sem raspagem, sem espera.
- **Baixar/atualizar o núcleo snes9x** pelo menu de configurações, direto do
  buildbot do libretro — sem precisar colocar o arquivo à mão.
- **Moldura trava em 16:9**: num monitor ultrawide (ou janela redimensionada
  pra uma forma esquisita) sobra faixa preta nas laterais em vez de esticar
  o gabinete/tubo.

## [0.3.1] — 2026-09-11

### Corrigido

- **DMG "corrompido"**: era o Gatekeeper, não corrupção de verdade — sem
  assinatura nenhuma, o macOS recusa um `.app` baixado da internet com
  "está danificado", sem alternativa. `build-dmg.sh` agora assina ad-hoc
  (`codesign --force --deep --sign -`, sem precisar de conta de
  desenvolvedor Apple); o aviso vira o padrão "desenvolvedor não
  verificado", com "Abrir mesmo assim". Notarização de verdade (sem aviso
  nenhum) precisaria de conta paga da Apple — fica pra depois, se topar.

## [0.3.0] — 2026-09-11

### Adicionado

- **Menu de configurações**: `O` na estante abre controles (rebind das 27
  ações, tecla capturada na hora), ScreenScraper (ativar + Dev ID/Dev
  Password) e run-ahead/tela cheia — três listas achatadas, salva em
  `config.toml` a cada mudança. `config.toml` ganhou `[screenscraper]`;
  `Config::resolve_screenscraper` prioriza isso sobre `$SS_DEVID`/
  `$SS_DEVPASSWORD` (que continuam funcionando como fallback).
  `Platform::poll_menu` virou `poll_menu(MenuMode)` (`Nav`/`TextEntry`/
  `CaptureKey`) — a plataforma não tinha como capturar uma tecla crua pra
  rebind nem digitar texto além de minúsculas+espaço; `char_for_key` agora
  lê Shift pra maiúscula/símbolo.
- **Pacotes de verdade**: `.github/workflows/release.yml` gera, a cada tag
  `vX.Y.Z`, um DMG (macOS), um zip com os `.exe` autocontidos (Windows) e
  um AppImage (Linux) — as três com SDL3 vendorizado, sem depender de nada
  instalado na máquina de quem baixa. Scripts em `packaging/` (`build-dmg.sh`,
  `build-appimage.sh`) montam o pacote a partir do binário já compilado;
  `crates/app/build.rs` embute o ícone no `.exe` do Windows. O core do
  snes9x e as ROMs continuam de fora (ver `THIRD-PARTY-NOTICES.md`).
- **Diretório de dados multiplataforma**: `sixteen_app::dirs` resolve
  `~/.local/share/sixteen` / `~/.config/sixteen` quando
  `$HOME` existe (todo o comportamento de antes, sem mudança) e cai pra
  `%APPDATA%\sixteen` quando não existe — o caso de um `.exe`
  aberto no Explorer sem terminal nenhum por perto, onde `$HOME` nunca
  esteve definido.
- **Núcleo padrão**: sem `--core`/`$SIXTEEN_CORE`, o `sixteen` agora
  procura `snes9x_libretro.{dylib,so,dll}` em `<diretório de dados>/core/`
  antes de desistir — o caminho que sobra pra um pacote de verdade (DMG/exe/
  AppImage), que abre sem argumento nenhum.

## [0.2.0] — 2026-09-11

Fases 2, 3 e boa parte da 4 do [plano](docs/plano-emulador-moldura.md): o
catálogo e a estante, a moldura de verdade (gabinete, tubo, ritual de
ligar/desligar), e o painel lateral com comandos, cheats, caderno de
capturas e tela de pausa. Sem anotação escrita por teclado ainda (falta o
subsistema de entrada de texto) e sem a tabela manual de senhas/dicas.

### Adicionado

- **Catálogo** (`sixteen-domain`): `library::scan` varre uma pasta
  recursivamente e hasheia os ROMs; `Catalog` é um cache SQLite (`rusqlite`
  bundled) com as tabelas `rom` e `meta`, ordenação de estante (§3.1: último
  jogado → recém-adicionado), `unscraped`, `prune_missing`.
- **ScreenScraper**: `GameInfo` (antes `GameMedia`) traz ano, desenvolvedora,
  editora, gênero, jogadores, sinopse e a capa `box-2D`; `Client::download`
  salva arte em disco; erro de cota agora é distinto.
- Binário **`library`** (`scan` / `scrape` / `list`) para montar e preencher o
  catálogo pela linha de comando.
- **Seletor** (`selector`): estante rolável de capas com painel de detalhes,
  navegação por gamepad/teclado, busca por digitação e preenchimento
  progressivo das capas numa thread. Imprime o caminho da ROM escolhida.
  Camada 2D nova em `sixteen-platform` (`Ui`: rects, texto `font8x8`,
  imagens) e `Platform::poll_menu`.
- Binário **`sixteen`**: estante → jogo → estante num processo só, sem shell.
  O laço do emulador virou `sixteen_app::runner::run_game` e o da estante
  `sixteen_app::shelf::run`; `emu-run` e `selector` agora são cascas finas em
  volta desses módulos. `UiEvent::CloseRequested` novo separa "voltar" (Esc) de
  "encerrar" (fechar janela / Cmd-Q). `scripts/play.sh` removido (obsoleto).
- **Scrape sob demanda** na estante: com `SS_DEVID` / `SS_DEVPASSWORD` no
  ambiente, o jogo em foco sem ficha é scrapeado numa thread (um pedido por
  jogo, ~700 ms entre chamadas, para ao esgotar a cota); a ficha e a capa
  entram na hora. `--no-scrape` desliga. O download de arte virou
  `sixteen_domain::art::download_art`, compartilhado com o `library scrape`.
- **Ficha completa** no painel: logo `wheel` no topo quando existe (senão o
  título em texto) e sinopse longa numa região recortada (`Ui::clip`) que rola
  sozinha após ~1,3 s parada. `Ui::wrapped_height` (com teste) dimensiona o
  scroll; o decodificador de arte agora também trata os `wheel` (≤512 px, alfa).
- **Gabinete atrás do tubo** (Fase 3): a tela do jogo é recuada num gabinete
  escuro — limpa com a cor do recuo, desenha uma malha de anel
  (`build_bezel_mesh`) da borda da janela até a tela e então o tubo CRT dentro.
  `screen_area` / `fit_aspect_in` dão o vão 4:3 com queixo maior; a malha é
  cacheada por tamanho. A imagem do jogo fica sendo a coisa mais clara do quadro.
- **Janela única** (Fase 3): `Ui` + `Video` viraram um tipo só, `Cabinet`, que
  tem o caminho do jogo (`present_frame`) e o 2D da estante. `sixteen` cria um
  `Cabinet` e passa `&mut` dele pra `shelf::run` e `runner::run_game` — a troca
  estante↔jogo não recria janela. Testes de `screen_area` / `fit_aspect_in`.
- **Estante pelo tubo** (Fase 3): o 2D da estante virou `Cabinet::frame_2d(bg,
  |Screen| …)` — o closure desenha num buffer do tamanho do vão, que é deformado
  pela mesma malha CRT do jogo. `capture_2d` salva isso headless (`selector
  --shot`).
- **Sinal off** (Fase 3): a queda de sinal toca ~0,65 s de
  `Cabinet::present_static` (chuvisco pelo tubo, teto abaixo do branco — sem
  flash) com um zumbido de RF decaindo que corta no fim.
- **"A estante entra por cima"** (Fase 3): a queda de sinal devolve o nível de
  chuvisco em que parou; os 18 primeiros quadros da estante seguinte usam
  `Cabinet::frame_2d_fade_in`, que compõe o chuvisco e a estante juntos (alfa
  da estante subindo por quadro) em vez de cortar direto pra tela limpa.
- **Cartucho no slot** (Fase 3): durante o jogo, `Cabinet::set_cartridge`
  mostra o rótulo (`texture` do ScreenScraper) ou, sem ele, o nome da ROM —
  nunca fica ausente. Procedural (retângulo + arte/texto), mobília do
  gabinete, não passa pelo tubo. A estante manda o `texture_path` escolhido em
  `Pick::Play { texture, .. }`. `emu-run --cartridge-label img.png` testa sem
  catálogo.
- **Comandos do console** (Fase 3, §3.3): `runner::run_game` ganhou um estado
  `powered`. `Esc` desliga (só ligado): descarrega a SRAM, roda a queda de
  sinal, o jogo trava e a tela vira chuvisco contínuo com o cartucho ainda no
  slot — console desligado é um estado, não um beco. `E` (`UiEvent::Eject`
  novo) só ejeta desligado (limpa o slot, sai pro seletor); ligado, a trava
  resiste com um "clunk" de áudio e mais nada. `Backspace` continua resetando,
  só ligado. Fechar a janela sempre funciona, sem cerimônia.
  `emu-run --shot-off` prevê a tela ociosa headless.
- **Painel lateral** (Fase 4, esqueleto): coluna de widgets reais ao lado do
  tubo durante o jogo (não deformada pelo tubo — plano §2), com logo (`wheel`
  do ScreenScraper) ou o nome da ROM no topo e o tempo de sessão no rodapé. O
  gabinete encolhe pra abrir espaço (`panel_rect`, 25 % da janela, 260–520 px);
  o cartucho continua ancorado no canto do gabinete, não do painel. A estante
  continua sem painel, janela inteira. `Pick::Play` ganhou `wheel`;
  `GameSpec::logo` chega em `Cabinet::set_panel` via `runner::run_game`.
  `emu-run --logo img.png` testa sem catálogo.
- **Comandos no painel** (Fase 4, §3.2 item 3): legenda dos três botões do
  console de verdade — Desligar (`Esc`), Ejetar, Reset — logo abaixo do
  logo/título, tecla lida do `KeyMap` atual (respeita `config.toml`, não é
  fixa). `Cabinet::set_panel` ganhou um terceiro parâmetro `commands`;
  extras do emulador (save state, slot, fast-forward) ficam de fora de
  propósito.
- **Marca no gabinete**: selo "SixteeN" impresso no queixo, à esquerda
  do tubo — mobília do gabinete, não da partida, então aparece em todo lugar
  (estante, jogo, console desligado), diferente do cartucho/painel que só
  existem durante o jogo.
- **Cheats com interruptor** (Fase 4, §4.4): `crates/domain/src/cheats.rs`
  embute códigos curados da pasta `cht` do `libretro-database` (CC BY-SA
  4.0 — ver `THIRD-PARTY-NOTICES.md`) para os 19 jogos do catálogo do
  usuário, casados pelo título do cabeçalho SNES, não pelo arquivo/hash.
  `sixteen-emulation::Core` ganhou `cheat_reset`/`cheat_set` (FFI fina
  sobre o libretro). Três teclas novas (`.`/`,`/`/`, rebindáveis) navegam a
  lista e viram o interruptor no painel; o estado liga/desliga persiste em
  `<hash>.cheats` no save-dir. Descrições escritas para o app, sem acento
  (a fonte do painel só cobre ASCII).
- **Captura de tela pro caderno** (Fase 4, §3.4): `N` (rebindável) salva o
  quadro cru do core — sem NTSC, sem tubo, pra ficar legível — como PNG em
  `<notes-dir>/<hash>/<epoch>.png` e acrescenta a entrada em
  `<notes-dir>/<hash>.md`, indexado pelo hash da ROM (sobrevive a rename ou
  re-dump). `GameSpec::notes_dir` novo (`sixteen`:
  `~/.local/share/sixteen/notes/`; `emu-run`: `<save-dir>/notes`,
  `--notes-dir` sobrescreve). O painel ganhou o item 5 do §3.2: miniatura da
  captura mais recente + contador, ausente por completo sem nada capturado.
- **Tela de pausa, leitura** (Fase 4, §3.2/§3.4): `P` abre o caderno do jogo
  em página dupla, sem tubo — não mobília do gabinete, tela própria como o
  seletor. Esquerda: título + contador de capturas (ou um convite a
  capturar, sem nenhuma ainda); direita: a captura mais recente, grande.
  `Cabinet::set_pause_note`/`present_pause`/`capture_pause_bmp` novos.
  Escrita por teclado (precisa de entrada de texto, que a plataforma ainda
  não tem) fica pro próximo incremento.

## [0.1.0] — 2026-09-10

Primeira versão marcada. Cobre as Fases 0 e 1 do
[plano](docs/plano-emulador-moldura.md): o esqueleto das quatro camadas e um
emulador utilitário completo, sem moldura nem seletor.

### Adicionado

- **Workspace de quatro camadas** (`emulation` → `platform` → `domain` → `app`),
  mais o crate folha `ntsc`. CI em Linux/macOS/Windows com SDL3 vendorizado.
- **Emulação** (`sixteen-emulation`): carregador de core libretro em runtime
  com FFI de `libretro.h`, laço de frame (vídeo/áudio/entrada), save states
  (`retro_serialize`), SRAM de bateria (`retro_get_memory_data`).
- **Plataforma** (`sixteen-platform`): janela SDL3, saída de vídeo por malha
  com distorção de barril (tubo CRT via `render_geometry`, vinheta, sem
  scanline), áudio push com guarda de latência, teclado remapeável (`KeyMap`) e
  até dois gamepads.
- **Domínio** (`sixteen-domain`): identificação de ROM (CRC32/MD5/SHA1 sem
  header de copiadora) e cliente ScreenScraper `jeuInfos` que extrai as mídias
  `texture` e `wheel`.
- **NTSC** (`sixteen-ntsc`): `snes_ntsc` 0.2.2 do blargg vendorizado
  (LGPL-2.1+), wrapper seguro e preset `Rf` (visual de antena).
- **`emu-run`**: roda uma ROM com o visual fixo NTSC RF + tubo CRT; 10 slots de
  save state indexados pelo SHA1 da ROM; persistência de SRAM; run-ahead
  (`--runahead`, padrão 1); fast-forward, frame-step, dois jogadores;
  screenshot (F12); `config.toml` para binds de teclado e padrões.
- **`scrape-test`**: verifica a cobertura de `texture`/`wheel` do ScreenScraper
  para uma amostra de ROMs (prova 2 da Fase 0).
- Exemplos `probe` e `state_check` no crate de emulação.

### Notas

- O core do snes9x, ROMs e BIOS **não** acompanham o repositório
  (ver [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) e
  [`docs/fase-0.md`](docs/fase-0.md)).
- O "modo CRT" completo do plano §4.7 (scanline, máscara de fósforo) fica para
  a Fase 3; os três modos de escala originais foram substituídos por essa
  visualização única a pedido.

[Não lançado]: https://github.com/ticianocorral/sixteen/compare/v0.9.0...HEAD
[0.9.0]: https://github.com/ticianocorral/sixteen/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/ticianocorral/sixteen/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/ticianocorral/sixteen/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/ticianocorral/sixteen/compare/v0.5.0...v0.6.0
[0.3.1]: https://github.com/ticianocorral/sixteen/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/ticianocorral/sixteen/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ticianocorral/sixteen/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ticianocorral/sixteen/releases/tag/v0.1.0
