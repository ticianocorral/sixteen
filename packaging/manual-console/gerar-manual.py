#!/usr/bin/env python3
# Gera o "Manual do console" — o PDF que o botão de mesmo nome da tela
# inicial abre no tubo, em português e em inglês (o app escolhe pelo idioma
# da interface). Rodar de qualquer pasta, no macOS com o Chrome instalado:
#   python3 packaging/manual-console/gerar-manual.py
# O leitor de manual do app só mostra páginas com imagem embutida (o pdfium
# não vai no pacote), então cada página é um HTML fotografado pelo Chrome e o
# PDF sai como uma imagem JPEG por página. Só usa a biblioteca padrão.
#
# As capturas ficam em capturas/<nome>-<idioma>.jpg, tiradas do app:
# (SIXTEEN_LANG=pt|en escolhe o idioma)
#   inicial    exemplo console_manual_shot
#   estante    selector --theme wood --shot
#   jogo       emu-run --shot, com notas fixadas em --notes-dir
#   notas      emu-run --debug-shot-pause --shot, com as mesmas notas
#   controles  sixteen --debug-settings controls --shot

import os
import struct
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parent.parent
FONTES = RAIZ / "docs" / "pdf" / "assets" / "fonts"
LOGO = RAIZ / "site" / "assets" / "console-logo.png"
# Saída canônica: embutida no binário (idle.rs inclui estes arquivos).
SAIDA = RAIZ / "crates" / "app" / "assets"
CHROME = os.environ.get(
    "CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")

LARG, ALT, ESCALA = 1000, 1450, 1.3

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
html,body{width:1000px;height:1450px;overflow:hidden}
body{background:#f2ede3;color:#3f3930;font:500 27px/1.42 Archivo,sans-serif;position:relative}
header{height:112px;background:#171411;display:flex;align-items:center;justify-content:space-between;padding:0 56px}
header img{height:58px}
header span{color:#a79f92;font-weight:600;font-size:21px;letter-spacing:.14em;text-transform:uppercase}
main{padding:34px 56px 0}
h1{font:400 52px/1.05 'Archivo Black',Archivo,sans-serif;color:#1c1815;letter-spacing:-.01em;padding-bottom:18px;border-bottom:6px solid #5b4fc0;margin-bottom:26px}
h2{font:400 32px/1.2 'Archivo Black',Archivo,sans-serif;color:#1c1815;margin:28px 0 14px}
p{margin-bottom:18px}
b{color:#1c1815;font-weight:700}
img.tela{display:block;width:888px;height:555px;border-radius:10px;box-shadow:0 0 0 5px #171411}
.leg{font-size:21px;color:#877e70;margin:14px 0 20px}
dl{display:grid;grid-template-columns:var(--r,220px) 1fr;column-gap:22px;row-gap:12px}
dt{font-weight:700;color:#1c1815;padding-left:22px;position:relative}
dt:before{content:'';position:absolute;left:0;top:.5em;width:11px;height:11px;border-radius:3px;background:#5b4fc0}
.nota{background:#e4ddcf;border-left:8px solid #5b4fc0;border-radius:0 12px 12px 0;padding:18px 26px;margin:22px 0;color:#1c1815}
.passo{display:flex;gap:26px;margin-bottom:24px}
.passo i{flex:none;width:68px;height:68px;border-radius:50%;background:#5b4fc0;color:#fff;font:400 36px/68px 'Archivo Black';text-align:center}
.passo b{font-size:32px;line-height:1.25;display:block}
table{width:100%;border-collapse:collapse}
th{background:#171411;color:#f2ede3;text-align:left;padding:11px 18px;font-weight:600}
td{padding:9px 18px}
tr:nth-child(even) td{background:#e4ddcf}
td:first-child{font-weight:700;color:#1c1815}
.sec{display:inline-block;background:#5b4fc0;color:#fff;font-weight:700;border-radius:9px;padding:4px 20px;margin:16px 0 11px}
.d h2{margin:0 0 6px}.d p{margin-bottom:22px}
footer{position:absolute;left:56px;right:56px;bottom:26px;border-top:2px solid #d6cfc1;padding-top:16px;display:flex;justify-content:space-between;font-size:21px;color:#948d82}
footer b{color:#5b4fc0;font-size:25px}
.capa{background:#171411;width:1000px;height:1450px;text-align:center;color:#f2ede3;overflow:hidden}
.capa img.l{width:700px;margin:120px auto 0;display:block}
.capa img.t{width:860px;border-radius:14px;margin:80px auto 0;display:block;box-shadow:0 0 0 2px #3a352f}
.capa h1{border:0;color:#f2ede3;font-size:84px;margin:76px 0 0;padding:0}
.capa h1 em{color:#8d80ee;font-style:normal}
.capa p{color:#b8b0a2;font-size:31px;margin-top:22px}
.capa small{position:absolute;left:0;right:0;bottom:44px;color:#877e70;font-size:22px}
"""


def dl(rot, *itens):
    corpo = "".join(f"<dt>{r}</dt><dd>{x}</dd>" for r, x in itens)
    return f'<dl style="--r:{rot}px">{corpo}</dl>'


def paginas(idioma, versao):
    """As páginas (título, corpo) na língua pedida; a capa vem à parte."""
    def t(pt, en):
        return pt if idioma == "pt" else en

    def tela(nome, legenda):
        return (f'<img class="tela" src="{(AQUI / "capturas" / f"{nome}-{idioma}.jpg").as_uri()}">'
                f'<div class="leg">{legenda}</div>')

    def passo(n, titulo, texto):
        return f"<div class=passo><i>{n}</i><div><b>{titulo}</b>{texto}</div></div>"

    capa = (f'<div class="capa"><img class="l" src="{LOGO.as_uri()}">'
            f'<img class="t" src="{(AQUI / "capturas" / f"jogo-{idioma}.jpg").as_uri()}">'
            + t("<h1>MANUAL DO<br><em>CONSOLE</em></h1><p>instruções de uso — leia antes de ligar</p>",
                "<h1>CONSOLE<br><em>MANUAL</em></h1><p>instructions — read before powering on</p>")
            + "<small>" + t("edição", "edition") + f" {versao} · "
            + t("projeto pessoal, sem fins comerciais", "a personal, non-commercial project")
            + "</small></div>")

    pgs = [
        (t("Comece por aqui", "Start here"),
         "<p>" + t(
             "O SixteeN é um console de 16 bits inteiro desenhado na tela: a TV de tubo, o "
             "painel, o slot do cartucho e as chaves. Tudo funciona com mouse ou controle.",
             "SixteeN is a whole 16-bit console drawn on screen: the tube TV, the panel, the "
             "cartridge slot and the switches. Everything works with a mouse or a controller.")
         + "</p>"
         + passo(1, t("Baixe o núcleo", "Download the core"), t(
             "na primeira vez, a TV mostra um botão para baixar o snes9x, o motor que roda os "
             "jogos. O nointro.dat é opcional.",
             "the first time, the TV shows a button to download snes9x, the engine that runs "
             "the games. The nointro.dat is optional."))
         + passo(2, t("Coloque seus jogos", "Add your games"), t(
             "arquivos .sixt, .sfc, .smc ou .zip na pasta roms/. Depois clique em “atualizar” "
             "na estante.",
             ".sixt, .sfc, .smc or .zip files in the roms/ folder. Then click “refresh” on the "
             "shelf."))
         + passo(3, t("Escolha e ligue", "Pick and power on"), t(
             "abra a estante, escolha um jogo e aperte o POWER do console.",
             "open the shelf, pick a game and press the console's POWER."))
         + "<h2>" + t("A pasta do console", "The console's folder") + "</h2>"
         + dl(190,
              ("macOS", "~/Library/Application Support/SixteeN"),
              ("Linux", "~/.local/share/SixteeN"),
              ("Windows", t("ao lado do sixteen.exe", "next to sixteen.exe")))
         + "<h2>" + t("Dentro dela", "Inside it") + "</h2>"
         + dl(190,
              ("roms/", t("seus jogos", "your games")),
              ("saves/", t("jogos salvos e save states", "game saves and save states")),
              ("notes/", t("anotações e prints", "notes and screenshots")),
              ("assets/", t("artes dos jogos soltos", "art for loose games")),
              ("config/", t("preferências e catálogo", "preferences and catalog")))),

        (t("A tela inicial", "The home screen"),
         tela("inicial", t("sem cartucho, a TV fica fora do ar no canal 3",
                           "with no cartridge, the TV stays off the air on channel 3"))
         + dl(260,
              (t("Estante de games", "Game shelf"), t("escolhe o jogo.", "picks the game.")),
              (t("Manual", "Console manual"), t(
                  "este manual, aberto no tubo.", "this manual, opened on the tube.")),
              (t("Configurações", "Settings"), t(
                  "controles, imagem, som e sistema.", "controls, picture, sound and system.")))
         + "<h2>" + t("Os botões da TV", "The TV's buttons") + "</h2>"
         + dl(260,
              ("POWER", t("liga e desliga o tubo.", "turns the tube on and off.")),
              ("VOLUME", t("o som do jogo.", "the game's sound.")),
              (t("CANAL", "CHANNEL"), t(
                  "3 é o do console; o 4 pega um sinal fraco.",
                  "3 is the console's; 4 picks up a weak signal.")),
              ("MENU", t(
                  "brilho, contraste, cor e nitidez.",
                  "brightness, contrast, color, sharpness.")),
              (t("No canto", "Corner"), t(
                  "fechar, minimizar e maximizar.", "close, minimize and maximize.")))),

        (t("A estante de games", "The game shelf"),
         tela("estante", t("as caixas no móvel, e o jogo escolhido no painel",
                           "the boxes on the shelf, and the chosen game on the panel"))
         + dl(230,
              (t("Jogar", "Play"), t("clique na caixa, ou A no controle.",
                                     "click the box, or A on the controller.")),
              (t("Favoritar", "Favorite"), t("botão roxo do painel, ou X.",
                                             "the panel's purple button, or X.")),
              (t("Buscar", "Search"), t(
                  "pelo nome, também com teclado na tela.",
                  "by name, with an on-screen keyboard too.")),
              (t("Álbum", "Album"), t("os prints de todos os jogos, ou Y.",
                                      "every game's screenshots, or Y.")),
              (t("Histórico", "History"), t("os mais jogados e o tempo de cada um.",
                                            "the most played and the time on each.")),
              (t("Painel", "Panel"), t(
                  "informações, capa traseira, manual e cartucho. IGDB é a nota; "
                  "HowLongToBeat, quanto dura.",
                  "information, back cover, manual and cartridge. IGDB is the rating; "
                  "HowLongToBeat, how long it lasts.")))
         + "<div class=nota>" + t(
             "O móvel é seu: madeira, locadora, rack de som, quarto anos 90 ou fliperama, em "
             "Configurações › estante.",
             "Choose the furniture: wood, rental store, stereo rack, 90s bedroom or arcade, in "
             "Settings › shelf.") + "</div>"),

        (t("Jogando", "Playing"),
         tela("jogo", t("logo, comandos, notas fixadas, console e sessão",
                        "logo, commands, pinned notes, console and session"))
         + dl(200,
              ("POWER", t("liga e desliga. Ao religar, o jogo continua de onde parou.",
                          "on and off. Turn it back on and the game resumes where it stopped.")),
              ("RESET", t("recomeça o jogo; a chave volta sozinha.",
                          "restarts the game; the switch springs back.")),
              (t("EJETAR", "EJECT"), t("solta o cartucho, só com o console desligado.",
                                       "releases the cartridge, only with the console off.")),
              (t("Salvar", "Save"), t("guarda o instante em um de 10 espaços por jogo.",
                                      "keeps the moment in one of 10 slots per game.")),
              (t("Carregar", "Load"), t("volta para um instante guardado.",
                                        "goes back to a saved moment.")),
              (t("Rodapé", "Footer"), t(
                  "o tempo da sessão e quantos cheats estão ligados.",
                  "the session time and how many cheats are on.")))
         + "<div class=nota>" + t(
             "O save do próprio jogo é gravado sozinho. No controle, segure "
             "<b>Select + Start</b> para abrir o menu do jogo.",
             "The game's own save is written automatically. On a controller, hold "
             "<b>Select + Start</b> to open the game menu.") + "</div>"),

        (t("Controles", "Controls"),
         tela("controles", t("Configurações › controles", "Settings › controls"))
         + "<table><tr><th>SNES</th><th>" + t("teclado", "keyboard") + "</th><th>"
         + t("controle", "controller") + "</th></tr>"
         + "".join(f"<tr><td>{a}</td><td>{b}</td><td>{c}</td></tr>" for a, b, c in (
             (t("Direcional", "D-pad"), t("setas", "arrows"),
              t("direcional ou analógico", "d-pad or stick")),
             ("B / A", "Z / X", t("de baixo / da direita", "bottom / right")),
             ("Y / X", "A / S", t("da esquerda / de cima", "left / top")),
             ("L / R", "Q / W", t("ombros", "shoulders")),
             ("Start / Select", t("Enter / Shift direito", "Enter / Right Shift"),
              "Start / Select")))
         + "</table><p style='margin-top:22px'>" + t(
             "Clique num botão do desenho e aperte o novo. O teclado e cada um dos dois "
             "controles têm o seu mapa. Nos menus, A confirma e B volta.",
             "Click a button on the drawing and press the new one. The keyboard and each of the "
             "two controllers have their own map. In menus, A confirms and B goes back.")
         + "</p>"),

        (t("Anotações e prints", "Notes and screenshots"),
         tela("notas", t("o caderno abre dentro da TV, com o jogo pausado",
                         "the notebook opens inside the TV, with the game paused"))
         + dl(200,
              (t("Anotações", "Notes"), t("15 por jogo, com até 120 caracteres cada.",
                                          "15 per game, up to 120 characters each.")),
              ("Prints" if idioma == "pt" else "Shots", t(
                  "15 por jogo. O botão Print do painel fotografa a tela.",
                  "15 per game. The panel's Shot button captures the screen.")),
              (t("Fixar", "Pin"), t(
                  "leva a nota ou o print para o painel. Fixe quantos quiser: as setas passam "
                  "de um para outro.",
                  "puts the note or screenshot on the panel. Pin as many as you like: the "
                  "arrows flip through them.")),
              (t("Nomear", "Name"), t("dá uma legenda ao print.",
                                      "gives the screenshot a caption.")))
         + "<div class=nota>" + t(
             "Um print fixado nunca é sobrescrito. Desafixe antes de apagar ou trocar.",
             "A pinned screenshot is never overwritten. Unpin it before deleting or replacing "
             "it.") + "</div>"),

        (t("Cheats e mau contato", "Cheats and bad contact"),
         "<h2 style='margin-top:0'>Cheat Genius</h2><p>" + t(
             "Ao apertar POWER ou RESET, o Cheat Genius aparece antes do jogo, com a lista de "
             "códigos daquele título.",
             "When you press POWER or RESET, Cheat Genius shows up before the game, with that "
             "title's list of codes.") + "</p>"
         + dl(200,
              ("A", t("liga ou desliga o código.", "turns the code on or off.")),
              ("Start", t("joga com os marcados.", "plays with the marked ones.")),
              ("B", t("joga sem nenhum.", "plays without any.")),
              ("Y", t("digita um código seu, de Game Genie ou RAM.",
                      "types in your own Game Genie or RAM code.")),
              ("X", t("marca um código seu para apagar.", "marks one of your codes for deletion.")))
         + "<p style='margin-top:18px'>" + t(
             "São os botões do Super Nintendo; a tela mostra qual é o do seu controle ou teclado. "
             "Uma luz verde abaixo do console diz quantos cheats estão valendo.",
             "These are the Super Nintendo's buttons; the screen shows which one it is on your "
             "controller or keyboard. A green light below the console tells how many cheats are "
             "on.") + "</p>"
         + "<div class=nota>" + t(
             "Não quer essa tela? Desligue <b>Cheat Genius ao ligar o jogo</b> em Configurações › "
             "jogo.",
             "Don't want this screen? Turn off <b>Cheat Genius at power-on</b> in Settings › "
             "game.") + "</div>"
         + "<h2>" + t("Soprar o cartucho", "Blowing the cartridge") + "</h2><p>" + t(
             "Ligue <b>Mau contato do cartucho</b> em Configurações › jogo e, às vezes, o jogo "
             "não sobe de primeira, como antigamente:",
             "Turn on <b>Cartridge bad contact</b> in Settings › game and, sometimes, the game "
             "won't boot the first time, like in the old days:") + "</p>"
         + dl(60,
              ("1", t("desligue no POWER e aperte EJETAR;", "switch POWER off and press EJECT;")),
              ("2", t("segure o clique (ou Y) para soprar, em sopros curtos;",
                      "hold the click (or Y) to blow, in short puffs;")),
              ("3", t("insira de novo e ligue.", "insert it again and power on.")))
         + "<p style='margin-top:18px'>" + t(
             "Se preferir, ligue também <b>Soprar no microfone</b> e sopre de verdade.",
             "If you like, also turn on <b>Blow into the microphone</b> and really blow.")
         + "</p>"),

        (t("O cartucho digital .sixt", "The digital .sixt cartridge"),
         "<p>" + t(
             "Um arquivo <b>.sixt</b> é o jogo inteiro: a ROM, a caixa, a logo, o cartucho, a "
             "contracapa, o manual e a ficha. Copie um arquivo e o jogo vai completo.",
             "A <b>.sixt</b> file is the whole game: ROM, box, logo, cartridge, back cover, "
             "manual and details. Copy one file and the complete game goes along.") + "</p>"
         + "<div class=nota>" + t(
             "Tem uma ROM solta? Escolha o jogo na estante e aperte <b>Criar .sixt</b>. O app "
             "junta a ROM com as artes dela.",
             "Got a loose ROM? Pick the game on the shelf and press <b>Create .sixt</b>. The app "
             "packs the ROM with its art.") + "</div>"
         + "<h2>" + t("Artes de uma ROM solta", "Art for a loose ROM") + "</h2><p>" + t(
             "O app não busca artes na internet: use as suas. Dê à imagem o mesmo nome da ROM, "
             "sem a extensão.",
             "The app doesn't fetch art online: use your own. Give the image the same name as "
             "the ROM, without the extension.") + "</p>"
         + dl(280,
              ("assets/cover/", t("a caixa, na estante", "the box, on the shelf")),
              ("assets/logo/", t("a logo, no topo do painel", "the logo, at the top of the panel")),
              ("assets/cartridge/", t("o cartucho que entra no slot",
                                      "the cartridge that goes into the slot")),
              ("assets/backcover/", t("a contracapa", "the back cover")),
              ("assets/manual/", t("o manual, em PDF ou uma imagem por página",
                                   "the manual, a PDF or one image per page")))
         + "<h2>" + t("Bom saber", "Good to know") + "</h2>"
         + dl(200,
              (t("Sem arte", "No art"), t(
                  "o jogo vira um cartucho cinza com etiqueta escrita à mão.",
                  "the game becomes a grey cartridge with a handwritten label.")),
              (t("Logo escura", "Dark logo"), t(
                  "ganha um contorno claro sozinha, para aparecer no painel.",
                  "gets a light outline on its own, so it shows on the panel.")),
              (t("Manuais", "Manuals"), t(
                  "a TV mostra PDFs feitos de imagens, como este; os só de texto não abrem.",
                  "the TV shows image-based PDFs, like this one; text-only ones won't open.")))),

        (t("Configurações", "Settings"),
         "<p>" + t("Tudo vale na hora e fica gravado.", "Everything applies right away and is saved.")
         + "</p>"
         + "".join(f"<div class=sec>{nome}</div>" + dl(290, *lista) for nome, lista in (
             (t("jogo", "game"), (
                 (t("Mau contato", "Bad contact"), t("desligado, raro ou anos 90.",
                                                     "off, rare or like the 90s.")),
                 ("Cheat Genius", t("mostra ou não a tela ao ligar o jogo.",
                                    "shows the screen at power-on, or not.")))),
             (t("imagem e som", "picture & sound"), (
                 (t("Tela cheia", "Fullscreen"), t("ligada por padrão.", "on by default.")),
                 (t("Visual da tela", "Screen look"), t(
                     "antena RF, Composite, S-Video, RGB / PVM, Trinitron, LCD ou preto e branco.",
                     "RF antenna, Composite, S-Video, RGB / PVM, Trinitron, LCD or black and "
                     "white.")),
                 (t("Linhas e máscara", "Lines & mask"), t(
                     "as linhas do tubo, à parte do visual.",
                     "the tube's lines, apart from the look.")),
                 (t("Som do jogo", "Game sound"), t("estéreo, ou o alto-falante da TV.",
                                                    "stereo, or the TV's speaker.")),
                 (t("Chiados e burn-in", "Hiss and burn-in"), t(
                     "manias de TV velha, para quem sente falta.",
                     "old TV quirks, for those who miss them.")))),
             (t("estante", "shelf"), (
                 (t("Tema", "Theme"), t("o móvel onde ficam as caixas.",
                                        "the furniture that holds the boxes.")),
                 (t("Sugestão da noite", "Tonight's pick"), t(
                     "sorteia um jogo que você não abre faz tempo.",
                     "draws a game you haven't opened in a while.")),
                 (t("Renomear ROMs", "Rename ROMs"), t(
                     "para o padrão No-Intro; saves e notas vão junto.",
                     "to the No-Intro standard; saves and notes move along.")))),
             (t("sistema", "system"), (
                 (t("Núcleo", "Core"), t("baixa ou atualiza o snes9x.",
                                         "downloads or updates snes9x.")),
                 (t("Atualizações", "Updates"), t("procura versões novas ao abrir.",
                                                  "looks for new versions on launch.")),
                 (t("Idioma", "Language"), t("português ou inglês.", "English or Portuguese.")))),
         ))),

        (t("Precisa de ajuda?", "Need help?"),
         "<div class=d>" + "".join(f"<h2>{q}</h2><p>{r}</p>" for q, r in (
             (t("O jogo não aparece na estante", "A game isn't on the shelf"), t(
                 "confira se o arquivo está em roms/ e clique em “atualizar”.",
                 "check that the file is in roms/ and click “refresh”.")),
             (t("O jogo não liga", "The game won't power on"), t(
                 "sem o núcleo snes9x nada roda: baixe na tela inicial ou em Configurações › "
                 "sistema. Se a tela vier cheia de lixo, é o mau contato: ejete e sopre.",
                 "nothing runs without the snes9x core: download it on the home screen or in "
                 "Settings › system. If the screen is full of garbage, it's the bad contact: "
                 "eject and blow.")),
             (t("O cartucho não sai", "The cartridge won't come out"), t(
                 "EJETAR só funciona com o console desligado. Aperte o POWER antes.",
                 "EJECT only works with the console off. Press POWER first.")),
             (t("A TV está preta", "The TV is black"), t(
                 "ligue o tubo no botão POWER da própria TV, embaixo da tela.",
                 "turn the tube on with the TV's own POWER button, below the screen.")),
             (t("A imagem está com chuvisco", "The picture is snowy"), t(
                 "volte o canal para o 3. O visual de antena também treme um pouco: troque em "
                 "Configurações › imagem e som.",
                 "set the channel back to 3. The antenna look also shimmers a bit: change it in "
                 "Settings › picture &amp; sound.")),
             (t("O controle não responde", "The controller doesn't respond"), t(
                 "reconecte e use <b>Testar botões</b> em Configurações › controles.",
                 "reconnect it and use <b>Test buttons</b> in Settings › controls.")),
             (t("Acendeu uma seta verde", "A green arrow lit up"), t(
                 "há versão nova do app ou do núcleo. Clique nela para ver e atualizar.",
                 "there's a new version of the app or the core. Click it to see and update.")),
         )) + "</div><div style='background:#171411;color:#f2ede3;border-radius:14px;text-align:center;"
              "font:400 46px/108px \"Archivo Black\"'>" + t("bom jogo!", "have fun!") + "</div>"),
    ]
    rodape = t("SixteeN — manual do console", "SixteeN — console manual")
    topo = t("manual do console", "console manual")
    return [capa] + [
        f'<header><img src="{LOGO.as_uri()}"><span>{topo}</span></header>'
        f"<main><h1>{tit}</h1>{corpo}</main>"
        f"<footer><span>{rodape}</span><b>{n}</b></footer>"
        for n, (tit, corpo) in enumerate(pgs, 2)]


def fotografar(html, base):
    """HTML → JPEG de uma página, pelo Chrome sem janela."""
    folhas = "".join(f'<link rel="stylesheet" href="{(FONTES / f"local_{f}.css").as_uri()}">'
                     for f in ("Archivo", "ArchivoBlack"))
    arq, png, jpg = (base.with_suffix(s) for s in (".html", ".png", ".jpg"))
    arq.write_text(f'<!doctype html><meta charset="utf-8">{folhas}<style>{CSS}</style>'
                   f"<body>{html}</body>", encoding="utf-8")
    subprocess.run(
        [CHROME, "--headless=new", f"--user-data-dir={base}-perfil", "--no-first-run",
         "--disable-background-networking", "--hide-scrollbars", "--allow-file-access-from-files",
         f"--window-size={LARG},{ALT}", f"--force-device-scale-factor={ESCALA}",
         f"--screenshot={png}", arq.as_uri()],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
    subprocess.run(["sips", "-s", "format", "jpeg", "-s", "formatOptions", "70", str(png),
                    "--out", str(jpg)], check=True, stdout=subprocess.DEVNULL)
    larg, alt = struct.unpack(">II", png.read_bytes()[16:24])
    return larg, alt, jpg.read_bytes()


def montar_pdf(imagens, titulo):
    """Um PDF mínimo: uma imagem JPEG por página."""
    objs = []

    def obj(corpo):
        objs.append(corpo if isinstance(corpo, bytes) else corpo.encode("latin-1"))
        return len(objs)

    def fluxo(cab, dados):
        return f"<< {cab} /Length {len(dados)} >>\nstream\n".encode() + dados + b"\nendstream"

    obj("<< /Type /Catalog /Pages 2 0 R >>")
    obj("")  # as páginas, preenchidas no fim
    hexa = ("\ufeff" + titulo).encode("utf-16-be").hex()
    info = obj(f"<< /Title <{hexa}> /Creator (SixteeN) >>")
    kids = []
    for larg, alt, jpg in imagens:
        img = obj(fluxo(f"/Type /XObject /Subtype /Image /Width {larg} /Height {alt} "
                        "/ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode", jpg))
        cont = obj(fluxo("", b"q 480 0 0 696 0 0 cm /Im0 Do Q"))
        kids.append(obj(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 480 696] /Contents {cont} 0 R "
                        f"/Resources << /XObject << /Im0 {img} 0 R >> >> >>"))
    objs[1] = (f"<< /Type /Pages /Count {len(kids)} /Kids "
               f"[{' '.join(f'{k} 0 R' for k in kids)}] >>").encode()
    saida, pos = bytearray(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n"), []
    for n, corpo in enumerate(objs, 1):
        pos.append(len(saida))
        saida += f"{n} 0 obj\n".encode() + corpo + b"\nendobj\n"
    xref = len(saida)
    saida += f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode()
    saida += b"".join(f"{p:010} 00000 n \n".encode() for p in pos)
    saida += (f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R /Info {info} 0 R >>\n"
              f"startxref\n{xref}\n%%EOF\n").encode()
    return bytes(saida)


def main():
    versao = next(l.split('"')[1] for l in (RAIZ / "Cargo.toml").read_text().splitlines()
                  if l.startswith("version"))
    with tempfile.TemporaryDirectory() as tmp, \
            ThreadPoolExecutor(4) as pool:
        for idioma, titulo in (("pt", "SixteeN — Manual do console"),
                               ("en", "SixteeN — Console manual")):
            pgs = paginas(idioma, versao)
            bases = [Path(tmp) / f"{idioma}{i:02}" for i in range(len(pgs))]
            pdf = montar_pdf(list(pool.map(fotografar, pgs, bases)), titulo)
            destino = SAIDA / f"console-manual-{idioma}.pdf"
            destino.write_bytes(pdf)
            print(f"{destino.name} ok ({len(pdf) // 1024} KB)")


if __name__ == "__main__":
    main()
