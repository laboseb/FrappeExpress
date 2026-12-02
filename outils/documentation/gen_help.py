# Illustrations de l'aide intégrée de Frappe Express (schémas dans le style de l'application).
import sys
from PIL import Image, ImageDraw, ImageFont
OUT = sys.argv[1]
ICON = sys.argv[2]
F = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FM = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
def f(s, b=False, m=False): return ImageFont.truetype(FM if m else (FB if b else F), s)
BAN = (28, 47, 66); ACC = (0, 90, 158); PALE = (227, 240, 250); GRID = (205, 212, 220); TXT = (32, 32, 32); MUT = (112, 112, 112)
GREEN = (46, 125, 50); ORANGE = (230, 126, 34); YEL = (255, 236, 150); RED = (198, 47, 47)
S = 2  # suréchantillonnage pour un rendu net

def canvas(w, h, bg=(255, 255, 255)):
    im = Image.new("RGB", (w * S, h * S), bg); return im, ImageDraw.Draw(im)
def R(*v): return [x * S for x in v]
def T(d, xy, s, size=12, col=TXT, b=False, m=False, anchor="la"):
    d.text((xy[0] * S, xy[1] * S), s, font=f(size * S, b, m), fill=col, anchor=anchor)
def save(im, name):
    im = im.resize((im.width // S, im.height // S), Image.LANCZOS); im.save(f"{OUT}/{name}", optimize=True)
def window(d, x, y, w, h, title, banner=True):
    d.rounded_rectangle(R(x, y, x + w, y + h), radius=6 * S, fill=(255, 255, 255), outline=(170, 178, 188), width=S)
    d.rectangle(R(x + 1, y + 1, x + w - 1, y + 24), fill=(240, 242, 245))
    T(d, (x + 10, y + 6), title, 10, MUT)
    for i, c in enumerate([(230, 230, 230)] * 3):
        d.rectangle(R(x + w - 18 - i * 20, y + 8, x + w - 8 - i * 20, y + 16), outline=(160, 160, 160), width=S)
    if banner:
        d.rectangle(R(x + 1, y + 25, x + w - 1, y + 55), fill=BAN)
        T(d, (x + 12, y + 31), "Frappe Express", 13, (255, 255, 255), True)
def callout(d, x, y, n):
    d.ellipse(R(x - 11, y - 11, x + 11, y + 11), fill=ORANGE, outline=(255, 255, 255), width=2 * S)
    T(d, (x, y + 1), str(n), 12, (255, 255, 255), True, anchor="mm")
def button(d, x, y, w, label, col):
    d.rounded_rectangle(R(x, y, x + w, y + 24), radius=4 * S, fill=col)
    T(d, (x + w / 2, y + 12), label, 10, (255, 255, 255), True, anchor="mm")
def listrows(d, x, y, w, rows, colw=(30, 70), sel=None, h=20, usages=None):
    d.rectangle(R(x, y, x + w, y + h), fill=(246, 247, 249)); d.line(R(x, y + h, x + w, y + h), fill=GRID, width=S)
    for t, cx in [("N°", x + 6), ("Abréviation", x + colw[0] + 6), ("Libellé", x + colw[0] + colw[1] + 6)]:
        T(d, (cx, y + 4), t, 10, MUT)
    for i, (n, a, l) in enumerate(rows):
        yy = y + h + i * h
        bg = (204, 228, 247) if sel == i else (PALE if i % 2 else (255, 255, 255))
        d.rectangle(R(x, yy, x + w, yy + h), fill=bg)
        T(d, (x + colw[0] - 6, yy + 4), str(n), 10, TXT, anchor="ra")
        T(d, (x + colw[0] + 6, yy + 4), a, 10)
        col = RED if "•" in l else TXT
        T(d, (x + colw[0] + colw[1] + 6, yy + 4), l, 10, col, "•" in l)
    if usages:
        T(d, (x + w - 6, y + 4), "Usages", 10, MUT, anchor="ra")
        for i, u in enumerate(usages):
            T(d, (x + w - 8, y + h + i * h + 4), str(u), 10, TXT, anchor="ra")
    d.rectangle(R(x, y, x + w, y + h + len(rows) * h), outline=GRID, width=S)

# 1. Abréviation
im, d = canvas(640, 210)
for i, (x, title) in enumerate([(14, "Vous tapez…"), (346, "…Frappe Express insère")]):
    window(d, x, 30, 280, 160, "Messagerie", banner=False)
    T(d, (x, 8), title, 12, ACC, True)
    T(d, (x + 14, 72), "Bonjour Madame Durand,", 12)
    T(d, (x + 14, 96), "Veuillez trouver ci-joint le compte rendu.", 10)
T(d, (28, 128), "Veuillez agréer…", 10, MUT)
d.rounded_rectangle(R(26, 146, 72, 168), radius=3 * S, fill=YEL); T(d, (30, 149), ";cdt", 12, TXT, True, True)
d.line(R(74, 148, 74, 168), fill=TXT, width=2 * S)
T(d, (360, 128), "Cordialement,", 12, ACC, True); T(d, (360, 164), "J. Dupont", 12, ACC, True)
d.polygon([(304 * S, 100 * S), (330 * S, 115 * S), (304 * S, 130 * S)], fill=ORANGE); d.rectangle(R(296, 110, 306, 120), fill=ORANGE)
save(im, "abreviation.png")

# 3. Mots de passe
im, d = canvas(640, 250)
T(d, (14, 8), "Dans la liste", 12, ACC, True)
listrows(d, 14, 32, 290, [(1, ";adr", "Adresse postale"), (2, ";bjr", "Formule d'ouverture"), (3, ";intra", "Intranet   ••••••••"), (4, ";vpn", "••••••••")], colw=(28, 66))
T(d, (14, 146), "Les mots de passe n'apparaissent que", 10, MUT); T(d, (14, 162), "sous forme de 8 points, quelle que", 10, MUT); T(d, (14, 178), "soit leur longueur réelle.", 10, MUT)
T(d, (336, 8), "À la création", 12, ACC, True)
d.rounded_rectangle(R(336, 32, 626, 236), radius=6 * S, outline=GRID, width=S)
T(d, (348, 44), "☑ Valeur secrète (masquée)", 10, TXT, True)
for i, lab in enumerate(["Mot de passe :", "Confirmation :"]):
    T(d, (348, 76 + i * 32), lab, 10); d.rectangle(R(448, 72 + i * 32, 614, 94 + i * 32), outline=GRID, width=S); T(d, (454, 75 + i * 32), "●●●●●●●●●●●", 11)
T(d, (348, 140), "Après enregistrement : jamais réaffiché,", 9, MUT); T(d, (348, 155), "jamais modifiable ; inséré par frappe", 9, MUT); T(d, (348, 170), "(pas de presse-papiers), seulement dans", 9, MUT); T(d, (348, 185), "un champ « mot de passe » masqué.", 9, MUT)
button(d, 348, 204, 100, "Enregistrer", GREEN)
save(im, "motdepasse.png")

# 4. Mini-fenêtre
im, d = canvas(640, 330, (248, 249, 251))
window(d, 10, 10, 620, 310, "Traitement de texte", banner=False)
T(d, (30, 50), "Compte rendu de réunion du 01/11/2026", 12, TXT, True)
T(d, (30, 80), "Prochaine étape :", 11); d.line(R(150, 80, 150, 96), fill=TXT, width=2 * S)
px, py = 140, 104
d.rounded_rectangle(R(px + 4, py + 4, px + 404, py + 214), radius=4 * S, fill=(200, 205, 212))
d.rectangle(R(px, py, px + 400, py + 210), fill=(255, 255, 255), outline=(150, 160, 170), width=S)
d.rectangle(R(px, py, px + 400, py + 28), fill=BAN); T(d, (px + 10, py + 7), "Choisir un texte à insérer", 11, (255, 255, 255), True); T(d, (px + 300, py + 8), "Ctrl+Alt+Espace", 9, (217, 194, 163))
d.rectangle(R(px + 10, py + 36, px + 390, py + 58), outline=ACC, width=S); T(d, (px + 16, py + 39), "rdv", 11)
rows = [(";rdv", "Proposition de rendez-vous"), (";rdvtel", "Rendez-vous téléphonique")]
for i, (a, l) in enumerate(rows):
    yy = py + 66 + i * 22; d.rectangle(R(px + 10, yy, px + 390, yy + 22), fill=(0, 120, 215) if i == 0 else (255, 255, 255))
    c = (255, 255, 255) if i == 0 else TXT; T(d, (px + 16, yy + 4), a, 10, c); T(d, (px + 100, yy + 4), l, 10, c)
d.rectangle(R(px + 10, py + 66, px + 390, py + 140), outline=GRID, width=S)
T(d, (px + 12, py + 148), "Je vous propose un rendez-vous le…", 9, MUT)
T(d, (px + 12, py + 188), "Entrée : insérer    Échap : fermer    ↑ ↓ : choisir", 9, MUT)
save(im, "minifenetre.png")

# 5. Zone de notification
im, d = canvas(640, 240, (236, 240, 245))
d.rectangle(R(0, 200, 640, 240), fill=(32, 36, 44))
icon = Image.open(ICON).convert("RGBA").resize((22 * S, 22 * S), Image.LANCZOS)
for i in range(4):
    d.rounded_rectangle(R(420 + i * 30, 209, 442 + i * 30, 231), radius=4 * S, fill=(90, 96, 108))
im.paste(icon, (540 * S, 209 * S), icon)
d.ellipse(R(533, 202, 569, 238), outline=ORANGE, width=3 * S)
T(d, (584, 207), "14:35", 10, (255, 255, 255)); T(d, (578, 222), "01/11/2026", 8, (200, 200, 200))
mx, my = 330, 16
d.rectangle(R(mx + 3, my + 3, mx + 253, my + 183), fill=(190, 196, 204))
d.rectangle(R(mx, my, mx + 250, my + 180), fill=(255, 255, 255), outline=(160, 168, 178), width=S)
items = [("Afficher Frappe Express", "Ctrl+Alt+F", True), ("Choisir un texte…", "Ctrl+Alt+Espace", False), None,
         ("✓ Expansion automatique", "", False), ("✓ Démarrer avec Windows", "", False), None, ("Aide", "", False), ("Quitter", "", False)]
yy = my + 6
for it in items:
    if it is None:
        d.line(R(mx + 8, yy + 4, mx + 242, yy + 4), fill=GRID, width=S); yy += 9; continue
    t, k, b = it; T(d, (mx + 12, yy + 2), t, 10, TXT, b); T(d, (mx + 242, yy + 3), k, 9, MUT, anchor="ra"); yy += 21
d.line(R(470, 196, 548, 206), fill=ORANGE, width=2 * S)
T(d, (14, 40), "Clic sur l'icône :", 12, ACC, True); T(d, (14, 60), "ouvre la fenêtre.", 11)
T(d, (14, 100), "Clic droit :", 12, ACC, True); T(d, (14, 120), "menu rapide.", 11)
save(im, "notification.png")

# 7. Images : collage enrichi selon l'application réceptrice
im, d = canvas(640, 300, (248, 249, 251))
T(d, (14, 8), "Une seule abréviation : ;sign", 12, ACC, True)
# gauche : Outlook (accepte les images)
window(d, 14, 34, 300, 230, "Messagerie (Outlook, Word…)", banner=False)
T(d, (28, 72), "Bonjour,", 11); T(d, (28, 96), "Cordialement,", 11, TXT, True); T(d, (28, 114), "Jean Dupont", 11)
T(d, (28, 132), "Service des admissions", 10, MUT)
logo = Image.open(ICON).convert("RGBA").resize((46 * S, 46 * S), Image.LANCZOS)
im.paste(logo, (28 * S, 156 * S), logo)
T(d, (82, 166), "Logo du service", 11, ACC, True); T(d, (82, 184), "(image insérée)", 9, MUT)
d.rounded_rectangle(R(28, 222, 300, 252), radius=4 * S, fill=(232, 245, 233)); T(d, (38, 230), "✓ Texte et image", 11, GREEN, True)
# droite : Bloc-notes (texte seul)
window(d, 326, 34, 300, 230, "Bloc-notes (texte seul)", banner=False)
T(d, (340, 72), "Bonjour,", 11); T(d, (340, 96), "Cordialement,", 11, TXT, True); T(d, (340, 114), "Jean Dupont", 11)
T(d, (340, 132), "Service des admissions", 10, MUT)
d.rounded_rectangle(R(340, 156, 386, 202), radius=4 * S, outline=(200, 200, 200), width=S)
d.line(R(340, 156, 386, 202), fill=(215, 215, 215), width=S); d.line(R(386, 156, 340, 202), fill=(215, 215, 215), width=S)
T(d, (396, 166), "Pas d'image :", 11, MUT, True); T(d, (396, 184), "l'application ne sait pas en afficher", 9, MUT)
d.rounded_rectangle(R(340, 222, 612, 252), radius=4 * S, fill=(253, 243, 226)); T(d, (350, 230), "→ Texte seul (fonctionnement normal)", 11, ORANGE, True)
T(d, (14, 276), "C'est l'application qui choisit ce qu'elle sait afficher : Frappe Express lui fournit les deux.", 10, MUT)
save(im, "images.png")
print("ok images")

# 8. Mise en forme du texte
HL = (255, 255, 0); DRED = (192, 0, 0)
im, d = canvas(640, 330, (248, 249, 251))
T(d, (14, 8), "1. Mettez en forme dans Frappe Express", 12, ACC, True)
d.rounded_rectangle(R(14, 30, 626, 140), radius=5 * S, fill=(255, 255, 255), outline=GRID, width=S)
for i, (lab, kw) in enumerate([("G", {"b": True}), ("I", {}), ("S", {}), ("ab", {})]):
    on = i == 0
    d.rectangle(R(26 + i * 30, 40, 52 + i * 30, 62), fill=(0, 120, 215) if on else (240, 240, 240), outline=(170, 170, 170), width=S)
    T(d, (39 + i * 30, 51), lab, 10, (255, 255, 255) if on else TXT, anchor="mm", **kw)
d.rectangle(R(57, 41, 81, 61), fill=(240, 240, 240)); d.text((69 * S, 51 * S), "I", font=ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Oblique.ttf", 10 * S), fill=TXT, anchor="mm")
d.line(R(94, 58, 104, 58), fill=TXT, width=S); d.line(R(122, 51, 136, 51), fill=TXT, width=S)
for lab, x0, w in [("11 ▾", 152, 42), ("Couleur", 202, 74), ("Surlignage", 284, 86), ("Sans mise en forme", 378, 130)]:
    d.rectangle(R(x0, 40, x0 + w, 62), fill=(240, 240, 240), outline=(170, 170, 170), width=S); T(d, (x0 + w / 2, 51), lab, 10, TXT, anchor="mm")
d.rectangle(R(26, 70, 614, 130), outline=GRID, width=S)
T(d, (34, 78), "Rendez-vous le", 12); x = 34 + int(d.textlength("Rendez-vous le ", font=f(12 * S)) / S)
xe = x + int(d.textlength("lundi 9 h 30 ", font=f(12 * S, True)) / S); d.rectangle(R(x - 2, 76, xe - 4, 96), fill=HL); T(d, (x, 78), "lundi 9 h 30", 12, TXT, True)
T(d, (xe, 78), "à l'accueil.", 12)
T(d, (34, 104), "Merci de vous munir de votre", 12); T(d, (34 + int(d.textlength("Merci de vous munir de votre ", font=f(12 * S)) / S), 104), "carte d'identité", 12, DRED, True)
T(d, (14, 152), "2. Tapez l'abréviation : l'application choisit ce qu'elle sait afficher", 12, ACC, True)
window(d, 14, 176, 300, 120, "Outlook, Word, Teams…", banner=False)
x = 26 + int(d.textlength("Rendez-vous le ", font=f(11 * S)) / S); w = int(d.textlength("lundi 9 h 30", font=f(11 * S, True)) / S)
T(d, (26, 210), "Rendez-vous le", 11); d.rectangle(R(x - 2, 208, x + w + 2, 226), fill=HL); T(d, (x, 210), "lundi 9 h 30", 11, TXT, True)
T(d, (26, 234), "… votre", 11); T(d, (26 + int(d.textlength("… votre ", font=f(11 * S)) / S), 234), "carte d'identité", 11, DRED, True)
d.rounded_rectangle(R(26, 260, 300, 286), radius=4 * S, fill=(232, 245, 233)); T(d, (36, 266), "✓ Mise en forme conservée", 11, GREEN, True)
window(d, 326, 176, 300, 120, "Bloc-notes, champ simple…", banner=False)
T(d, (338, 210), "Rendez-vous le lundi 9 h 30", 11, TXT, m=True); T(d, (338, 234), "… votre carte d'identité", 11, TXT, m=True)
d.rounded_rectangle(R(338, 260, 612, 286), radius=4 * S, fill=(253, 243, 226)); T(d, (348, 266), "→ Texte brut (fonctionnement normal)", 11, ORANGE, True)
T(d, (14, 308), "Rien n'est perdu : le texte est toujours inséré en entier, avec ou sans mise en forme.", 10, MUT)
save(im, "miseenforme.png")

# 9. Chiffrement : clé propre au compte Windows
im, d = canvas(640, 360, (248, 249, 251))
def box(x, y, w, h, t1, t2, fill=(255, 255, 255), col=TXT):
    d.rounded_rectangle(R(x, y, x + w, y + h), radius=6 * S, fill=fill, outline=GRID, width=S)
    T(d, (x + w / 2, y + 14), t1, 11, col, True, anchor="mm"); T(d, (x + w / 2, y + 32), t2, 9, MUT, anchor="mm")
def arrow(x1, y1, x2, y2):
    d.line(R(x1, y1, x2, y2), fill=ACC, width=2 * S)
    import math
    a = math.atan2(y2 - y1, x2 - x1)
    p = [(x2, y2), (x2 - 9 * math.cos(a - 0.45), y2 - 9 * math.sin(a - 0.45)), (x2 - 9 * math.cos(a + 0.45), y2 - 9 * math.sin(a + 0.45))]
    d.polygon([(px * S, py * S) for px, py in p], fill=ACC)
T(d, (14, 8), "Comment la clé de chiffrement est obtenue", 12, ACC, True)
box(14, 34, 190, 46, "Secret interne", "intégré au programme")
box(14, 96, 190, 46, "Votre compte Windows", "identifiant SID (Active Directory)")
box(250, 64, 150, 46, "HKDF-SHA256", "dérivation de clé", PALE, ACC)
box(446, 64, 180, 46, "Clé AES 256 bits", "recalculée, jamais stockée", PALE, ACC)
arrow(204, 57, 250, 80); arrow(204, 119, 250, 96); arrow(400, 87, 446, 87)
box(250, 150, 376, 46, "AES-256-GCM  +  nonce aléatoire à chaque enregistrement", "chiffrement authentifié : toute modification du fichier est détectée")
arrow(536, 110, 536, 150)
box(250, 222, 180, 46, "config.dat", "vos textes, images, mots de passe")
box(446, 222, 180, 46, "Export personnel .fxe", "sauvegarde, changement de PC")
arrow(340, 196, 340, 222); arrow(536, 196, 536, 222)
d.rounded_rectangle(R(14, 288, 314, 346), radius=5 * S, fill=(232, 245, 233))
T(d, (24, 296), "✓ Même compte, autre PC du domaine", 11, GREEN, True); T(d, (24, 316), "fichier lisible : configuration transférable", 9, MUT)
d.rounded_rectangle(R(326, 288, 626, 346), radius=5 * S, fill=(253, 236, 234))
T(d, (336, 296), "✗ Autre compte (même PC ou non)", 11, RED, True); T(d, (336, 316), "fichier illisible : accès refusé", 9, MUT)
T(d, (14, 196 - 40), "", 9)
save(im, "securite.png")

# 10. Version 2.0 : un mot de passe ne s'insère que dans un champ masqué
im, d = canvas(640, 250)
T(d, (14, 8), "Champ « mot de passe » : inséré", 12, GREEN, True)
window(d, 14, 32, 290, 170, "Connexion", banner=False)
T(d, (30, 72), "Identifiant :", 10); d.rectangle(R(118, 68, 290, 90), outline=GRID, width=S); T(d, (124, 72), "sbailleul", 10)
T(d, (30, 108), "Mot de passe :", 10); d.rectangle(R(118, 104, 290, 126), outline=ACC, width=2 * S); T(d, (124, 107), "●●●●●●●●●●", 11)
d.ellipse(R(268, 136, 292, 160), fill=GREEN); T(d, (280, 149), "✓", 13, (255, 255, 255), True, anchor="mm")
T(d, (30, 170), "Tapé : ;vpn  →  caractères masqués", 9, MUT)
T(d, (336, 8), "Champ ordinaire : refusé", 12, RED, True)
window(d, 336, 32, 290, 170, "Bloc-notes", banner=False)
T(d, (352, 70), "Compte rendu de la réunion", 10)
T(d, (352, 92), "Tapé : ;vpn  →  rien n'est inséré,", 9, MUT); T(d, (352, 107), "l'abréviation est effacée.", 9, MUT)
d.ellipse(R(590, 136, 614, 160), fill=RED); T(d, (602, 148), "✗", 13, (255, 255, 255), True, anchor="mm")
d.rounded_rectangle(R(360, 176, 632, 238), radius=6 * S, fill=(43, 43, 43))
T(d, (372, 184), "⚠ Valeur secrète non insérée", 10, (255, 255, 255), True)
T(d, (372, 202), "« ;vpn » ne s'insère que dans un", 9, (220, 220, 220)); T(d, (372, 217), "champ « mot de passe » (texte masqué).", 9, (220, 220, 220))
save(im, "motdepasse_champ.png")
print("ok v20")
