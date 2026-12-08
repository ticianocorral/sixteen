#!/usr/bin/env python3
# Gera o ícone do app — "SN" no estilo da logo: as letras S e N e a faixa
# "RETROCONSOLE SYSTEM", recortadas da logo oficial (site/assets/console-logo.png)
# sobre a placa carvão com listras da etiqueta do cartucho — e exporta todos os formatos do pacote. Rodar de dentro desta pasta:
#   python3 gerar-icone.py
# Saídas: packaging/icon_1024.png, packaging/macos/AppIcon.icns (via
# iconutil, só no macOS), packaging/windows/AppIcon.ico e
# packaging/linux/sixteen{,-512,-1024}.png.

import shutil
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

AQUI = Path(__file__).resolve().parent
PACOTE = AQUI.parent
LOGO = PACOTE.parent / "site" / "assets" / "console-logo.png"

# Desenhado em 2048 e reduzido: as bordas saem limpas em qualquer tamanho.
S = 2048
K = S / 1024

VERMELHO = (231, 11, 23)
CARVAO = (26, 21, 18)
CARVAO_CLARO = (40, 34, 29)


def k(v):
    return round(v * K)


def recortar(semente):
    """O componente vermelho da logo que contém `semente`, como máscara
    (alfa da logo, com a borda antialiased preservada)."""
    im = Image.open(LOGO).convert("RGBA")
    arr = np.array(im)
    alfa = arr[:, :, 3]
    vermelho = (arr[:, :, 0] > 150) & (arr[:, :, 1] < 110) & (alfa > 100)

    def crescer(m):
        d = m.copy()
        d[1:] |= m[:-1]
        d[:-1] |= m[1:]
        d[:, 1:] |= m[:, :-1]
        d[:, :-1] |= m[:, 1:]
        return d

    x, y = semente
    g = np.zeros_like(vermelho)
    g[y, x] = True
    while True:
        n = g
        for _ in range(20):
            n = crescer(n) & vermelho
        if n.sum() == g.sum():
            break
        g = n
    borda = g
    for _ in range(3):
        borda = crescer(borda)
    ys, xs = np.where(g)
    mascara = Image.fromarray(np.where(borda, alfa, 0).astype("uint8"))
    return mascara.crop((xs.min() - 4, ys.min() - 4, xs.max() + 5, ys.max() + 5))


def recortar_marca():
    """O wordmark "SixteeN" da logo — tudo que é vermelho acima da faixa."""
    im = Image.open(LOGO).convert("RGBA")
    arr = np.array(im)
    alfa = arr[:, :, 3]
    vermelho = (arr[:, :, 0] > 150) & (arr[:, :, 1] < 110) & (alfa > 100)
    linhas = np.where(~vermelho.any(axis=1))[0]
    # A primeira linha sem vermelho depois das letras separa a marca da faixa.
    corte = linhas[linhas > 100][0]
    mascara = np.where(np.arange(arr.shape[0])[:, None] < corte, alfa, 0).astype("uint8")
    m = Image.fromarray(mascara)
    return m.crop(m.getbbox())


def recortar_faixa():
    """A faixa "RETROCONSOLE SYSTEM" da logo: vermelha com as letras brancas.
    As letras são buracos na logo e os miolos de R, O etc. são ilhas
    vermelhas soltas, então vale todo o alfa da região, sobre branco."""
    im = Image.open(LOGO).convert("RGBA")
    alfa = np.array(im)[:, :, 3]
    arr = np.array(im)
    vermelho = (arr[:, :, 0] > 150) & (arr[:, :, 1] < 110) & (alfa > 100)
    linhas = np.where(vermelho.any(axis=1))[0]
    topo = linhas[linhas > 705][0]
    base = linhas.max() + 1
    cols = np.where(vermelho[topo:base].any(axis=0))[0]
    caixa = (cols.min(), topo, cols.max() + 1, base)
    vermelho_a = Image.fromarray(alfa).crop(caixa)
    out = Image.new("RGBA", vermelho_a.size, (255, 255, 255, 255))
    verm = Image.new("RGBA", vermelho_a.size, VERMELHO + (255,))
    verm.putalpha(vermelho_a)
    out.alpha_composite(verm)
    return out


def pintar(mascara, cor, altura=None, largura=None):
    if altura:
        largura = round(mascara.width * altura / mascara.height)
    else:
        altura = round(mascara.height * largura / mascara.width)
    m = mascara.resize((largura, altura), Image.LANCZOS)
    solido = Image.new("RGBA", m.size, cor + (255,))
    solido.putalpha(m)
    return solido


def degrade(caixa, topo, base):
    """Retângulo com degradê vertical, do tamanho de `caixa`."""
    x0, y0, x1, y1 = caixa
    w, h = x1 - x0, y1 - y0
    col = np.linspace(0, 1, h)[:, None, None]
    a = np.array(topo, dtype=float)[None, None, :]
    b = np.array(base, dtype=float)[None, None, :]
    px = (a + (b - a) * col).repeat(w, axis=1).astype("uint8")
    return Image.fromarray(px).convert("RGBA")


def mascara_rr(caixa, raio):
    m = Image.new("L", (S, S), 0)
    ImageDraw.Draw(m).rounded_rectangle(caixa, raio, fill=255)
    return m


def camada(caixa, raio, topo, base):
    """Uma peça de plástico: degradê recortado num retângulo arredondado."""
    c = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    c.paste(degrade(caixa, topo, base), caixa[:2])
    c.putalpha(ImageChops.multiply(c.split()[3], mascara_rr(caixa, raio)))
    return c


def sombra(mascara, desloc, raio, opacidade):
    s = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    s.putalpha(mascara.point(lambda v: int(v * opacidade)))
    s = s.filter(ImageFilter.GaussianBlur(raio))
    out = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    out.alpha_composite(s, (0, desloc))
    return out


def icone():
    """Placa de app: o fundo carvão com listras da etiqueta do cartucho, as
    letras "S" e "N" recortadas da logo oficial em vermelho e a faixa
    vermelha da logo embaixo (como o ícone do macOS: quadrado arredondado)."""
    letra_s = recortar((200, 300))
    letra_n = recortar((2300, 363))
    faixa = recortar_faixa()

    # Quadrado arredondado ocupando ~824/1024, a grade de ícones do macOS.
    lado = k(824)
    x0 = (S - lado) // 2
    caixa = (x0, x0, x0 + lado, x0 + lado)
    raio = k(185)
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    placa = camada(caixa, raio, CARVAO_CLARO, CARVAO)
    img.alpha_composite(sombra(placa.split()[3], k(14), k(18), 0.5))

    listras = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    dl = ImageDraw.Draw(listras)
    for i in range(-S, S, k(22)):
        dl.line((i, S, i + S, 0), fill=(255, 255, 255, 9), width=k(7))
    listras.putalpha(ImageChops.multiply(listras.split()[3], placa.split()[3]))
    placa.alpha_composite(listras)
    img.alpha_composite(placa)

    interno = lado - 2 * k(70)
    # Faixa "RETROCONSOLE SYSTEM" da logo, embaixo, na largura das letras.
    barra = faixa.resize((interno, round(faixa.height * interno / faixa.width)), Image.LANCZOS)
    barra_y = caixa[3] - k(80) - barra.height
    # S e N na mesma altura, lado a lado, com o respiro da logo entre elas.
    folga = k(14)
    alt = barra_y - caixa[1] - k(80) - k(50)
    ws = letra_s.width * alt / letra_s.height
    wn = letra_n.width * alt / letra_n.height
    alt = round(alt * min(1, (interno - folga) / (ws + wn)))
    s_img = pintar(letra_s, VERMELHO, altura=alt)
    n_img = pintar(letra_n, VERMELHO, altura=alt)
    total = s_img.width + folga + n_img.width
    lx = (S - total) // 2
    ly = caixa[1] + k(80) + (barra_y - k(50) - caixa[1] - k(80) - alt) // 2
    img.alpha_composite(s_img, (lx, ly))
    img.alpha_composite(n_img, (lx + s_img.width + folga, ly))
    img.alpha_composite(barra, ((S - barra.width) // 2, barra_y))

    # O reflexo do papel brilhante no alto da placa.
    brilho = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(brilho).polygon(
        [(caixa[0], caixa[1]), (caixa[2], caixa[1]),
         (caixa[2], caixa[1] + k(90)), (caixa[0], caixa[1] + k(300))],
        fill=(255, 255, 255, 14))
    brilho.putalpha(ImageChops.multiply(brilho.split()[3], placa.split()[3]))
    img.alpha_composite(brilho)

    return img.resize((1024, 1024), Image.LANCZOS)


def main():
    ic = icone()
    ic.save(PACOTE / "icon_1024.png")
    for tam, nome in ((256, "sixteen.png"), (512, "sixteen-512.png"), (1024, "sixteen-1024.png")):
        ic.resize((tam, tam), Image.LANCZOS).save(PACOTE / "linux" / nome)
    ic.save(PACOTE / "windows" / "AppIcon.ico",
            sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    if shutil.which("iconutil"):
        with tempfile.TemporaryDirectory() as tmp:
            iconset = Path(tmp) / "AppIcon.iconset"
            iconset.mkdir()
            for base in (16, 32, 128, 256, 512):
                ic.resize((base, base), Image.LANCZOS).save(iconset / f"icon_{base}x{base}.png")
                ic.resize((base * 2, base * 2), Image.LANCZOS).save(
                    iconset / f"icon_{base}x{base}@2x.png")
            subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o",
                            str(PACOTE / "macos" / "AppIcon.icns")], check=True)
    else:
        # Sem iconutil (Linux/CI): o Pillow grava o .icns direto.
        ic.save(PACOTE / "macos" / "AppIcon.icns",
                sizes=[(16, 16), (32, 32), (64, 64), (128, 128), (256, 256), (512, 512), (1024, 1024)])
    print("ícones ok")


if __name__ == "__main__":
    main()
