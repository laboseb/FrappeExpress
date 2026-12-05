# Reproduction fidèle des fenêtres de Frappe Express 2.0 (coordonnées identiques à ui.rs,
# rendu façon Windows 10/11), en thème clair et en thème sombre, pour l'aide intégrée et le
# mode d'emploi PDF.
# Usage : gen_window.py <dossier aide> <dossier manuel> <dossier res> <version>
import sys
from PIL import Image, ImageDraw, ImageFont

AIDE, MAN, RES, VERSION = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
S = 2  # suréchantillonnage
UI = "/usr/share/fonts/opentype/inter/Inter-Regular.otf"
UIB = "/usr/share/fonts/opentype/inter/Inter-SemiBold.otf"
UIBB = "/usr/share/fonts/opentype/inter/Inter-Bold.otf"
UII = "/usr/share/fonts/opentype/inter/Inter-Italic.otf"
CAL = "/usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf"
CALB = "/usr/share/fonts/truetype/crosextra/Carlito-Bold.ttf"
SYM = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
LOGO = Image.open(RES + "/logo_embleme.png").convert("RGBA")

GREEN = (46, 125, 50); ORANGE = (230, 126, 34); WHITE = (255, 255, 255)

LIGHT = dict(dark=False, bg=WHITE, surface=WHITE, text=(0, 0, 0), muted=(112, 112, 112), card=(192, 200, 208),
             edge=(122, 122, 122), banner=(28, 47, 66), sub=(217, 194, 163), accent=(0, 90, 158),
             row_alt=(227, 240, 250), sel=(204, 232, 255), sel_b=(153, 209, 255), status=(243, 243, 243),
             btn=(225, 225, 225), btn_b=(173, 173, 173), btn_dis=(160, 160, 160), check=(0, 120, 215),
             title=WHITE, title_txt=(0, 0, 0), menu=WHITE, head=(76, 96, 122), cue=(150, 150, 150),
             setbtn=(172, 132, 90), setbtn_b=(210, 180, 140), disabled=(208, 208, 208))
DARK = dict(dark=True, bg=(32, 32, 32), surface=(43, 43, 43), text=(232, 232, 232), muted=(156, 156, 156),
            card=(80, 80, 80), edge=(100, 100, 100), banner=(22, 36, 51), sub=(200, 178, 148), accent=(96, 180, 242),
            row_alt=(49, 49, 49), sel=(30, 58, 82), sel_b=(60, 100, 140), status=(43, 43, 43),
            btn=(51, 51, 51), btn_b=(85, 85, 85), btn_dis=(110, 110, 110), check=(96, 180, 242),
            title=(32, 32, 32), title_txt=(255, 255, 255), menu=(32, 32, 32), head=(200, 200, 200), cue=(120, 120, 120),
            setbtn=(135, 100, 64), setbtn_b=(210, 180, 140), disabled=(64, 64, 64))

_fc = {}


def fnt(path, px):
    k = (path, px)
    if k not in _fc:
        _fc[k] = ImageFont.truetype(path, int(px * S))
    return _fc[k]


class Canvas:
    """Fenêtre Windows : barre de titre, menu facultatif, zone cliente CW x CH."""

    def __init__(self, cw, ch, title, P, menu=None):
        self.P = P
        self.TITLE_H, self.MENU_H = 31, (20 if menu else 0)
        self.W, self.H = cw + 2, self.TITLE_H + self.MENU_H + ch + 1
        self.OX, self.OY = 1, self.TITLE_H + self.MENU_H
        self.cw, self.ch = cw, ch
        self.im = Image.new("RGB", (self.W * S, self.H * S), P["bg"])
        self.d = ImageDraw.Draw(self.im)
        d = self.d
        d.rectangle([0, 0, self.W * S - 1, self.H * S - 1], outline=(0, 120, 215) if not P["dark"] else (60, 60, 60), width=S)
        d.rectangle([S, S, self.W * S - S - 1, self.TITLE_H * S], fill=P["title"])
        ic = LOGO.resize((16 * S, 16 * S), Image.LANCZOS)
        self.im.paste(ic, (9 * S, 8 * S), ic)
        d.text((32 * S, 15.5 * S), title, font=fnt(UI, 12), fill=P["title_txt"], anchor="lm")
        syms = ["✕", "☐", "—"] if menu else ["✕"]
        for i, sym in enumerate(syms):
            cx = self.W - 23 - i * 46
            d.text((cx * S, 15.5 * S), sym, font=fnt(SYM, 10), fill=P["title_txt"], anchor="mm")
        if menu:
            d.rectangle([S, self.TITLE_H * S, self.W * S - S - 1, (self.OY - 1) * S], fill=P["menu"])
            mx = 9
            for m in menu:
                d.text((mx * S, (self.TITLE_H + 10) * S), m, font=fnt(UI, 11.5), fill=P["text"], anchor="lm")
                mx += d.textlength(m, font=fnt(UI, 11.5)) / S + 18

    # -- primitives (coordonnées de la zone cliente, à 96 ppp)
    def R(self, x0, y0, x1, y1):
        return [(self.OX + x0) * S, (self.OY + y0) * S, (self.OX + x1) * S - 1, (self.OY + y1) * S - 1]

    def text(self, x, y, s, px=11.5, col=None, f=UI, anchor="la"):
        self.d.text(((self.OX + x) * S, (self.OY + y) * S), s, font=fnt(f, px), fill=col or self.P["text"], anchor=anchor)

    def tw(self, s, px=11.5, f=UI):
        return self.d.textlength(s, font=fnt(f, px)) / S

    def edit(self, x, y, w, h, val="", cue="", col=None, f=UI, px=11.5):
        self.d.rectangle(self.R(x, y, x + w, y + h), fill=self.P["surface"], outline=self.P["edge"], width=1)
        if val:
            self.text(x + 5, y + h / 2, val, px, col, f, "lm")
        elif cue:
            self.text(x + 5, y + h / 2, cue, px, self.P["cue"], UI, "lm")

    def button(self, x, y, w, h, label, px=11.5, f=UI, pressed=False, disabled=False):
        P = self.P
        if P["dark"]:
            fill = (74, 74, 74) if pressed else P["btn"]
            self.d.rounded_rectangle(self.R(x, y, x + w, y + h), radius=3 * S, fill=fill, outline=P["check"] if pressed else P["btn_b"], width=S)
        else:
            self.d.rectangle(self.R(x, y, x + w, y + h), fill=(204, 228, 247) if pressed else P["btn"], outline=(0, 84, 153) if pressed else P["btn_b"], width=S)
        self.text(x + w / 2, y + h / 2, label, px, P["btn_dis"] if disabled else P["text"], f, "mm")

    def colored(self, x, y, w, h, label, col, disabled=False, f=UIB, outline=None):
        c = self.P["disabled"] if disabled else col
        self.d.rounded_rectangle(self.R(x, y, x + w, y + h), radius=4 * S, fill=c, outline=outline, width=S if outline else 0)
        self.text(x + w / 2, y + h / 2, label, 11.5, (150, 150, 150) if disabled and self.P["dark"] else (244, 244, 244) if disabled else WHITE, f, "mm")

    def card(self, x0, y0, x1, y1, label):
        P = self.P
        self.d.rounded_rectangle(self.R(x0, y0 + 9, x1, y1), radius=4 * S, outline=P["card"], width=S)
        lw = self.tw(label, 11.5, UIB)
        self.d.rectangle(self.R(x0 + 10, y0, x0 + 18 + lw + 4, y0 + 19), fill=P["bg"])
        self.text(x0 + 14, y0 + 9.5, label, 11.5, P["text"], UIB, "lm")

    def check(self, x, y, label, on, disabled=False):
        P = self.P
        if P["dark"]:
            fill = P["check"] if on else P["surface"]
            self.d.rounded_rectangle(self.R(x + 1, y + 4, x + 15, y + 18), radius=2 * S, fill=fill, outline=P["check"] if on else P["muted"], width=S)
            mark = P["bg"]
        else:
            self.d.rectangle(self.R(x, y + 4, x + 13, y + 17), fill=WHITE, outline=(51, 51, 51), width=S)
            mark = (0, 0, 0)
        if on:
            pts = [(x + 4, y + 11), (x + 7, y + 14), (x + 12, y + 8)]
            self.d.line([((self.OX + a) * S, (self.OY + b) * S) for a, b in pts], fill=mark, width=2 * S)
        self.text(x + 21, y + 11, label, 11.5, P["muted"] if disabled else P["text"], UI, "lm")

    def combo(self, x, y, w, h, val):
        P = self.P
        self.d.rectangle(self.R(x, y, x + w, y + h), fill=P["btn"] if P["dark"] else WHITE, outline=P["edge"], width=1)
        self.text(x + 5, y + h / 2, val, 11.5, P["text"], UI, "lm")
        cx, cy = x + w - 10, y + h / 2
        self.d.line([((self.OX + cx - 4) * S, (self.OY + cy - 2) * S), ((self.OX + cx) * S, (self.OY + cy + 2) * S), ((self.OX + cx + 4) * S, (self.OY + cy - 2) * S)], fill=P["text"], width=S)

    def banner(self, height, title, subtitle="", right="", right_pad=0):
        P = self.P
        self.d.rectangle(self.R(0, 0, self.cw, height), fill=P["banner"])
        logo = max(22, min(46, height - 14))
        lg = LOGO.resize((logo * S, logo * S), Image.LANCZOS)
        self.im.paste(lg, ((self.OX + 12) * S, int((self.OY + (height - logo) / 2) * S)), lg)
        tx = 12 + logo + 10
        if subtitle:
            self.text(tx, 20, title, 20, WHITE, UIB, "lm")
            self.text(tx, 44, subtitle, 11.5, P["sub"], UI, "lm")
        else:
            self.text(tx, height / 2, title, 13 if height < 50 else 20, WHITE, UIB, "lm")
        if right:
            self.text(self.cw - 14 - right_pad, height / 2, right, 11.5, P["sub"], UI, "rm")


# ---------------------------------------------------------------- Fenêtre principale (mise en page de layout_main)
BANNER, STATUS_H, DETAIL_H = 60, 24, 472
LEFT_MIN, RIGHT_MIN = 380, 535
MIN_CH = BANNER + 8 + DETAIL_H + 8 + STATUS_H
CW, CH = 1000, MIN_CH + 70


def split(cw):
    avail = max(cw - 30, LEFT_MIN + RIGHT_MIN)
    lw = max(avail * 42 // 100, LEFT_MIN)
    rw = avail - lw
    if rw < RIGHT_MIN:
        rw = RIGHT_MIN
        lw = max(avail - rw, LEFT_MIN)
    return lw, rw


MONOB = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"


def tile(c, x, y, w, h, s, P):
    """Pastille du préfixe (2.2.5) : cadre arrondi couleur d'accent, préfixe en grand."""
    fill = (232, 241, 251) if not P["dark"] else (30, 48, 66)
    c.d.rounded_rectangle(c.R(x, y, x + w, y + h), radius=5 * S, fill=fill, outline=P["accent"], width=S)
    c.d.text(((c.OX + x + w / 2) * S, (c.OY + y + h / 2 + 1) * S), s, font=fnt(MONOB, 24), fill=P["accent"], anchor="mm")


def main_window(P):
    c = Canvas(CW, CH, f"Frappe Express — version {VERSION}", P, ["Fichier", "Affichage", "Outils", "Aide"])
    lw, rw = split(CW)
    y0 = BANNER + 8
    card_h = CH - y0 - 8 - STATUS_H
    extra = card_h - DETAIL_H
    c.banner(BANNER, "Frappe Express", "Insérez vos textes au curseur, dans toutes les applications", f"version {VERSION}", 144)
    c.colored(CW - 144, 15, 130, 30, "Paramètres…", P["setbtn"], f=UI, outline=P["setbtn_b"])

    # Mes textes
    c.card(10, y0, 10 + lw, y0 + card_h, "Mes textes")
    c.edit(22, y0 + 24, lw - 24, 24, cue="Rechercher (Ctrl+F)…")
    lx, ly, lwid, lh = 22, y0 + 56, lw - 24, card_h - 68 - 40
    bw = (lw - 24 - 8) // 2
    c.button(22, y0 + card_h - 42, bw, 30, "Nouveau texte")
    c.colored(22 + bw + 8, y0 + card_h - 42, lw - 24 - bw - 8, 30, "Nouvelle valeur secrète", (106, 61, 154))
    c.d.rectangle(c.R(lx, ly, lx + lwid, ly + lh), fill=P["surface"], outline=P["edge"], width=1)
    lib = max(lwid - 36 - 96 - 74 - 24, 80)
    cols = [("N°", 36, "r"), ("Abréviation", 96, "l"), ("Libellé", lib, "l"), ("Usages", 74, "r")]
    hx = lx + 1
    if P["dark"]:
        c.d.rectangle(c.R(lx + 1, ly + 1, lx + lwid - 1, ly + 23), fill=(43, 43, 43))
    for name, w, al in cols:
        if al == "r":
            c.text(hx + w - 7, ly + 12, name, 11.5, P["head"], UI, "rm")
        else:
            c.text(hx + 7, ly + 12, name, 11.5, P["head"], UI, "lm")
        c.d.line([(c.OX + hx + w) * S, (c.OY + ly + 2) * S, (c.OX + hx + w) * S, (c.OY + ly + 22) * S], fill=P["card"], width=S)
        hx += w
    rows = [(";adr", "Adresse postale du service", 4), (";bjr", "Formule d'ouverture", 27), (";cdt", "Formule de politesse", 18),
            (";date", "Date du jour", 9), (";heure", "Heure actuelle", 0), (";logo", "[Image] Signature avec logo", 6),
            (";rdv", "[Mis en forme] Confirmation de rendez-vous", 12), (";note", "[Police] Note de service", 2),
            (";vpn", "VPN   ••••••••", 3)]
    SELROW = 6
    rh = 17
    for i, (a, l, u) in enumerate(rows):
        ry = ly + 24 + i * rh
        if i == SELROW:
            c.d.rectangle(c.R(lx + 1, ry, lx + lwid - 1, ry + rh), fill=P["sel"], outline=P["sel_b"], width=1)
        elif i % 2 == 1:
            c.d.rectangle(c.R(lx + 1, ry, lx + lwid - 1, ry + rh), fill=P["row_alt"])
        col = P["text"]
        c.text(lx + 1 + 36 - 7, ry + rh / 2, str(i + 1), 11.5, col, UI, "rm")
        c.text(lx + 1 + 36 + 6, ry + rh / 2, a, 11.5, col, UI, "lm")
        lt = l
        while c.tw(lt, 11.5) > lib - 12 and len(lt) > 3:
            lt = lt[:-2] + "…" if not lt.endswith("…") else lt[:-2] + "…"
        c.text(lx + 1 + 132 + 6, ry + rh / 2, lt, 11.5, col, UI, "lm")
        c.text(lx + 1 + 132 + lib + 74 - 7, ry + rh / 2, str(u), 11.5, col, UI, "rm")

    # Détail du texte
    gx = 20 + lw
    x = gx + 2
    right = gx + rw - 13
    c.card(gx, y0, gx + rw, y0 + card_h, "Détail du texte")
    c.text(x + 12, y0 + 34, "Modification de « ;rdv »", 11.5, P["accent"], UIB, "lm")
    c.text(x + 12, y0 + 65, "Abréviation :", 11.5, anchor="lm")
    tile(c, x + 105, y0 + 49, 32, 32, ";", P)
    c.edit(x + 141, y0 + 53, 130, 24, "rdv")
    c.text(x + 281, y0 + 65, "→ se déclenche en tapant  ;rdv", 11.5, P["muted"], UI, "lm")
    c.text(x + 12, y0 + 97, "Libellé :", 11.5, anchor="lm")
    c.edit(x + 105, y0 + 85, right - (x + 105), 24, "Confirmation de rendez-vous")
    c.text(x + 12, y0 + 129, "Police :", 11.5, anchor="lm")
    c.button(x + 105, y0 + 116, 230, 26, "Calibri, 11 pt  (par défaut)")
    c.button(x + 341, y0 + 116, 100, 26, "Par défaut", disabled=True)
    c.text(x + 12, y0 + 161, "Texte à insérer :", 11.5, anchor="lm")
    c.check(x + 130, y0 + 149, "Entrée à la fin", False)
    c.check(x + 285, y0 + 149, "Valeur secrète (masquée)", False)
    ty = y0 + 172
    c.button(x + 12, ty, 28, 26, "G", 13, UIBB)
    c.button(x + 42, ty, 28, 26, "I", 13, UII)
    c.button(x + 72, ty, 28, 26, "S", 13, UI)
    c.d.line(c.R(x + 81, ty + 20, x + 92, ty + 21), fill=P["text"])
    c.button(x + 102, ty, 28, 26, "ab", 13, UI)
    c.d.line(c.R(x + 108, ty + 13, x + 124, ty + 14), fill=P["text"])
    c.combo(x + 134, ty + 1, 50, 24, "11")
    c.button(x + 188, ty, 64, 26, "Couleur")
    c.button(x + 256, ty, 76, 26, "Surlignage")
    c.button(x + 336, ty, 28, 26, "¶", 13, SYM)
    if P["dark"]:
        c.button(x + 368, ty, 28, 26, "◐", 13, SYM)
    c.button(x + 400 if P["dark"] else x + 368, ty, 117, 26, "Sans mise en forme")
    ex, ey = x + 12, y0 + 202
    ew, eh = right - ex, 120 + extra
    c.d.rectangle(c.R(ex, ey, ex + ew, ey + eh), fill=WHITE, outline=P["edge"], width=1)  # page claire
    cpx = 14.7
    cx, cy = ex + 4, ey + 6
    black = (0, 0, 0)
    for t, f, hl, col in [("Rendez-vous le ", CAL, None, black), ("lundi 9 h 30", CALB, (255, 255, 0), black), (" à l'accueil.", CAL, None, black)]:
        w = c.tw(t, cpx, f)
        if hl:
            c.d.rectangle(c.R(cx, cy - 1, cx + w, cy + 17), fill=hl)
        c.text(cx, cy, t, cpx, col, f)
        cx += w
    cx, cy = ex + 4, ey + 26
    for t, f, col in [("Merci de vous munir de votre ", CAL, black), ("carte d'identité", CALB, (192, 0, 0)), (".", CAL, black)]:
        c.text(cx, cy, t, cpx, col, f)
        cx += c.tw(t, cpx, f)
    yb = y0 + extra
    c.text(x + 12, yb + 336, "Image (facultative) :", 11.5, P["muted"], UI, "lm")
    c.d.rectangle(c.R(x + 12, yb + 346, x + 162, yb + 398), fill=P["surface"], outline=P["edge"], width=1)
    c.text(x + 87, yb + 372, "Aucune image", 11, P["muted"], UI, "mm")
    c.button(x + 172, yb + 345, 92, 26, "Choisir…")
    c.button(x + 270, yb + 345, 112, 26, "Coller l'image")
    c.button(x + 388, yb + 345, 97, 26, "Retirer", disabled=True)
    c.text(x + 172, yb + 388, "Position :", 11.5, anchor="lm")
    c.combo(x + 228, yb + 375, 112, 24, "Après le texte")
    c.text(x + 348, yb + 388, "Largeur max :", 11.5, anchor="lm")
    c.edit(x + 424, yb + 376, 40, 22, "400")
    c.text(x + 468, yb + 388, "px", 11.5, anchor="lm")
    c.text(x + 12, yb + 414, "Variables :  {date}   {heure}   {utilisateur}   {presse-papiers}", 11.5, P["muted"], UI, "lm")
    c.colored(x + 12, yb + 430, 120, 30, "Enregistrer", GREEN, disabled=True)
    c.button(x + 140, yb + 430, 110, 30, "Dupliquer")
    c.colored(right - 120, yb + 430, 120, 30, "Supprimer", ORANGE)

    # Barre d'état
    sy = CH - STATUS_H
    c.d.rectangle(c.R(0, sy, CW, CH), fill=P["status"])
    c.d.line(c.R(0, sy, CW, sy + 1), fill=P["card"])
    c.text(10, sy + 12, "Prêt.", 11.5, P["text"], UI, "lm")
    c.text(CW - 10, sy + 12, "● Actif  ·  9 textes (dont 1 valeur secrète)  ·  préfixe ;  ·  81 insertions", 11.5, P["muted"], UI, "rm")
    marks = dict(list=(120, y0 + 10), detail=(gx + 140, y0 + 10), font=(x + 460, y0 + 129), fmt=(right - 10, ty + 13),
                  buttons=(x + 268, yb + 445), settings=(CW - 79, 52), create=(lw // 2 + 6, y0 + card_h - 52))
    return c, marks


def annotate(c, marks, items):
    """Pastilles numérotées + légende sous la fenêtre."""
    leg_h = 34
    img = c.im
    out = Image.new("RGB", (img.width, img.height + leg_h * S), WHITE)
    out.paste(img, (0, 0))
    dd = ImageDraw.Draw(out)

    def dot(cx, cy, n):
        r = 13
        dd.ellipse([(cx - r) * S, (cy - r) * S, (cx + r) * S, (cy + r) * S], fill=ORANGE, outline=WHITE, width=2 * S)
        dd.text((cx * S, (cy + 0.5) * S), str(n), font=fnt(UIBB, 14), fill=WHITE, anchor="mm")

    for i, (key, _) in enumerate(items, 1):
        px, py = marks[key]
        dot(c.OX + px, c.OY + py, i)
    lx_ = 14
    ly_ = img.height / S + 17
    for i, (_, t) in enumerate(items, 1):
        dot(lx_ + 13, ly_, i)
        dd.text(((lx_ + 32) * S, ly_ * S), t, font=fnt(UI, 13), fill=(90, 90, 90), anchor="lm")
        lx_ += 32 + dd.textlength(t, font=fnt(UI, 13)) / S + 24
    return out


def save(img, name_hd, name_help, width=640):
    if name_hd:
        img.save(MAN + "/" + name_hd, optimize=True)
    if name_help:
        img.resize((width, int(img.height * width / img.width)), Image.LANCZOS).save(AIDE + "/" + name_help, optimize=True)


items = [("list", "Vos textes"), ("create", "Créer"), ("detail", "Détail"), ("font", "Police"), ("fmt", "Mise en forme"),
         ("buttons", "Enregistrer / Dupliquer / Supprimer"), ("settings", "Paramètres")]
c, marks = main_window(LIGHT)
save(annotate(c, marks, items), "fenetre_hd.png", "fenetre.png")
c, marks = main_window(DARK)
save(c.im, "fenetre_sombre_hd.png", "fenetre_sombre.png")


# ---------------------------------------------------------------- Fenêtre Paramètres (build_settings_controls)
SET_CW, SET_CH, SET_BANNER = 640, 584, 44


def settings_window(P):
    c = Canvas(SET_CW, SET_CH, "Paramètres de Frappe Express", P)
    c.banner(SET_BANNER, "Paramètres")
    y = SET_BANNER + 10
    for (y_a, y_b, t) in [(0, 128, "Abréviations et insertion"), (138, 238, "Raccourcis clavier"), (248, 376, "Apparence"), (386, 444, "Démarrage")]:
        c.card(10, y + y_a, SET_CW - 10, y + y_b, t)
    c.text(24, y + 38, "Préfixe des abréviations :", 11.5, anchor="lm")
    c.edit(230, y + 25, 60, 24, ";")
    tile(c, 300, y + 19, 38, 36, ";", P)
    c.text(348, y + 30, "point-virgule", 11.5, P["text"], UIB, "lm")
    c.text(348, y + 46, "Exemple : vous tapez  ;bjr", 11.5, P["muted"], UI, "lm")
    c.text(24, y + 72, "Coller au-delà de", 11.5, anchor="lm")
    c.edit(230, y + 59, 60, 24, "300")
    c.text(298, y + 72, "caractères (0 = toujours frapper le texte)", 11.5, P["muted"], UI, "lm")
    c.check(24, y + 92, "Expansion automatique des abréviations", True)
    y2 = y + 138
    c.text(24, y2 + 38, "Afficher Frappe Express :", 11.5, anchor="lm")
    c.edit(230, y2 + 25, 220, 24, "Ctrl + Alt + F")
    c.button(458, y2 + 24, 80, 26, "Effacer")
    c.text(24, y2 + 72, "Choisir un texte (mini-fenêtre) :", 11.5, anchor="lm")
    c.edit(230, y2 + 59, 220, 24, "Ctrl + Alt + Espace")
    c.button(458, y2 + 58, 80, 26, "Effacer")
    y3 = y2 + 110
    c.text(24, y3 + 38, "Thème :", 11.5, anchor="lm")
    c.combo(230, y3 + 24, 220, 24, "Sombre" if P["dark"] else "Comme Windows")
    c.text(24, y3 + 72, "Police du collage enrichi :", 11.5, anchor="lm")
    c.button(230, y3 + 58, 220, 26, "Calibri, 11 pt")
    c.text(24, y3 + 100, "Police par défaut des textes mis en forme ou accompagnés d'une image. Chaque texte peut", 11.5, P["muted"], UI, "lm")
    c.text(24, y3 + 116, "avoir sa propre police.", 11.5, P["muted"], UI, "lm")
    y4 = y3 + 138
    c.check(24, y4 + 26, "Démarrer avec Windows (résident dans la zone de notification)", True)
    c.text(14, y4 + 76, "Préfixe, seuil et raccourcis : appliqués par OK ou Appliquer. Thème, police et cases à cocher :", 11.5, P["muted"], UI, "lm")
    c.text(14, y4 + 92, "appliqués immédiatement.", 11.5, P["muted"], UI, "lm")
    c.button(SET_CW - 318, SET_CH - 44, 96, 30, "OK", pressed=not P["dark"])
    c.button(SET_CW - 216, SET_CH - 44, 96, 30, "Annuler")
    c.button(SET_CW - 114, SET_CH - 44, 100, 30, "Appliquer")
    return c


save(settings_window(LIGHT).im, "parametres_hd.png", "parametres.png", 480)
save(settings_window(DARK).im, "parametres_sombre_hd.png", None)
print("ok")


# ---------------------------------------------------------------- Analyse en direct du champ actif (paint_live)
def wrap(c, text, px, f, width):
    words, lines, cur = text.split(" "), [], ""
    for w in words:
        t = (cur + " " + w).strip()
        if c.tw(t, px, f) > width and cur:
            lines.append(cur)
            cur = w
        else:
            cur = t
    if cur:
        lines.append(cur)
    return lines


def live_window(P, ok, details=False):
    LW, LH, DH = 480, 240, 104
    c = Canvas(LW, LH + (DH if details else 0), "Frappe Express — analyse du champ actif", P)
    d = c.d
    base = DH if details else 0
    if ok:
        col, tint = (46, 125, 50), ((30, 60, 35) if P["dark"] else (232, 245, 233))
        title = "Vous pouvez insérer une valeur secrète ici"
        explain = "Ce champ cache ce que vous tapez (points ou étoiles) : votre valeur secrète y sera insérée sans apparaître à l'écran."
        app, field = "Microsoft Edge", "champ de mot de passe (texte masqué)"
        tip = "Tapez l'abréviation de votre valeur secrète, ou choisissez-la dans la mini-fenêtre."
        tech = ["Programme : msedge.exe", "Classe du champ : « Chrome_RenderWidgetHostHWND » · ES_PASSWORD non · masquage non",
                "UI Automation : IsPassword oui · zone d'édition · « » · Chrome", "Méthode : UI Automation · 1 essai(s) · 42 ms"]
    else:
        col, tint = ((240, 110, 110), (70, 30, 40)) if P["dark"] else ((198, 47, 47), (253, 235, 238))
        title = "Pas de valeur secrète ici"
        explain = "Ce champ affiche en clair ce que vous tapez. Pour votre sécurité, Frappe Express n'y insérera pas de valeur secrète."
        app, field = "Microsoft Outlook", "zone de saisie de texte (texte visible)"
        tip = "C'est normal pour un message, un document ou une recherche. Vos textes ordinaires, eux, s'insèrent ici sans problème."
        tech = ["Programme : OUTLOOK.EXE", "Classe du champ : « RichEdit20WPT » · ES_PASSWORD non · masquage non",
                "UI Automation : non consultée (champ Windows classique)", "Méthode : Win32 (zone d'édition) · 0 essai(s) · 0 ms"]
    d.rectangle(c.R(0, 0, LW, 92), fill=tint)
    d.rectangle(c.R(0, 0, 5, 92), fill=col)
    d.ellipse(c.R(20, 20, 60, 60), fill=col)
    if ok:
        pts = [(31, 40), (37, 46), (49, 33)]
    else:
        pts = None
    if pts:
        d.line([((c.OX + x) * S, (c.OY + y) * S) for x, y in pts], fill=WHITE, width=3 * S)
    else:
        d.line(c.R(33, 33, 47, 47)[:4], fill=WHITE, width=3 * S)
        d.line([(c.OX + 47) * S, (c.OY + 33) * S, (c.OX + 33) * S, (c.OY + 47) * S], fill=WHITE, width=3 * S)
    c.text(74, 24, title, 15, P["text"], UIB, "lm")
    for i, l in enumerate(wrap(c, explain, 12.5, UI, LW - 74 - 18)[:3]):
        c.text(74, 47 + i * 17, l, 12.5, P["text"], UI, "lm")
    for i, (lab, val) in enumerate([("Application", app), ("Champ", field)]):
        y = 113 + i * 24
        c.text(20, y, lab, 12.5, P["muted"], UI, "lm")
        c.text(118, y, val, 12.5, P["text"], UI, "lm")
    d.rectangle(c.R(20, 158, 23, 200), fill=P["accent"])
    for i, l in enumerate(wrap(c, tip, 11.5, UI, LW - 30 - 18)[:3]):
        c.text(30, 166 + i * 16, l, 11.5, P["muted"], UI, "lm")
    if details:
        d.line(c.R(20, 208, LW - 18, 209), fill=P["card"])
        for i, l in enumerate(tech):
            while c.tw(l, 11.5) > LW - 40 and len(l) > 5:
                l = l[:-2] + "…" if not l.endswith("…") else l[:-2] + "…"
            c.text(20, 222 + i * 22, l, 11.5, P["muted"], UI, "lm")
    fy = base + LH - 30
    d.line(c.R(20, fy - 4, LW - 18, fy - 3), fill=P["card"])
    c.text(20, fy + 11, "Mise à jour en continu", 11.5, P["muted"], UI, "lm")
    c.text(LW - 14, fy + 11, "Masquer les détails techniques" if details else "Afficher les détails techniques", 11.5, P["accent"], UI, "rm")
    return c.im


a, b = live_window(LIGHT, True), live_window(LIGHT, False)
both = Image.new("RGB", (a.width + b.width + 24 * S, max(a.height, b.height)), WHITE)
both.paste(a, (0, 0))
both.paste(b, (a.width + 24 * S, 0))
save(both, "analyse_direct_hd.png", "analyse_direct.png")


# ---------------------------------------------------------------- Assistant d'installation (image réelle de l'assistant)
def installer():
    W, H = 620, 400
    im = Image.new("RGB", (W * S, H * S), (236, 239, 243))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([20 * S, 14 * S, (W - 20) * S, (H - 14) * S], radius=4 * S, fill=WHITE, outline=(170, 178, 188), width=S)
    d.text((30 * S, 26 * S), "Installation - Frappe Express", font=fnt(UI, 12), fill=(80, 80, 80), anchor="lm")
    d.line([20 * S, 38 * S, (W - 20) * S, 38 * S], fill=(220, 220, 220), width=S)
    wiz = Image.open(RES + "/wizard_200.bmp").convert("RGB")
    ph = 354 - 40
    pw = int(wiz.width * ph / wiz.height)
    im.paste(wiz.resize((pw * S, ph * S), Image.LANCZOS), (21 * S, 40 * S))
    x = 21 + pw + 18
    d.text((x * S, 66 * S), "Bienvenue dans l'assistant", font=fnt(UIBB, 16), fill=(0, 0, 0), anchor="lm")
    d.text((x * S, 88 * S), "d'installation de Frappe Express", font=fnt(UIBB, 16), fill=(0, 0, 0), anchor="lm")
    lines = [f"Cet assistant va installer Frappe Express {VERSION}", "sur votre ordinateur.", "",
             "Frappe Express insère vos textes prédéfinis", "à l'endroit du curseur, dans toutes les", "applications.", "",
             "Vos textes personnels sont conservés lors", "d'une mise à jour.", "", "Cliquez sur Suivant pour continuer."]
    for i, t in enumerate(lines):
        d.text((x * S, (122 + i * 17) * S), t, font=fnt(UI, 12), fill=(30, 30, 30), anchor="lm")
    d.rectangle([21 * S, 354 * S, (W - 21) * S, (H - 15) * S], fill=(240, 240, 240))
    d.rounded_rectangle([410 * S, 362 * S, 496 * S, 382 * S], radius=2 * S, fill=(0, 103, 192), outline=(0, 84, 153), width=S)
    d.text((453 * S, 372 * S), "Suivant >", font=fnt(UI, 11.5), fill=WHITE, anchor="mm")
    d.rounded_rectangle([506 * S, 362 * S, 592 * S, 382 * S], radius=2 * S, fill=(253, 253, 253), outline=(173, 173, 173), width=S)
    d.text((549 * S, 372 * S), "Annuler", font=fnt(UI, 11.5), fill=(0, 0, 0), anchor="mm")
    im.save(MAN + "/installation.png", optimize=True)


installer()
print("ok installation")
