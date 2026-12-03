# Génère, à partir du logo (res/logo_source.png), l'icône, l'emblème du bandeau, les images de
# l'assistant Inno Setup et le splash screen de Frappe Express.
# Usage : gen_images.py <dossier res> [logo source]
import os
import sys
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import logo  # noqa: E402

OUT = sys.argv[1]
SRC = sys.argv[2] if len(sys.argv) > 2 else os.path.join(OUT, "logo_source.png")
FB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FR = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
NAVY1, NAVY2 = (38, 62, 86), (18, 31, 44)
TAN = (176, 136, 96)
SLOGAN = "L'efficacité au bout des doigts"


def font(p, size):
    return ImageFont.truetype(p, size)


def vgrad(w, h, c1, c2):
    g = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(g)
    for y in range(h):
        t = y / max(1, h - 1)
        d.line([(0, y), (w, y)], fill=tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(3)))
    return g


big = logo.emblem_master(SRC, 1024)
small = logo.emblem_master(SRC, 1024, inner_ratio=0.8)  # 16 à 24 px : glyphe agrandi
FULL = logo.full_logo(SRC)

# Icône multi-tailles
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
frames = [(small if s <= 24 else big).resize((s, s), Image.LANCZOS) for s in sizes]
frames[-1].save(f"{OUT}/app_icon.ico", sizes=[(s, s) for s in sizes], append_images=frames[:-1])
big.resize((256, 256), Image.LANCZOS).save(f"{OUT}/app_icon_256.png")
# Emblème intégré à l'exécutable (bandeau des fenêtres) et logo complet (documentation)
big.resize((256, 256), Image.LANCZOS).save(f"{OUT}/logo_embleme.png", optimize=True)
FULL.save(f"{OUT}/logo_complet.png", optimize=True)


# --- Grande image de l'assistant (panneau gauche) : plusieurs résolutions
def wizard(w, h, name):
    k = w / 164
    im = vgrad(w, h, NAVY1, NAVY2).convert("RGBA")
    ov = Image.new("RGBA", im.size, (0, 0, 0, 0))
    od = ImageDraw.Draw(ov)
    for i in range(7):
        y = int(h * 0.86 + i * 9 * k)
        od.line([(0, y), (w, y - int(70 * k))], fill=(255, 255, 255, 14), width=max(1, int(k)))
    im.alpha_composite(ov)
    d = ImageDraw.Draw(im)
    ic = big.resize((int(96 * k), int(96 * k)), Image.LANCZOS)
    im.alpha_composite(ic, ((w - ic.width) // 2, int(54 * k)))
    f1 = font(FB, int(20 * k))
    f2 = font(FR, int(10 * k))
    for txt, f, y, col in [("Frappe", f1, 168, (255, 255, 255)), ("Express", f1, 192, (222, 196, 160)),
                           ("L'efficacité", f2, 234, (205, 214, 224)), ("au bout des doigts", f2, 249, (205, 214, 224))]:
        tw = d.textlength(txt, font=f)
        d.text(((w - tw) / 2, int(y * k)), txt, font=f, fill=col)
    d.rectangle([int(60 * k), int(224 * k), w - int(60 * k), int(226 * k)], fill=TAN)
    im.convert("RGB").save(f"{OUT}/{name}", "BMP")


for w, h, n in [(164, 314, "wizard_100.bmp"), (246, 471, "wizard_150.bmp"), (328, 628, "wizard_200.bmp")]:
    wizard(w, h, n)

# --- Petite image (en-tête des pages de l'assistant)
for s, n in [(55, "wizsmall_100.bmp"), (83, "wizsmall_150.bmp"), (110, "wizsmall_200.bmp")]:
    im = Image.new("RGBA", (s, s), (255, 255, 255, 255))
    im.alpha_composite(big.resize((s, s), Image.LANCZOS))
    im.convert("RGB").save(f"{OUT}/{n}", "BMP")

# --- Splash screen (affiché au lancement du setup) : logo complet sur fond blanc
W, H = 520, 300
im = Image.new("RGBA", (W, H), (255, 255, 255, 255))
k = min((W - 80) / FULL.width, 226 / FULL.height)
lg = FULL.resize((int(FULL.width * k), int(FULL.height * k)), Image.LANCZOS)
im.paste(lg, ((W - lg.width) // 2, 16))
d = ImageDraw.Draw(im)
d.line([40, 252, W - 40, 252], fill=(222, 214, 202), width=1)
t1 = "© Nov. 2026 S.BAILLEUL"
t2 = "Distribué sous licence GNU GPL v3 ou ultérieure  ·  AI Claude Opus 5.5"
f1, f2 = font(FB, 12), font(FR, 10)
d.text(((W - d.textlength(t1, font=f1)) / 2, 260), t1, font=f1, fill=NAVY2)
d.text(((W - d.textlength(t2, font=f2)) / 2, 278), t2, font=f2, fill=(120, 128, 138))
d.rectangle([0, 0, W - 1, H - 1], outline=(190, 198, 208))
im.convert("RGB").save(f"{OUT}/splash.bmp", "BMP")
print("ok")
