# Extraction du logo Frappe Express à partir de l'image source (res/logo_source.png) :
# - glyphe « e » (bleu marine) détouré sur fond transparent ;
# - emblème : glyphe sur une tuile blanche arrondie (icône, bandeau des fenêtres, installateur) ;
# - logo complet (glyphe, nom, slogan) recadré sur fond blanc pur (splash, PDF).
# Remplacer res/logo_source.png par une autre version (même composition : glyphe au-dessus du
# nom) puis relancer gen_images.py régénère toutes les images.
from PIL import Image, ImageDraw, ImageFilter
import numpy as np

NAVY = (28, 46, 62)


def _bbox(mask):
    ys, xs = np.where(mask)
    return xs.min(), ys.min(), xs.max() + 1, ys.max() + 1


def _source(src):
    im = Image.open(src).convert("RGB")
    return im, np.asarray(im).astype(np.float64)


def glyph(src):
    """Glyphe seul (première bande non blanche de l'image), sur fond transparent."""
    im, a = _source(src)
    ink = a.min(axis=2) < 200
    rows = ink.any(axis=1)
    y0 = int(np.argmax(rows))
    y1 = y0
    while y1 < len(rows) and rows[y1]:
        y1 += 1
    x0, _, x1, _ = _bbox(ink[y0:y1])
    pad = 6
    box = (max(0, x0 - pad), max(0, y0 - pad), min(a.shape[1], x1 + pad), min(a.shape[0], y1 + pad))
    g = a[box[1]:box[3], box[0]:box[2]]
    # Couche alpha d'après l'écart au blanc (anticrénelage conservé), couleur « dé-mélangée »
    dist = 255 - g.mean(axis=2)
    ref = 255 - np.mean(NAVY)
    alpha = np.clip((dist - 6) / (ref - 6), 0, 1)
    with np.errstate(divide="ignore", invalid="ignore"):
        rgb = (g - 255 * (1 - alpha[..., None])) / np.maximum(alpha[..., None], 1e-3)
    rgb = np.where(alpha[..., None] > 0.02, np.clip(rgb, 0, 255), 255)
    rgba = np.dstack([rgb, alpha * 255]).astype(np.uint8)
    return Image.fromarray(rgba, "RGBA")


def emblem_master(src, size=1024, tile=True, inner_ratio=0.66):
    """Emblème carré : glyphe sur tuile blanche arrondie (ou glyphe seul si tile=False)."""
    g = glyph(src)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    if tile:
        m = int(size * 0.03)
        r = int(size * 0.2)
        d = ImageDraw.Draw(out)
        # ombre très légère, puis tuile blanche et liseré
        sh = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        ImageDraw.Draw(sh).rounded_rectangle([m, m + size * 0.012, size - m, size - m + size * 0.012], radius=r, fill=(10, 20, 35, 70))
        out.alpha_composite(sh.filter(ImageFilter.GaussianBlur(size * 0.012)))
        d.rounded_rectangle([m, m, size - m, size - m], radius=r, fill=(255, 255, 255, 255), outline=(205, 212, 220, 255), width=max(1, size // 160))
        inner = int(size * inner_ratio)
    else:
        inner = int(size * 0.94)
    k = inner / max(g.width, g.height)
    gg = g.resize((max(1, int(g.width * k)), max(1, int(g.height * k))), Image.LANCZOS)
    out.alpha_composite(gg, ((size - gg.width) // 2, (size - gg.height) // 2))
    return out


def full_logo(src):
    """Logo complet (glyphe, nom, slogan) recadré, fond ramené au blanc pur."""
    im, a = _source(src)
    ink = a.min(axis=2) < 200
    x0, y0, x1, y1 = _bbox(ink)
    pad = 24
    a = a[max(0, y0 - pad):y1 + pad, max(0, x0 - pad):x1 + pad]
    lum = a.min(axis=2, keepdims=True)
    k = ((lum - 232) / (250 - 232)).clip(0, 1)
    out = (a * (1 - k) + 255 * k).clip(0, 255).astype(np.uint8)
    return Image.fromarray(out, "RGB")
