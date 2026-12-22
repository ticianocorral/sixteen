#!/usr/bin/env python3
"""Gera a biblioteca fictícia das capturas do site (site/assets/).

Tudo é desenhado aqui: 25 jogos inventados (caixa, verso, logo, cartucho,
manual), suas ROMs (a ROM de exemplo do app com outro título) e os dois
quadros de "jogo" em pixel art. Nenhum conteúdo de jogo comercial.

Uso: python3 scripts/gen_site_art.py <pasta de saída>
Precisa de Pillow e das fontes DejaVu (Linux).
"""
import math
import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
EXAMPLE = ROOT / "crates" / "app" / "assets" / "example"
DEMO = "SixteeN Demo Cart"
FONTS = Path("/usr/share/fonts/truetype/dejavu")

CREAM = (242, 237, 227)
INK = (20, 17, 24)
RED = (231, 11, 23)

# (título, gênero, cor principal, cor de destaque)
GAMES = [
    ("Aurora Drift", "race", (38, 24, 80), (255, 92, 168)),
    ("Beacon of Brine", "sea", (10, 60, 92), (255, 196, 72)),
    ("Bramble Knight", "castle", (24, 70, 44), (240, 120, 40)),
    ("Cloud Atlas Kid", "platform", (70, 150, 220), (255, 214, 60)),
    ("Comet Courier", "space", (16, 18, 52), (255, 128, 32)),
    ("Copper Canyon", "desert", (150, 62, 30), (255, 210, 110)),
    ("Crystal Burrow", "cave", (46, 20, 74), (90, 230, 220)),
    ("Dune Skipper", "desert", (188, 112, 40), (60, 200, 190)),
    ("Ember Forge", "volcano", (60, 14, 14), (255, 150, 30)),
    ("Frostbite Relay", "snow", (60, 100, 160), (220, 60, 80)),
    ("Gearwork Garden", "platform", (40, 110, 100), (250, 180, 70)),
    ("Harbor Heroes", "sea", (24, 92, 130), (240, 90, 60)),
    ("Jellyfish Jazz", "sea", (30, 16, 70), (255, 120, 200)),
    ("Kite Runners 3000", "race", (10, 80, 96), (255, 230, 80)),
    ("Lantern Lane", "castle", (34, 28, 60), (255, 190, 80)),
    ("Meteor Mallow", "space", (48, 16, 56), (130, 240, 130)),
    ("Moonlit Manor", "castle", (14, 24, 56), (200, 30, 50)),
    ("Neon Nomad", "city", (26, 10, 46), (40, 230, 255)),
    ("Orbit Orchard", "space", (12, 40, 48), (255, 90, 90)),
    ("Pebble Quest", "cave", (80, 56, 40), (170, 220, 80)),
    ("Quasar Quilt", "space", (30, 30, 90), (255, 110, 160)),
    ("Rooftop Ronin", "city", (90, 24, 40), (255, 200, 90)),
    ("Sprout Sprint", "platform", (90, 170, 90), (255, 240, 120)),
    ("Thunder Tram", "city", (20, 40, 80), (255, 220, 40)),
    ("Volcano Vacation", "volcano", (90, 40, 70), (255, 170, 60)),
]
HERO = "Comet Courier"
TITLE_GAME = "Moonlit Manor"


def font(size, name="DejaVuSans-Bold"):
    return ImageFont.truetype(str(FONTS / f"{name}.ttf"), size)


def mix(a, b, t):
    return tuple(int(x + (y - x) * t) for x, y in zip(a, b))


def gradient(w, h, top, bottom):
    im = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(im)
    for y in range(h):
        d.line([(0, y), (w, y)], fill=mix(top, bottom, y / max(h - 1, 1)))
    return im


def illustration(w, h, genre, base, accent, seed):
    rng = random.Random(seed)
    sky_low = mix(base, accent, 0.55)
    im = gradient(w, h, mix(base, INK, 0.35), sky_low)
    d = ImageDraw.Draw(im)

    def ridge(y, amp, color, step=60):
        pts = [(0, h)]
        for x in range(0, w + step, step):
            pts.append((x, y + rng.randint(-amp, amp)))
        pts.append((w, h))
        d.polygon(pts, fill=color)

    def star(x, y, r, color):
        d.polygon([(x, y - r), (x + r / 4, y - r / 4), (x + r, y), (x + r / 4, y + r / 4),
                   (x, y + r), (x - r / 4, y + r / 4), (x - r, y), (x - r / 4, y - r / 4)], fill=color)

    def disc(x, y, r, color):
        d.ellipse([x - r, y - r, x + r, y + r], fill=color)

    dark = mix(base, INK, 0.55)
    if genre == "space":
        for _ in range(90):
            star(rng.randrange(w), rng.randrange(h), rng.choice([2, 3, 3, 8]), CREAM)
        disc(w * 0.76, h * 0.34, h * 0.2, accent)
        d.ellipse([w * 0.58, h * 0.29, w * 0.94, h * 0.39], outline=CREAM, width=7)
        # nave
        d.polygon([(w * .16, h * .72), (w * .52, h * .50), (w * .40, h * .70)], fill=CREAM)
        d.polygon([(w * .16, h * .72), (w * .40, h * .70), (w * .36, h * .86)], fill=(160, 160, 180))
        d.polygon([(w * .16, h * .72), (w * .02, h * .86), (w * .22, h * .76)], fill=accent)
    elif genre in ("platform", "desert", "snow"):
        disc(w * 0.74, h * 0.3, h * 0.17, CREAM if genre == "snow" else accent)
        ridge(int(h * .58), 60, mix(base, CREAM, 0.25), 90)
        ridge(int(h * .74), 40, base)
        ridge(int(h * .86), 14, CREAM if genre == "snow" else dark, 40)
        cx, cy = w * .34, h * .62
        d.rounded_rectangle([cx - 46, cy - 30, cx + 46, cy + 80], 34, fill=accent, outline=INK, width=8)
        disc(cx, cy - 62, 46, CREAM)
        disc(cx + 14, cy - 68, 8, INK)
        d.line([(cx - 20, cy + 80), (cx - 46, cy + 122)], fill=INK, width=20)
        d.line([(cx + 20, cy + 80), (cx + 56, cy + 108)], fill=INK, width=20)
        for i in range(4):
            star(w * (.5 + .12 * i), h * (.55 - .06 * math.sin(i)), 22, (255, 224, 90))
    elif genre == "castle":
        disc(w * 0.72, h * 0.3, h * 0.22, CREAM)
        ridge(int(h * .78), 30, dark)
        for x, tw, th in ((.2, 80, .42), (.34, 130, .3), (.5, 70, .48)):
            x0 = w * x
            d.rectangle([x0, h * (1 - th) - 40, x0 + tw, h * .84], fill=INK)
            d.polygon([(x0 - 14, h * (1 - th) - 40), (x0 + tw / 2, h * (1 - th) - 130),
                       (x0 + tw + 14, h * (1 - th) - 40)], fill=accent)
            d.rectangle([x0 + tw / 2 - 12, h * (1 - th), x0 + tw / 2 + 12, h * (1 - th) + 40], fill=(255, 210, 90))
        for _ in range(7):
            x, y = rng.randrange(w), rng.randrange(int(h * .5))
            d.polygon([(x - 26, y), (x - 8, y + 4), (x, y - 6), (x + 8, y + 4), (x + 26, y), (x, y + 14)], fill=INK)
    elif genre == "sea":
        disc(w * 0.25, h * 0.3, h * 0.15, accent)
        for i in range(5):
            y = h * (.55 + .1 * i)
            col = mix(base, INK, i * 0.12)
            pts = [(0, h)] + [(x, y + 18 * math.sin(x / 55 + i * 2)) for x in range(0, w + 20, 20)] + [(w, h)]
            d.polygon(pts, fill=col)
            if i == 0:
                d.polygon([(w * .5, h * .55), (w * .84, h * .55), (w * .76, h * .68), (w * .56, h * .68)], fill=INK)
                d.line([(w * .66, h * .55), (w * .66, h * .24)], fill=CREAM, width=10)
                d.polygon([(w * .67, h * .25), (w * .83, h * .5), (w * .67, h * .5)], fill=CREAM)
        for _ in range(30):
            x, y = rng.randrange(w), rng.randrange(int(h * .6), h)
            d.ellipse([x, y, x + 12, y + 12], outline=CREAM, width=2)
    elif genre in ("city", "race"):
        disc(w * 0.5, h * 0.55, h * 0.34, accent)
        if genre == "city":
            x = 0
            while x < w:
                bw, bh = rng.randint(60, 120), rng.randint(int(h * .2), int(h * .55))
                d.rectangle([x, h - bh, x + bw - 6, h], fill=dark)
                for wy in range(h - bh + 14, h - 20, 34):
                    for wx in range(x + 10, x + bw - 24, 28):
                        if rng.random() < .45:
                            d.rectangle([wx, wy, wx + 12, wy + 16], fill=(255, 222, 120))
                x += bw
        else:
            d.rectangle([0, h * .6, w, h], fill=dark)
            for i in range(-8, 9):
                d.line([(w / 2 + i * 14, h * .6), (w / 2 + i * 190, h)], fill=accent, width=3)
            for i in range(6):
                y = h * .6 + i * i * h * .015
                d.line([(0, y), (w, y)], fill=accent, width=3)
            d.polygon([(w * .32, h * .86), (w * .42, h * .72), (w * .62, h * .72), (w * .72, h * .86)], fill=CREAM)
            d.rectangle([w * .28, h * .84, w * .76, h * .91], fill=RED)
            disc(w * .36, h * .92, 30, INK)
            disc(w * .68, h * .92, 30, INK)
    elif genre == "cave":
        for x in range(0, w, 80):
            d.polygon([(x, 0), (x + 90, 0), (x + 40, rng.randint(60, 200))], fill=dark)
        ridge(int(h * .84), 30, dark)
        for _ in range(9):
            x, y, s = rng.randrange(60, w - 60), rng.randrange(int(h * .5), int(h * .86)), rng.randint(26, 62)
            d.polygon([(x, y - s * 1.6), (x + s * .6, y - s * .5), (x, y + s * .6), (x - s * .6, y - s * .5)],
                      fill=accent, outline=CREAM, width=4)
    elif genre == "volcano":
        d.polygon([(w * .12, h), (w * .42, h * .36), (w * .58, h * .36), (w * .9, h)], fill=dark)
        d.polygon([(w * .42, h * .36), (w * .58, h * .36), (w * .54, h * .55), (w * .5, h * .46), (w * .46, h * .66)],
                  fill=accent)
        for i in range(26):
            disc(w * .5 + rng.randint(-170, 170), h * .26 + rng.randint(-90, 60), rng.randint(5, 22),
                 accent if i % 2 else (255, 225, 110))
        ridge(int(h * .93), 14, mix(accent, RED, .5), 40)
    return im


def outlined(d, xy, text, f, fill, stroke=INK, sw=8, anchor="mm"):
    d.text(xy, text, font=f, fill=fill, stroke_width=sw, stroke_fill=stroke, anchor=anchor)


def fit(text, width, start):
    size = start
    while font(size).getlength(text) > width:
        size -= 2
    return font(size)


def logo(title, accent):
    im = Image.new("RGBA", (860, 300), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    words = title.split(" ", 1) + [""]
    top, bottom = words[0].upper(), words[1].upper()
    outlined(d, (430, 90), top, fit(top, 800, 130), CREAM, sw=12)
    if bottom:
        outlined(d, (430, 215), bottom, fit(bottom, 800, 130), accent, sw=12)
    return im.crop(im.getbbox())


def cover(title, genre, base, accent):
    im = illustration(1024, 777, genre, base, accent, title)
    d = ImageDraw.Draw(im)
    lg = logo(title, accent)
    lg.thumbnail((640, 250))
    im.paste(lg, (36, 36), lg)
    d.rectangle([0, 700, 1024, 777], fill=INK)
    d.text((36, 738), "SIXTEEN HOMEBREW", font=font(34), fill=CREAM, anchor="lm")
    d.rectangle([856, 700, 1024, 777], fill=RED)
    d.text((940, 738), "16-BIT", font=font(34), fill=CREAM, anchor="mm")
    d.rectangle([0, 0, 1023, 776], outline=INK, width=10)
    return im


def backcover(title, genre, base, accent):
    im = Image.new("RGB", (1024, 773), mix(base, INK, .5))
    d = ImageDraw.Draw(im)
    outlined(d, (512, 80), title.upper(), fit(title.upper(), 940, 66), accent, sw=5)
    for i, x in enumerate((40, 362, 684)):
        im.paste(illustration(300, 225, genre, base, accent, f"{title}{i}").resize((300, 225)), (x, 150))
        d.rectangle([x, 150, x + 300, 375], outline=CREAM, width=4)
    for i, line in enumerate(("A fictional game made up for SixteeN screenshots.",
                              "Original art. No commercial content.",
                              "1-2 players.")):
        d.text((512, 450 + i * 60), line, font=font(34, "DejaVuSans"), fill=CREAM, anchor="mm")
    d.rectangle([40, 690, 984, 740], fill=accent)
    d.text((512, 715), "SAMPLE GAME - NOT FOR SALE", font=font(28), fill=INK, anchor="mm")
    return im


def cartridge(title, genre, base, accent):
    im = Image.open(EXAMPLE / "assets" / "cartridge" / f"{DEMO}.png").convert("RGBA")
    label = illustration(881, 396, genre, base, accent, title)
    d = ImageDraw.Draw(label)
    lg = logo(title, accent)
    lg.thumbnail((520, 210))
    label.paste(lg, (30, 90), lg)
    d.rectangle([0, 0, 881, 62], fill=RED)
    d.text((24, 31), "SIXTEEN", font=font(36), fill=CREAM, anchor="lm")
    d.rectangle([0, 358, 881, 396], fill=INK)
    d.text((440, 377), "HOMEBREW  •  NOT FOR SALE", font=font(22), fill=CREAM, anchor="mm")
    im.paste(label, (265, 14))
    return im


# ------------------------------------------------------- quadros de "jogo" --

def sprite(d, x, y, rows, pal, scale=1):
    for j, row in enumerate(rows):
        for i, ch in enumerate(row):
            if ch != ".":
                px, py = x + i * scale, y + j * scale
                d.rectangle([px, py, px + scale - 1, py + scale - 1], fill=pal[ch])


COURIER = [
    ".......kkkkk........",
    "......krrrrrk.......",
    ".....krrrrrrrk......",
    ".....krrwwwwwk......",
    ".....krwbbbbbwk.....",
    "......kwbbbbwk......",
    "...kkk.kwwwwk.......",
    "..kgggkkooookk......",
    "..kgGgkoooooook.....",
    "..kgggkoooyooookkkk.",
    "..kgGgkooooookkssssk",
    "..kgggkkyyyykkkkkkk.",
    "..kkkk.koooook......",
    "...yy..koo.kook.....",
    "..yyy.koo...kook....",
    "...y..kkk....kkk....",
    ".....kbbk....kbbk...",
    ".....kkkk....kkkkk..",
]
COURIER_PAL = {"k": (16, 12, 24), "r": (232, 40, 40), "w": (248, 240, 224), "b": (64, 176, 240),
               "g": (140, 140, 160), "G": (200, 200, 216), "o": (248, 136, 32), "y": (248, 216, 64),
               "s": (120, 232, 248)}
DRONE = [
    "......kkkk......",
    "....kkppppkk....",
    "...kppPPpppPk...",
    "..kppPwwwwpppk..",
    "..kpPwwrrwwppk..",
    "kkkppwwrrwwppkkk",
    "kyykppwwwwppkyyk",
    "kkk.kppppppk.kkk",
    ".....kkppkk.....",
    ".......kk.......",
]
DRONE_PAL = {"k": (16, 12, 24), "p": (152, 72, 200), "P": (200, 128, 240), "w": (248, 248, 248),
             "r": (232, 40, 40), "y": (248, 216, 64)}


def game_frame():
    rng = random.Random(16)
    im = gradient(256, 224, (16, 24, 72), (232, 112, 104))
    d = ImageDraw.Draw(im)
    for _ in range(60):
        d.point((rng.randrange(256), rng.randrange(90)), fill=(248, 248, 232))
    d.ellipse([168, 40, 232, 104], fill=(248, 208, 136))
    d.ellipse([180, 56, 192, 66], fill=(232, 176, 112))
    d.ellipse([204, 76, 222, 90], fill=(232, 176, 112))
    for base_y, col, amp in ((132, (96, 56, 112), 26), (158, (64, 40, 88), 18)):
        pts = [(0, 224)] + [(x, base_y + rng.randint(-amp, amp // 2)) for x in range(0, 272, 16)] + [(255, 224)]
        d.polygon(pts, fill=col)

    def island(x, y, w, depth):
        d.polygon([(x, y + 6), (x + w, y + 6), (x + w - 10, y + depth), (x + w // 2, y + depth + 8),
                   (x + 12, y + depth - 3)], fill=(112, 72, 56))
        for _ in range(w * depth // 30):
            px, py = x + rng.randrange(8, w - 10), y + rng.randrange(8, max(depth - 4, 9))
            d.rectangle([px, py, px + 2, py + 1], fill=rng.choice([(152, 104, 72), (80, 48, 48)]))
        d.rectangle([x, y, x + w - 1, y + 6], fill=(56, 168, 88))
        d.line([(x, y), (x + w - 1, y)], fill=(152, 232, 120))
        for px in range(x + 2, x + w - 2, 5):
            d.line([(px, y + 6), (px, y + 6 + rng.randint(1, 4))], fill=(56, 168, 88))

    island(-6, 186, 108, 38)
    island(118, 160, 78, 24)
    island(204, 120, 56, 18)
    island(130, 204, 140, 30)
    for i in range(5):
        cx, cy = 126 + i * 15, 144 - int(14 * math.sin(i / 4 * math.pi))
        d.ellipse([cx, cy, cx + 8, cy + 10], fill=(248, 216, 64), outline=(120, 72, 16))
        d.line([(cx + 4, cy + 3), (cx + 4, cy + 7)], fill=(255, 255, 224))
    sprite(d, 30, 150, COURIER, COURIER_PAL, 2)
    for x in (76, 96, 116):
        d.rectangle([x, 176, x + 7, 178], fill=(120, 232, 248))
        d.line([(x + 2, 177), (x + 6, 177)], fill=(255, 255, 255))
    sprite(d, 142, 140, DRONE, DRONE_PAL, 2)
    sprite(d, 214, 78, DRONE, DRONE_PAL)
    f = font(9, "DejaVuSansMono-Bold")
    d.text((8, 6), "1P  002450", font=f, fill=(248, 248, 248), stroke_width=1, stroke_fill=(16, 12, 24))
    d.text((188, 6), "STAGE 1-2", font=f, fill=(248, 216, 64), stroke_width=1, stroke_fill=(16, 12, 24))
    for i in range(3):
        sprite(d, 8 + i * 12, 20, [".rr.rr.", "rwrrrrr", "rrrrrrr", ".rrrrr.", "..rrr..", "...r..."],
               {"r": (232, 40, 56), "w": (248, 248, 248)})
    return im


def title_frame():
    rng = random.Random(7)
    im = gradient(256, 224, (8, 8, 40), (72, 40, 96))
    d = ImageDraw.Draw(im)
    for _ in range(90):
        d.point((rng.randrange(256), rng.randrange(140)), fill=(216, 216, 248))
    d.ellipse([86, 46, 170, 130], fill=(248, 232, 184))
    d.polygon([(0, 224), (0, 188), (60, 168), (128, 160), (196, 170), (255, 190), (255, 224)], fill=(16, 12, 32))
    for x, w, top in ((76, 18, 118), (96, 24, 134), (122, 16, 96), (140, 26, 130), (168, 16, 116)):
        d.rectangle([x, top, x + w, 170], fill=(16, 12, 32))
        d.polygon([(x - 3, top), (x + w // 2, top - 22), (x + w + 3, top)], fill=(16, 12, 32))
        d.rectangle([x + w // 2 - 2, top + 8, x + w // 2 + 2, top + 16], fill=(248, 184, 56))
    d.fontmode = "1"
    d.text((128, 30), "MOONLIT", font=font(30, "DejaVuSerif-Bold"), fill=(248, 240, 224),
           anchor="mm", stroke_width=2, stroke_fill=(16, 12, 32))
    d.text((128, 62), "MANOR", font=font(34, "DejaVuSerif-Bold"), fill=(232, 40, 56),
           anchor="mm", stroke_width=2, stroke_fill=(16, 12, 32))
    f = font(10, "DejaVuSansMono-Bold")
    for i, (t, col) in enumerate((("> NEW GAME", (248, 216, 64)), ("  PASSWORD", (216, 216, 232)),
                                  ("  OPTIONS", (216, 216, 232)))):
        d.text((92, 160 + i * 13), t, font=f, fill=col)
    d.text((128, 214), "SIXTEEN HOMEBREW", font=font(9, "DejaVuSansMono-Bold"), fill=(168, 160, 200), anchor="mm")
    return im


def rom(title, index, tiles):
    data = bytearray((EXAMPLE / "roms" / f"{DEMO}.sfc").read_bytes())
    data[0x7FC0:0x7FD5] = title.upper()[:21].ljust(21).encode("ascii")
    # O miolo livre leva os pixels dos quadros: é deles que o "mau contato"
    # monta o lixo na tela.
    free = 0x7F00 - 0x2000
    data[0x2000:0x7F00] = (tiles * (free // len(tiles) + 1))[:free]
    data[0x7E00] = index
    return bytes(data)


def main():
    out = Path(sys.argv[1])
    for sub in ("roms", "assets/cover", "assets/backcover", "assets/logo", "assets/cartridge",
                "assets/manual", "frames"):
        (out / sub).mkdir(parents=True, exist_ok=True)
    frames = {"game": game_frame(), "title": title_frame()}
    for name, im in frames.items():
        im.save(out / "frames" / f"{name}.png")
    tiles = frames["game"].quantize(16).crop((40, 140, 200, 210)).tobytes()
    manual = (EXAMPLE / "assets" / "manual" / f"{DEMO}.pdf").read_bytes()
    for i, (title, genre, base, accent) in enumerate(GAMES):
        (out / "roms" / f"{title}.sfc").write_bytes(rom(title, i, tiles))
        cover(title, genre, base, accent).save(out / "assets" / "cover" / f"{title}.png")
        backcover(title, genre, base, accent).save(out / "assets" / "backcover" / f"{title}.png")
        logo(title, accent).save(out / "assets" / "logo" / f"{title}.png")
        cartridge(title, genre, base, accent).save(out / "assets" / "cartridge" / f"{title}.png")
        (out / "assets" / "manual" / f"{title}.pdf").write_bytes(manual)


if __name__ == "__main__":
    main()
