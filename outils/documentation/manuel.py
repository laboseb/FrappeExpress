# Mode d'emploi PDF illustré de Frappe Express (logiciel libre, GNU GPL v3 ou ultérieure).
import os
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import mm
from reportlab.lib import colors
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.enums import TA_CENTER, TA_LEFT
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (BaseDocTemplate, PageTemplate, Frame, Paragraph, Spacer, Image,
                                Table, TableStyle, PageBreak, KeepTogether, NextPageTemplate, CondPageBreak)
from reportlab.platypus.tableofcontents import TableOfContents

# Usage : manuel.py <version> [fichier PDF de sortie]
import sys
VERSION = sys.argv[1] if len(sys.argv) > 1 else "2.0.0"
HERE = os.path.dirname(os.path.abspath(__file__))
AIDE = os.path.normpath(os.path.join(HERE, "..", "..", "res", "aide")) + os.sep
RES = os.path.normpath(os.path.join(HERE, "..", "..", "res")) + os.sep
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(HERE, "FrappeExpress-Mode-emploi-" + VERSION + ".pdf")

D = "/usr/share/fonts/truetype/dejavu/"
pdfmetrics.registerFont(TTFont("Sans", D + "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("Sans-B", D + "DejaVuSans-Bold.ttf"))
pdfmetrics.registerFont(TTFont("Sans-I", D + "DejaVuSans-Oblique.ttf"))
pdfmetrics.registerFont(TTFont("Mono", D + "DejaVuSansMono.ttf"))
pdfmetrics.registerFontFamily("Sans", normal="Sans", bold="Sans-B", italic="Sans-I", boldItalic="Sans-B")

ACC = colors.HexColor("#005A9E")
ACC_L = colors.HexColor("#E8F1F9")
ORANGE = colors.HexColor("#E67E22")
ORANGE_L = colors.HexColor("#FDF3E2")
GREEN = colors.HexColor("#2E7D32")
TXT = colors.HexColor("#1F2328")
MUTED = colors.HexColor("#5B6470")
LINE = colors.HexColor("#D9DEE4")
YEL = colors.HexColor("#B0885F")  # beige-or du logo
NAVY = colors.HexColor("#1C2F42")  # bleu marine du logo
SAND = colors.HexColor("#E3CFB2")

ss = {
    "body": ParagraphStyle("body", fontName="Sans", fontSize=10, leading=14.5, textColor=TXT, spaceAfter=6),
    "h1": ParagraphStyle("h1", fontName="Sans-B", fontSize=18, leading=22, textColor=ACC, spaceBefore=4, spaceAfter=4),
    "h2": ParagraphStyle("h2", fontName="Sans-B", fontSize=12.5, leading=16, textColor=TXT, spaceBefore=10, spaceAfter=5),
    "bullet": ParagraphStyle("bullet", fontName="Sans", fontSize=10, leading=14.5, textColor=TXT, leftIndent=14, bulletIndent=2, spaceAfter=3),
    "step": ParagraphStyle("step", fontName="Sans", fontSize=10, leading=14.5, textColor=TXT),
    "caption": ParagraphStyle("caption", fontName="Sans-I", fontSize=8.5, leading=11, textColor=MUTED, alignment=TA_CENTER, spaceBefore=3, spaceAfter=10),
    "box": ParagraphStyle("box", fontName="Sans", fontSize=9.5, leading=13.5, textColor=TXT),
    "cell": ParagraphStyle("cell", fontName="Sans", fontSize=9, leading=12, textColor=TXT),
    "cellb": ParagraphStyle("cellb", fontName="Sans-B", fontSize=9, leading=12, textColor=TXT),
    "toc1": ParagraphStyle("toc1", fontName="Sans", fontSize=10.5, leading=19, textColor=TXT, leftIndent=6),
}


def P(t, st="body"):
    return Paragraph(t, ss[st])


def kbd(k):
    return f'<font name="Mono" backColor="#F2F4F7" size="9">&nbsp;{k}&nbsp;</font>'


def code(t):
    return f'<font name="Mono" color="#005A9E">{t}</font>'


class H1(Paragraph):
    """Titre de chapitre, inscrit dans le sommaire."""
    def __init__(self, num, text):
        self.toc_text = f"{num}.  {text}"
        super().__init__(f'<font color="#E67E22">{num}.</font>&nbsp;&nbsp;{text}', ss["h1"])


def rule():
    t = Table([[""]], colWidths=[170 * mm], rowHeights=[1.2])
    t.setStyle(TableStyle([("BACKGROUND", (0, 0), (-1, -1), LINE)]))
    return t


_CH = [0]


def chapter(_num, title, intro=None):
    _CH[0] += 1
    num = _CH[0]
    out = [CondPageBreak(95 * mm), H1(num, title), rule(), Spacer(1, 6)]
    if intro:
        out.append(P(intro))
    return out


def bullets(items):
    return [Paragraph(i, ss["bullet"], bulletText="•") for i in items]


def box(text, kind="tip"):
    bg, bar, label = {"tip": (ACC_L, ACC, "Conseil"), "warn": (ORANGE_L, ORANGE, "Attention"), "info": (ACC_L, ACC, "Bon à savoir")}[kind]
    p = Paragraph(f'<b><font color="{bar.hexval().replace("0x", "#")}">{label} — </font></b>{text}', ss["box"])
    t = Table([["", p]], colWidths=[4, 166 * mm - 4])
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (0, 0), bar), ("BACKGROUND", (1, 0), (1, 0), bg),
        ("LEFTPADDING", (1, 0), (1, 0), 10), ("RIGHTPADDING", (1, 0), (1, 0), 10),
        ("TOPPADDING", (0, 0), (-1, -1), 8), ("BOTTOMPADDING", (0, 0), (-1, -1), 8),
    ]))
    return KeepTogether([Spacer(1, 4), t, Spacer(1, 8)])


def img(path, width_mm, caption=None):
    from PIL import Image as PI
    w, h = PI.open(path).size
    width = width_mm * mm
    im = Image(path, width=width, height=width * h / w)
    t = Table([[im]], colWidths=[width + 4])
    t.setStyle(TableStyle([("BOX", (0, 0), (-1, -1), 0.6, LINE), ("LEFTPADDING", (0, 0), (-1, -1), 2),
                           ("RIGHTPADDING", (0, 0), (-1, -1), 2), ("TOPPADDING", (0, 0), (-1, -1), 2),
                           ("BOTTOMPADDING", (0, 0), (-1, -1), 2)]))
    parts = [Spacer(1, 4), t]
    if caption:
        parts.append(P(caption, "caption"))
    else:
        parts.append(Spacer(1, 8))
    return KeepTogether(parts)


def steps(items):
    rows = []
    for i, t in enumerate(items, 1):
        num = Paragraph(f'<font color="white"><b>{i}</b></font>', ParagraphStyle("n", fontName="Sans-B", fontSize=10, alignment=TA_CENTER, leading=12))
        rows.append([num, P(t, "step")])
    t = Table(rows, colWidths=[8 * mm, 158 * mm])
    style = [("VALIGN", (0, 0), (-1, -1), "MIDDLE"), ("TOPPADDING", (0, 0), (-1, -1), 5), ("BOTTOMPADDING", (0, 0), (-1, -1), 5),
             ("LEFTPADDING", (1, 0), (1, -1), 8)]
    for r in range(len(rows)):
        style.append(("BACKGROUND", (0, r), (0, r), ACC))
        style.append(("LINEBELOW", (1, r), (1, r), 0.4, LINE))
    t.setStyle(TableStyle(style))
    return [t, Spacer(1, 8)]


def table(header, rows, widths):
    data = [[P(h, "cellb") for h in header]] + [[P(c, "cell") for c in r] for r in rows]
    t = Table(data, colWidths=[w * mm for w in widths], repeatRows=1)
    style = [("BACKGROUND", (0, 0), (-1, 0), ACC_L), ("GRID", (0, 0), (-1, -1), 0.5, LINE),
             ("VALIGN", (0, 0), (-1, -1), "TOP"), ("TOPPADDING", (0, 0), (-1, -1), 5), ("BOTTOMPADDING", (0, 0), (-1, -1), 5)]
    for r in range(1, len(data)):
        if r % 2 == 0:
            style.append(("BACKGROUND", (0, r), (-1, r), colors.HexColor("#F6F9FC")))
    t.setStyle(TableStyle(style))
    # les tableaux courts ne sont pas coupés entre deux pages
    return [KeepTogether([t]) if len(rows) <= 8 else t, Spacer(1, 10)]


# ---------------------------------------------------------------- Mise en page
class Doc(BaseDocTemplate):
    def __init__(self, fn):
        super().__init__(fn, pagesize=A4, leftMargin=20 * mm, rightMargin=20 * mm, topMargin=24 * mm, bottomMargin=20 * mm,
                         title="Frappe Express — Mode d'emploi", author="S.BAILLEUL", subject=f"Mode d'emploi de la version {VERSION}",
                         creator="Frappe Express")
        W, H = A4
        cover = Frame(0, 0, W, H, leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0, id="cover")
        body = Frame(20 * mm, 20 * mm, W - 40 * mm, H - 44 * mm, id="body")
        self.addPageTemplates([PageTemplate("cover", [cover], onPage=draw_cover), PageTemplate("body", [body], onPage=draw_page)])

    def afterFlowable(self, f):
        if isinstance(f, H1):
            self.notify("TOCEntry", (0, f.toc_text, self.page))


def draw_cover(c, doc):
    W, H = A4
    c.saveState()
    # dégradé bleu
    steps_ = 60
    for i in range(steps_):
        t = i / steps_
        col = colors.Color((38 + (18 - 38) * t) / 255, (62 + (31 - 62) * t) / 255, (86 + (44 - 86) * t) / 255)
        c.setFillColor(col)
        c.rect(0, H - (i + 1) * H * 0.62 / steps_, W, H * 0.62 / steps_ + 1, stroke=0, fill=1)
    c.setFillColor(colors.Color(1, 1, 1, alpha=0.06))
    c.circle(W - 30 * mm, H - 20 * mm, 70 * mm, stroke=0, fill=1)
    c.circle(W - 10 * mm, H * 0.45, 40 * mm, stroke=0, fill=1)
    c.setFillAlpha(1)
    # ombre douce derrière l'icône
    c.drawImage(RES + "logo_embleme.png", 20 * mm, H - 94 * mm, 60 * mm, 60 * mm, mask="auto")
    c.setFillColor(colors.white)
    c.setFont("Sans-B", 36)
    c.drawString(22 * mm, H - 115 * mm, "Frappe Express")
    c.setFillColor(YEL)
    c.rect(22 * mm, H - 122 * mm, 34 * mm, 1.6 * mm, stroke=0, fill=1)
    c.setFillColor(SAND)
    c.setFont("Sans", 15)
    c.drawString(22 * mm, H - 135 * mm, "L'efficacité au bout des doigts.")
    c.setFillColor(colors.white)
    c.setFont("Sans-B", 22)
    c.drawString(22 * mm, H - 160 * mm, "Mode d'emploi illustré")
    c.setFont("Sans", 11)
    c.setFillColor(SAND)
    c.drawString(22 * mm, H - 169 * mm, f"Version {VERSION}  ·  Windows 10 et 11  ·  Logiciel libre (GNU GPL v3)")
    # bas de page blanc : promesse
    y = H * 0.38 - 16 * mm
    c.setFillColor(TXT)
    items = [("Tapez ;bjr", "obtenez « Bonjour, » : vos formules en deux touches."),
             ("Ctrl+Alt+Espace", "retrouvez un texte dans une liste, sans retenir d'abréviation."),
             ("Valeurs secrètes", "mots de passe et codes insérés uniquement dans un champ masqué, jamais affichés."),
             ("Thème clair ou sombre", "comme Windows, ou à votre goût ; police propre à chaque texte."),
             ("Images et mise en forme", "logo, gras, couleurs, surlignage : en un seul geste."),
             ("Chiffrement AES-256", "clé propre à votre compte Windows : illisible pour les autres.")]
    for i, (a, b) in enumerate(items):
        yy = y - i * 12 * mm
        c.setFillColor(YEL)
        c.roundRect(22 * mm, yy - 2.5 * mm, 3 * mm, 9 * mm, 1 * mm, stroke=0, fill=1)
        c.setFont("Sans-B", 12)
        c.setFillColor(TXT)
        c.drawString(30 * mm, yy + 2 * mm, a)
        c.setFont("Sans", 10.5)
        c.setFillColor(MUTED)
        c.drawString(30 * mm, yy - 3 * mm, b)
    c.setFont("Sans", 8.5)
    c.setFillColor(MUTED)
    c.drawString(22 * mm, 14 * mm, "© Nov. 2026 S.BAILLEUL  ·  Distribué sous licence GNU GPL v3 ou ultérieure  ·  Logiciel libre, sans garantie.")
    c.restoreState()


def draw_page(c, doc):
    W, H = A4
    c.saveState()
    c.setFillColor(NAVY)
    c.rect(0, H - 12 * mm, W, 12 * mm, stroke=0, fill=1)
    c.drawImage(RES + "logo_embleme.png", 20 * mm, H - 10.5 * mm, 9 * mm, 9 * mm, mask="auto")
    c.setFillColor(colors.white)
    c.setFont("Sans-B", 10)
    c.drawString(31 * mm, H - 7.4 * mm, "Frappe Express")
    c.setFont("Sans", 9)
    c.setFillColor(SAND)
    c.drawRightString(W - 20 * mm, H - 7.4 * mm, f"Mode d'emploi · version {VERSION}")
    c.setStrokeColor(LINE)
    c.setLineWidth(0.5)
    c.line(20 * mm, 13 * mm, W - 20 * mm, 13 * mm)
    c.setFont("Sans", 8)
    c.setFillColor(MUTED)
    c.drawString(20 * mm, 8.5 * mm, "Frappe Express — © Nov. 2026 S.BAILLEUL — licence GNU GPL v3 ou ultérieure")
    c.drawRightString(W - 20 * mm, 8.5 * mm, f"Page {doc.page}")
    c.restoreState()


# ---------------------------------------------------------------- Contenu
story = [NextPageTemplate("body"), PageBreak()]

toc = TableOfContents()
toc.levelStyles = [ss["toc1"]]
toc.dotsMinLevel = 0
story += [P("Sommaire", "h1"), rule(), Spacer(1, 8), toc, PageBreak()]

# 1. Présentation
story += chapter(1, "Présentation",
    "Frappe Express insère vos textes prédéfinis — formules de politesse, signatures, adresses, consignes, "
    "mots de passe… — <b>à l'endroit où se trouve le curseur</b>, dans n'importe quelle application Windows : "
    "messagerie, traitement de texte, navigateur, logiciel métier.")
story.append(img(AIDE + "abreviation.png", 150, "Une abréviation tapée est aussitôt remplacée par son texte."))
story.append(P("Trois façons de l'utiliser", "h2"))
story += bullets([
    f"<b>Abréviation</b> : tapez le préfixe suivi de l'abréviation, par exemple {code(';bjr')}. Elle est remplacée instantanément.",
    f"<b>Mini-fenêtre « Choisir un texte »</b> : {kbd('Ctrl')}+{kbd('Alt')}+{kbd('Espace')} ouvre la liste de vos textes, sans avoir à retenir d'abréviation.",
    f"<b>Fenêtre de gestion</b> : {kbd('Ctrl')}+{kbd('Alt')}+{kbd('F')} l'affiche pour créer, modifier ou supprimer vos textes.",
])
story.append(P("Configuration requise", "h2"))
story += bullets(["Windows 10 (version 1607 ou ultérieure) ou Windows 11, 64 bits. Thème sombre : Windows 10 version 1809 ou ultérieure.",
                  "Aucun droit administrateur nécessaire pour une installation personnelle.",
                  "Environ 3 Mo d'espace disque. Aucune connexion Internet requise."])

# 2. Installation
story += chapter(2, "Installation")
story += steps([
    f"Lancez {code('FrappeExpress-Setup-' + VERSION + '.exe')}. Un écran d'accueil s'affiche quelques secondes.",
    "Choisissez <b>« Installer seulement pour moi »</b> (recommandé, sans droits administrateur) ou <b>« pour tous les utilisateurs »</b> (droits administrateur requis).",
    "Suivez l'assistant. À l'étape <i>Tâches supplémentaires</i>, laissez cochée l'option <b>Démarrer Frappe Express avec Windows</b>.",
    "À la fin, laissez cochée la case <b>Lancer Frappe Express maintenant</b> et cliquez sur <b>Terminer</b>.",
])
story.append(img(os.path.join(HERE, "installation.png"), 125, "L'assistant d'installation, entièrement en français."))
story.append(box("Au premier lancement, un message de bienvenue rappelle les gestes essentiels. "
                 "Une mise à jour s'installe simplement par-dessus la version précédente : vos textes sont conservés.", "info"))
story.append(box("Windows SmartScreen peut afficher « Windows a protégé votre ordinateur » pour un logiciel non signé. "
                 "Cliquez sur <b>Informations complémentaires</b> puis <b>Exécuter quand même</b>, si le fichier provient d'une source de confiance.", "warn"))

# 3. Premiers pas
story += chapter(3, "Premiers pas en 2 minutes")
story += steps([
    f"Ouvrez le Bloc-notes et tapez {code(';bjr')} : « Bonjour, » apparaît.",
    f"Tapez {code(';date')} : la date du jour s'affiche.",
    f"Appuyez sur {kbd('Ctrl')}+{kbd('Alt')}+{kbd('F')} : la fenêtre Frappe Express passe au premier plan.",
    "Cliquez sur <b>Nouveau texte</b> (sous la liste), saisissez une abréviation (ex. <i>sign</i>) et votre signature, puis cliquez sur <b>Enregistrer</b>.",
    f"Revenez dans le Bloc-notes et tapez {code(';sign')} : votre signature est insérée.",
])
story.append(box("Fermer la fenêtre (croix) ne quitte pas Frappe Express : il reste actif près de l'horloge. "
                 "Pour l'arrêter vraiment : clic droit sur son icône, puis <b>Quitter</b>.", "tip"))

# 4. Abréviations
story += chapter(4, "Les abréviations",
    "Une abréviation est remplacée <b>dès que son dernier caractère est tapé</b> : inutile d'appuyer sur Espace ou Entrée.")
story += bullets([
    f"Majuscules et minuscules sont équivalentes : {code(';BJR')} et {code(';bjr')} donnent le même texte.",
    f"Le <b>préfixe</b> (par défaut {code(';')}) évite les remplacements involontaires. Vous pouvez le changer dans les paramètres (ex. {code('//')}).",
    f"Les flèches, la souris, {kbd('Entrée')}, {kbd('Tab')} et {kbd('Échap')} annulent une abréviation en cours de frappe ; {kbd('Retour arrière')} corrige normalement.",
])
story.append(box(f"Si une abréviation en commence une autre ({code(';rdv')} et {code(';rdvtel')}), la plus courte se déclenche toujours en premier. "
                 "Frappe Express vous prévient au moment de l'enregistrement.", "warn"))
story.append(box("Préférez des abréviations sans accent. Les textes, eux, peuvent contenir tous les accents et plusieurs lignes.", "tip"))

# 5. Fenêtre principale
story += chapter(5, "La fenêtre de gestion")
story.append(img(os.path.join(HERE, "fenetre_hd.png"), 166, "La fenêtre principale, telle qu'elle s'affiche sous Windows 10/11, et ses sept zones."))
story += table(["Zone", "Rôle"], [
    ["① Mes textes", f"Liste <b>numérotée</b>, triable par abréviation, libellé ou usages (clic sur l'en-tête), avec des lignes alternées pour la lisibilité. Le champ <i>Rechercher</i> filtre la liste ({kbd('Échap')} l'efface). La colonne <b>Usages</b> compte les insertions."],
    ["② Créer", f"<b>Nouveau texte</b> ({kbd('Ctrl')}+{kbd('N')}) et <font color='#6A3D9A'><b>Nouvelle valeur secrète</b></font> (violet, {kbd('Ctrl')}+{kbd('Maj')}+{kbd('N')}) : saisie masquée directe."],
    ["③ Détail du texte", "Abréviation (1 à 30 caractères, sans espace, unique), libellé facultatif, texte à insérer (plusieurs lignes possibles) et image facultative."],
    ["④ Police du texte", "Police et taille propres à ce texte ; <b>Par défaut</b> revient à la police du collage enrichi (réglage général)."],
    ["⑤ Mise en forme", "Gras, italique, souligné, barré, taille, couleur, surlignage, marques ¶, « Sans mise en forme » (voir le chapitre dédié). Une infobulle décrit chaque bouton."],
    ["⑥ Boutons", f"<font color='#2E7D32'><b>Enregistrer</b></font> (vert, actif seulement s'il y a des modifications) ; <b>Dupliquer</b> ({kbd('Ctrl')}+{kbd('D')}) ; <font color='#E67E22'><b>Supprimer</b></font> (orange, avec confirmation)."],
    ["⑦ Paramètres", f"Ouvre la fenêtre des réglages ({kbd('Ctrl')}+{kbd('P')}) : préfixe, seuil de collage, raccourcis, thème, police du collage enrichi, démarrage avec Windows."],
], [38, 128])
story.append(P("La fenêtre se <b>redimensionne</b> et s'agrandit : la liste et la zone de texte profitent de la place. Sa taille, sa position et son état (agrandie ou non) sont mémorisés."))
story.append(box("<b>Entrée à la fin</b> : cochez cette case (à côté de « Texte à insérer ») pour que Frappe Express appuie sur Entrée juste après l'insertion — "
                 "pratique pour valider un formulaire, une recherche ou une connexion. La mini-fenêtre l'indique par « [Puis touche Entrée] ».", "tip"))
story.append(box("Si vous changez de texte ou fermez la fenêtre avec des modifications non enregistrées, Frappe Express vous propose de les enregistrer.", "info"))
story.append(P("Police propre à un texte", "h2"))
story.append(P("Le bouton <b>Police</b> du détail choisit le nom et la taille de base de ce texte, indépendamment des autres. "
               "Le texte est alors signalé <b>[Police]</b> dans la liste et inséré par collage enrichi, comme un texte mis en forme. "
               "<b>Par défaut</b> revient à la <b>police du collage enrichi</b>, réglée dans les Paramètres (Calibri 11 par défaut)."))
story.append(P("Dupliquer un texte", "h2"))
story.append(P(f"<b>Dupliquer</b> ({kbd('Ctrl')}+{kbd('D')}) prépare un nouveau texte à partir de celui qui est affiché — contenu, mise en forme, police, image — "
               "avec une abréviation libre (ex. <i>rdv2</i>) à compléter, puis <b>Enregistrer</b>. Non disponible pour un mot de passe."))
story.append(KeepTogether([P("Trier la liste (version 2.2.4)", "h2")] + bullets([
    "<b>Clic sur l'en-tête « Abréviation »</b> (ou « N° ») : tri de A à Z ; nouveau clic : de Z à A.",
    "<b>Clic sur l'en-tête « Libellé »</b> : tri des libellés de A à Z, puis de Z à A. Majuscules et accents sont ignorés.",
    "Une petite flèche dans l'en-tête indique la colonne et le sens du tri ; le tri choisi est <b>mémorisé</b>.",
])))
story.append(KeepTogether([P("Compteur d'usage", "h2"),
    P("La colonne <b>Usages</b> indique combien de fois chaque texte a été inséré (par abréviation ou par la mini-fenêtre), de 0 à 9999. "
      "C'est un simple aperçu statistique : il est conservé dans un export personnel et remis à zéro dans un export partageable.")] + bullets([
    "<b>Clic sur l'en-tête « Usages »</b> : trie la liste du plus utilisé au moins utilisé ; nouveau clic : retour au tri par abréviation.",
    "<b>Clic droit sur une ligne</b> : remettre à zéro le compteur de ce texte, ou tous les compteurs.",
    "<b>Fichier › Remettre à zéro tous les compteurs d'usage</b> : remise à zéro générale, avec confirmation.",
    "La barre d'état affiche le total des insertions.",
])))

# Images
story += chapter(0, "Les images (texte + image)",
    "Une abréviation peut insérer une <b>image</b> — logo de service, pictogramme, schéma, QR code… — seule ou accompagnée d'un texte, en un seul geste.")
story.append(img(os.path.join(HERE, "images.png"), 150, "La même abréviation dans deux applications : chacune garde ce qu'elle sait afficher."))
story.append(P("Ajouter une image", "h2"))
story += bullets([
    "Dans le détail du texte, zone <b>Image</b> : <b>Choisir…</b> (fichier PNG, JPG, BMP ou GIF) ou <b>Coller l'image</b> (capture d'écran " + kbd("Win") + "+" + kbd("Maj") + "+" + kbd("S") + ", image copiée, ou fichier image copié dans l'Explorateur).",
    "<b>Position</b> : l'image est placée avant ou après le texte. Le texte est facultatif : une abréviation peut n'insérer qu'une image.",
    "<b>Largeur max</b> : l'image est réduite à cette largeur (400 px par défaut) pour ne pas envahir un message.",
    "Une vignette montre l'image ; la mention <b>[Image]</b> la signale dans les listes.",
    "<b>Aperçu fidèle</b> : l'image s'affiche aussi dans la zone <b>Texte à insérer</b>, à l'endroit où elle sera insérée — en haut si elle est placée avant le texte, juste après la dernière ligne si elle est placée après. Elle est réduite si nécessaire ; ce n'est qu'un aperçu, elle ne fait pas partie du texte modifiable.",
])
story.append(P("Comment l'image est insérée", "h2"))
story.append(P("Frappe Express dépose en une seule fois dans le presse-papiers plusieurs versions du même contenu — texte mis en forme avec image, image seule, texte brut — puis colle. "
               "<b>C'est l'application réceptrice qui choisit</b> la version la plus riche qu'elle sait afficher. Votre presse-papiers est ensuite restauré."))
story += table(["Résultat", "Applications"], [
    ["<font color='#2E7D32'><b>Texte et image</b></font>", "Outlook, Word, WordPad, LibreOffice, Teams, messageries web (Outlook web, Gmail…), éditeurs riches."],
    ["<font color='#E67E22'><b>Texte seul</b></font>", "Bloc-notes, consoles, champs de saisie simples (identifiant, recherche…), de nombreux logiciels métier."],
], [40, 126])
story.append(box("<b>Si l'image n'apparaît pas, Frappe Express fonctionne normalement</b> : c'est l'application réceptrice qui ne sait pas afficher d'image à cet endroit. "
                 "Elle reçoit alors uniquement le texte. Pour un élément composé d'une image seule, rien n'est inséré dans ce type d'application.", "warn"))
story.append(box("Le texte accompagnant une image est inséré dans la <b>police du texte</b>, à défaut la <b>police du collage enrichi</b> (Calibri 11 par défaut), avec sa mise en forme éventuelle. "
                 "Les images sont enregistrées chiffrées et incluses dans les exports ; un mot de passe ne peut pas comporter d'image.", "tip"))
story.append(box("Évitez d'enregistrer une signature manuscrite scannée ou un cachet officiel : toute personne utilisant votre session ouverte pourrait les insérer.", "info"))

# Mise en forme du texte
story += chapter(0, "La mise en forme du texte",
    "Comme dans un traitement de texte, vous pouvez mettre en forme tout ou partie d'un texte : sélectionnez des mots dans la zone "
    "<b>Texte à insérer</b>, puis utilisez la barre située juste au-dessus.")
story.append(img(AIDE + "miseenforme.png", 150, "La mise en forme est conservée si l'application l'accepte ; sinon le texte est inséré en brut, en entier."))
story += table(["Bouton", "Effet"], [
    ["<b>G</b>", f"Gras ({kbd('Ctrl')}+{kbd('G')})"],
    ["<i>I</i>", f"Italique ({kbd('Ctrl')}+{kbd('I')})"],
    ["<u>S</u>", f"Souligné ({kbd('Ctrl')}+{kbd('U')})"],
    ["<strike>ab</strike>", "Barré"],
    ["11", "Taille du texte, de 8 à 36 points"],
    ["Couleur", "Couleur du texte : 8 couleurs prêtes à l'emploi, « Automatique » ou « Autres couleurs… »"],
    ["Surlignage", "Fond coloré : jaune, vert, bleu clair, rose, gris, « Aucun surlignage » ou « Autres couleurs… »"],
    ["¶", f"Affiche ou masque les <b>marques de mise en page</b> ({kbd('Ctrl')}+{kbd('Maj')}+{kbd('8')}) : ¶ fin de paragraphe, · espace, → tabulation. Jamais insérées."],
    ["◐", "Thème sombre uniquement : zone de texte sombre ou claire (claire par défaut, pour voir les couleurs telles qu'elles seront insérées)"],
    ["Sans mise en forme", "Retire toute mise en forme de la sélection, ou de tout le texte si rien n'est sélectionné"],
], [40, 126])
story += bullets([
    "La mention <b>[Mis en forme]</b> signale ces textes dans la liste et dans la mini-fenêtre.",
    "Police et taille de base : la police du texte (bouton <b>Police</b>), à défaut le paramètre <b>Police du collage enrichi</b> (Calibri 11 par défaut). Choisissez celle de vos documents.",
    "<b>Clic droit</b> dans la zone de texte : Annuler, Couper, Copier, Coller avec la mise en forme, Coller en texte brut, Supprimer, Sans mise en forme, Tout sélectionner, Afficher les marques.",
    f"Variables : mettez une variable entière ({code('{date}')}…) dans un même style ; elle prend la mise en forme de ses accolades.",
    "Un mot de passe n'a jamais de mise en forme.",
])
story.append(P("Copier-coller un texte déjà mis en forme", "h2"))
story.append(P(f"Copiez un passage dans Word, Outlook, WordPad, LibreOffice, un navigateur ou Teams, puis collez-le ({kbd('Ctrl')}+{kbd('V')}) dans la zone <b>Texte à insérer</b> : sa mise en forme est conservée."))
story += bullets([
    "<b>Conservés</b> : gras, italique, souligné, barré, taille, couleur du texte, surlignage.",
    "<b>Adaptés</b> : la police devient la police de base du texte ; les listes deviennent « • » ou « 1. » ; les cellules de tableau sont séparées par une tabulation.",
    "<b>Ignorés</b> : images (utilisez la zone <b>Image</b>), alignements, retraits et mise en page.",
    f"{kbd('Ctrl')}+{kbd('Maj')}+{kbd('V')} : coller en texte brut.",
])
story.append(P("Comment le texte mis en forme est inséré", "h2"))
story.append(P("Un texte mis en forme, ou doté de sa propre police, est toujours inséré par <b>collage enrichi en un seul geste</b>, quel que soit le seuil de collage : Frappe Express dépose "
               "le texte mis en forme (RTF et HTML) et sa version brute dans le presse-papiers, colle, puis restaure votre presse-papiers. "
               "Un texte sans mise en forme est inséré exactement comme avant."))
story += table(["Résultat", "Applications"], [
    ["<font color='#2E7D32'><b>Mise en forme conservée</b></font>", "Outlook, Word, WordPad, LibreOffice, Teams, messageries web (Outlook web, Gmail…), éditeurs riches."],
    ["<font color='#E67E22'><b>Texte brut</b></font>", "Bloc-notes, consoles, champs de saisie simples, de nombreux logiciels métier."],
], [40, 126])
story.append(box("<b>Si la mise en forme n'apparaît pas, Frappe Express fonctionne normalement</b> : l'application réceptrice n'accepte que du texte brut à cet endroit. "
                 "Le texte est alors inséré <b>en entier</b>, simplement sans mise en forme — exactement comme pour les images.", "warn"))
story.append(box("Les couleurs de surlignage proposées sont celles de Word et d'Outlook : elles s'affichent à l'identique. "
                 "Une couleur choisie par « Autres couleurs… » peut être remplacée par la plus proche dans certains logiciels.", "tip"))

# 6. Mots de passe
story += chapter(6, "Les valeurs secrètes (mots de passe, codes…)",
    "Une <b>valeur secrète</b> est un texte confidentiel (mot de passe, code PIN, clé…) qui n'est jamais affiché. Cliquez sur le bouton violet <b>« Nouvelle valeur secrète »</b> sous la liste (" + kbd("Ctrl") + "+" + kbd("Maj") + "+" + kbd("N") + "), ou cochez <b>« Valeur secrète (masquée) »</b> pendant la création d'un texte : "
    "la valeur se saisit deux fois, dans des champs masqués. Dans ce chapitre, « mot de passe » désigne une valeur secrète.")
story.append(img(AIDE + "motdepasse.png", 150, "Un mot de passe n'apparaît que sous forme de 8 points, quelle que soit sa longueur."))
story += bullets([
    "Après enregistrement, sa valeur n'est <b>plus jamais affichée</b> : ni dans la liste, ni dans l'éditeur, ni dans la mini-fenêtre.",
    "Il reste utilisable normalement, par son abréviation ou par la mini-fenêtre.",
    "Il est toujours inséré <b>par frappe simulée</b>, jamais via le presse-papiers : il n'apparaît donc pas dans l'historique Win+V.",
    "Cochez <b>Entrée à la fin</b> à la création pour valider la connexion automatiquement après la saisie ; ce réglage n'est plus modifiable ensuite.",
    "Il est exclu de la recherche ; les variables (<i>{date}</i>…) n'y sont pas interprétées ; il n'a jamais de mise en forme, de police propre ni d'image, et ne peut pas être dupliqué.",
])
story.append(P("Abréviation masquée : le secret parfait (version 2.2.4)", "h2"))
story.append(P("À la création d'une valeur secrète, cochez <b>« Masquer aussi l'abréviation »</b>. L'abréviation se saisit alors en points et, une fois la valeur enregistrée, "
               "elle n'est <b>plus jamais affichée</b> : ni dans la liste (●●●●●●), ni dans l'éditeur, la mini-fenêtre, les messages ou le journal. "
               "Seul le <b>libellé</b>, obligatoire dans ce cas, reste visible pour mémoire."))
story += bullets([
    "Vous devez <b>retenir l'abréviation</b> : c'est elle que vous tapez, de mémoire, dans le champ mot de passe. Personne ne peut la retrouver en regardant votre écran.",
    "La recherche et la mini-fenêtre ignorent une abréviation masquée (elles ne doivent rien laisser deviner) : on retrouve la valeur par son libellé.",
    "Ces valeurs sont rangées en fin de liste, par libellé, quel que soit le tri choisi.",
])
story.append(box("Abréviation oubliée ? Elle ne peut pas être retrouvée : <b>Supprimer</b> la valeur secrète, puis la recréer.", "warn"))
story.append(P("Uniquement dans un champ « mot de passe » (version 2.0)", "h2"))
story.append(P("Un mot de passe n'est inséré que si le curseur se trouve dans un <b>champ « mot de passe »</b>, c'est-à-dire un champ dont le contenu est masqué à l'écran. "
               "Ailleurs (Bloc-notes, messagerie, traitement de texte…), <b>rien n'est inséré</b> : l'abréviation tapée est effacée et une notification l'indique. "
               "Il est ainsi impossible de faire apparaître un mot de passe en clair en tapant simplement son abréviation dans un éditeur de texte."))
story.append(img(AIDE + "motdepasse_champ.png", 150, "Même abréviation, deux résultats : insérée dans le champ masqué, refusée dans le Bloc-notes."))
story += bullets([
    "Champs reconnus : champs mot de passe des applications Windows classiques, des navigateurs (Edge, Chrome, Firefox…), des applications WPF et modernes. Un champ doté d'un bouton « afficher le mot de passe » reste un champ mot de passe.",
    "Le contrôle s'applique aussi à la mini-fenêtre « Choisir un texte ».",
    "En cas de doute (application qui ne renseigne pas la nature de ses champs, délai dépassé), le mot de passe n'est pas inséré : la sécurité prime.",
])
story.append(P("Comment le champ est reconnu", "h2"))
story += table(["Type d'application", "Critère utilisé"], [
    ["Applications Windows classiques (zones d'édition Win32, WinForms, Delphi…)", "Indicateur « mot de passe » du champ (style <b>ES_PASSWORD</b>) ou caractère de masquage. Réponse immédiate et sûre."],
    ["Navigateurs (Chrome, Edge, Firefox), Teams, applications Electron, WPF, applications modernes", "Propriété <b>IsPassword</b> publiée par l'application pour l'accessibilité (<b>UI Automation</b>). Chrome et Edge préparent ces informations à la demande : la question est posée jusqu'à 4 fois (moins d'une seconde) avant de conclure."],
    ["Consoles, bureau à distance, Citrix, Java sans passerelle d'accessibilité", "Aucune information disponible : refus, sauf mot de passe créé avec « Utilisable aussi hors d'un champ mot de passe »."],
], [62, 104])
story.append(P("Vérifier un champ : analyse en direct", "h2"))
story.append(P("<b>Outils › Analyse en direct du champ actif</b> (ou clic droit sur l'icône) : une petite fenêtre reste affichée dans un coin de l'écran, sans jamais prendre le focus. "
               "Cliquez dans n'importe quel champ : elle indique aussitôt, en vert ou en rouge et en mots simples, si une valeur secrète y serait insérée, dans quelle application et quel type de champ vous êtes, avec un conseil adapté. "
               "<b>Afficher les détails techniques</b> montre ce que Windows rapporte exactement (utile pour le support)."))
story.append(img(os.path.join(HERE, "analyse_direct_hd.png"), 166, "Analyse en direct : champ mot de passe d'un navigateur (autorisé) et message Outlook (refusé)."))
story.append(box("Un doute sur un champ ? <b>Outils › Diagnostiquer le champ actif</b> (ou clic droit sur l'icône) : vous avez 5 secondes pour cliquer dans le champ ; "
                 "Frappe Express affiche ce que Windows en rapporte et s'il y insérerait un mot de passe. Chaque contrôle est aussi décrit dans le journal, jamais la valeur du mot de passe.", "tip"))
story.append(box("Pour un mot de passe destiné à une <b>console</b> (invite « Password: »), au <b>bureau à distance</b>, à <b>Citrix</b> ou à une application Java, "
                 "cochez à sa création <b>« Utilisable aussi hors d'un champ mot de passe »</b>. Ce choix, comme le mot de passe, n'est plus modifiable ensuite.", "tip"))
story.append(box("Un mot de passe enregistré ne peut être ni consulté ni modifié. En cas de doute ou de changement : "
                 "<b>Supprimer</b>, puis le recréer.", "warn"))

# 7. Mini-fenêtre
story += chapter(7, "La mini-fenêtre « Choisir un texte »",
    f"Pratique quand vous avez oublié une abréviation ou pour les textes rarement utilisés. "
    f"Appuyez sur {kbd('Ctrl')}+{kbd('Alt')}+{kbd('Espace')} : une petite fenêtre s'ouvre sous le curseur.")
story.append(img(AIDE + "minifenetre.png", 140, "Tapez quelques lettres pour filtrer, puis Entrée pour insérer."))
story += bullets([
    "La recherche porte sur l'abréviation, le libellé et le contenu (sauf celui des mots de passe). À pertinence égale, les textes les plus utilisés apparaissent en premier.",
    f"{kbd('↑')} {kbd('↓')} pour choisir, {kbd('Entrée')} ou double-clic pour insérer, {kbd('Échap')} pour fermer.",
    "Le texte est inséré dans l'application d'origine, à l'endroit du curseur.",
])

# 8. Variables
story += chapter(8, "Les variables", "Ces mots-clés, placés dans un texte, sont remplacés au moment de l'insertion :")
story += table(["Variable", "Remplacée par", "Exemple"], [
    [code("{date}"), "Date du jour", "02/11/2026"],
    [code("{heure}"), "Heure actuelle", "14:35"],
    [code("{utilisateur}"), "Identifiant Windows de la session", "jdupont"],
    [code("{presse-papiers}"), "Texte contenu dans le presse-papiers", "—"],
], [45, 80, 41])
story.append(box(f"Exemple de texte : {code('Vu le {date} à {heure}.')}", "tip"))

# 9. Paramètres
story += chapter(9, "Les paramètres",
    f"Les réglages ont leur propre fenêtre : bouton <b>Paramètres…</b> en haut à droite de la fenêtre principale, menu <b>Outils › Paramètres</b> ({kbd('Ctrl')}+{kbd('P')}) "
    "ou menu de l'icône près de l'horloge.")
story.append(img(os.path.join(HERE, "parametres_hd.png"), 120, "La fenêtre Paramètres."))
story += table(["Paramètre", "Description", "Défaut"], [
    ["Préfixe des abréviations", "1 à 5 caractères sans espace, tapés avant chaque abréviation. Affiché en grand, avec son nom en toutes lettres et un exemple.", code(";")],
    ["Coller au-delà de N caractères", "Les textes courts sont frappés (fonctionne partout) ; les longs sont collés, plus rapidement, puis votre presse-papiers est restauré. 0 = toujours frapper.", "300"],
    ["Afficher Frappe Express", "Raccourci global qui met la fenêtre au premier plan (ou la masque).", "Ctrl+Alt+F"],
    ["Choisir un texte", "Raccourci global de la mini-fenêtre.", "Ctrl+Alt+Espace"],
    ["Thème", "« Comme Windows » (suit le mode clair ou sombre de Windows), « Clair » ou « Sombre ». S'applique immédiatement.", "Comme Windows"],
    ["Police du collage enrichi", "Police et taille de base des textes mis en forme et des textes accompagnés d'une image, quand ils n'ont pas leur propre police. S'applique immédiatement.", "Calibri, 11 pt"],
    ["Expansion automatique", "Met en pause ou réactive les abréviations.", "activée"],
    ["Démarrer avec Windows", "Lancement discret à l'ouverture de session.", "selon l'installation"],
], [44, 92, 30])
story.append(box("Pour changer un raccourci : cliquez dans la zone, puis appuyez sur la combinaison voulue (avec Ctrl ou Alt, ou une touche F1 à F24). "
                 "Le bouton <b>Effacer</b> (ou Retour arrière) vide la zone et désactive le raccourci. Préfixe, seuil et raccourcis se valident avec <b>OK</b> ou <b>Appliquer</b> ; "
                 "<b>Annuler</b> abandonne la saisie.", "tip"))

# Thème
story += chapter(0, "Thème clair ou sombre",
    "Frappe Express s'affiche en clair ou en sombre : fenêtre principale, Paramètres, mini-fenêtre, aide, menus, barre de titre et barres de défilement.")
story.append(img(os.path.join(HERE, "fenetre_sombre_hd.png"), 166, "La fenêtre principale en thème sombre ; la zone de texte reste en « page claire » par défaut."))
story += bullets([
    "<b>Affichage</b> (menu) ou <b>Paramètres › Apparence › Thème</b> : « Comme Windows » (par défaut), « Clair » ou « Sombre ».",
    "« Comme Windows » suit le réglage <i>Paramètres Windows › Personnalisation › Couleurs › Mode d'application par défaut</i>, y compris quand il change en cours de journée.",
    "En thème sombre, la zone <b>Texte à insérer</b> reste claire par défaut : couleurs et surlignage s'y voient tels qu'ils seront insérés, presque toujours sur fond blanc. "
    "Le bouton <b>◐</b> (ou Affichage › Zone de texte sombre) l'assombrit ; le texte sans couleur s'affiche alors en clair, et il est toujours inséré et copié avec la couleur automatique.",
])
story.append(box("Les boîtes de message, les sélecteurs de couleur et de police et les fenêtres Ouvrir / Enregistrer sont fournis par Windows et gardent leur apparence. "
                 "Le thème sombre nécessite Windows 10 version 1809 ou ultérieure : sur une version antérieure (ex. Windows 10 Entreprise 2016 LTSB), l'interface reste claire.", "info"))

# 10. Zone de notification
story += chapter(10, "Zone de notification et démarrage avec Windows",
    "Frappe Express se place près de l'horloge. Un <b>clic</b> sur son icône ouvre la fenêtre ; un <b>clic droit</b> affiche le menu rapide.")
story.append(img(AIDE + "notification.png", 140, "Icône et menu rapide de la zone de notification."))
story += bullets([
    "<b>Expansion automatique</b> : pause ou reprise des abréviations.",
    "<b>Démarrer avec Windows</b> : modifiable par chaque utilisateur, même après une installation pour tous.",
    "<b>Réactiver la détection clavier</b> : à utiliser si les abréviations ne répondent plus (voir Dépannage).",
])
story.append(box("Pourquoi pas un « service Windows » ? Les services s'exécutent dans une session isolée, sans accès au clavier "
                 "ni aux fenêtres de l'utilisateur. Frappe Express fonctionne donc comme résident de votre session.", "info"))

# 11. Sécurité et chiffrement
story += chapter(11, "Sécurité et chiffrement",
    "Textes, mots de passe, images, compteurs et paramètres sont enregistrés <b>chiffrés</b> dans "
    f"{code('%APPDATA%\\FrappeExpress\\config.dat')}. Rien n'est jamais écrit en clair sur le disque, et Frappe Express ne communique "
    "avec aucun serveur : vos données ne quittent pas votre poste, sauf si vous les exportez vous-même.")
story.append(img(AIDE + "securite.png", 150, "La clé de chiffrement est calculée à partir de votre compte Windows : elle n'est jamais stockée."))
story.append(P("Comment le chiffrement est constitué", "h2"))
story += table(["Élément", "Rôle"], [
    ["<b>AES-256-GCM</b>", "Chiffrement à clé de 256 bits, la référence actuelle (banques, HTTPS, VPN). Il est <b>authentifié</b> : la moindre modification du fichier, même d'un octet, est détectée et le fichier est refusé."],
    ["<b>Clé propre au compte</b>", "Dérivée par <b>HKDF-SHA256</b> d'un secret interne au programme et de l'<b>identifiant de sécurité (SID)</b> de votre compte de session — en entreprise, votre compte Active Directory."],
    ["<b>Nonce aléatoire</b>", "96 bits tirés au hasard à chaque enregistrement : deux enregistrements du même contenu produisent deux fichiers différents."],
    ["<b>En-tête authentifié</b>", "Empreinte non réversible du compte propriétaire : un fichier d'un autre compte est reconnu immédiatement."],
], [40, 126])
story.append(P("Une clé par compte, pas par poste", "h2"))
story.append(P("La clé n'est pas tirée au hasard lors de l'installation : elle est <b>recalculée à chaque démarrage</b> à partir de votre compte. Conséquences :"))
story += bullets([
    "Le <b>même compte Active Directory</b> sur un autre PC du domaine obtient la même clé : votre configuration et vos exports personnels y sont lisibles.",
    "Un <b>autre compte</b>, sur le même PC ou ailleurs, obtient une autre clé : vos fichiers lui sont illisibles.",
    "Aucune clé n'est enregistrée sur le disque : rien à sauvegarder ni à perdre ; désinstaller ou réinstaller Frappe Express ne change rien.",
])
story.append(box("<b>Compte local</b> (PC hors domaine) : son identifiant est propre à ce PC. Un export personnel n'y est lisible que sur ce même PC ; "
                 "pour changer de poste, utilisez un export partageable (sans les mots de passe).", "warn"))
story.append(P("Ce que le chiffrement protège… et ses limites", "h2"))
story += bullets([
    "Il protège contre la lecture du fichier copié par un tiers, par un autre compte du poste, depuis une sauvegarde ou une clé USB égarée, et contre toute altération.",
    f"Il ne protège pas une session laissée ouverte : toute personne devant votre poste déverrouillé peut insérer vos textes. Verrouillez votre session ({kbd('Win')}+{kbd('L')}).",
    "Depuis la version 2.0, un mot de passe n'est inséré que dans un champ « mot de passe » masqué : une personne devant votre poste ne peut pas l'afficher en tapant son abréviation dans un éditeur de texte.",
])
story.append(box("Par transparence : le secret interne étant intégré au programme, une personne disposant à la fois de votre fichier, de l'identifiant de votre compte "
                 "et de compétences en analyse de logiciels pourrait en théorie le déchiffrer. Pour des comptes à privilèges, un coffre-fort de mots de passe d'entreprise reste préférable.", "info"))
story.append(P("Fichiers particuliers", "h2"))
story += bullets([
    f"Fichier d'un autre compte trouvé au démarrage (profil copié) : mis de côté sous {code('config.dat.autre-compte')}, jamais écrasé ; une configuration neuve est créée.",
    "Fichiers des versions 1.1 à 1.3 (clé commune à toutes les installations) : convertis automatiquement au chiffrement par compte au premier démarrage de la 1.4.",
    f"Fichier abîmé : conservé sous {code('config.dat.corrompu')} ; la configuration par défaut est rétablie.",
])

# Import / export
story += chapter(0, "Import, export et changement de PC",
    "Menu <b>Fichier › Exporter les textes</b> : Frappe Express propose deux types d'export, tous deux chiffrés en AES-256-GCM (fichier <b>.fxe</b>).")
story += table(["Type d'export", "Lisible par", "Contenu", "Usage"], [
    ["<b>Personnel</b>", "Votre compte Windows uniquement, sur tout PC du domaine", "Mots de passe inclus si vous le souhaitez ; compteurs conservés", "Changer de PC, sauvegarde"],
    ["<b>Partageable</b>", "Tout utilisateur de Frappe Express", "Jamais de mot de passe ; compteurs remis à zéro", "Diffuser une bibliothèque de textes à des collègues"],
], [28, 48, 50, 40])
story.append(P("Changer de PC", "h2"))
story += steps([
    "Sur l'ancien PC : <b>Fichier › Exporter les textes › Export personnel</b> (mots de passe compris si besoin).",
    "Copiez le fichier .fxe (clé USB, dossier réseau personnel, OneDrive…).",
    "Sur le nouveau PC, ouvrez une session avec <b>le même compte</b>, installez Frappe Express, puis <b>Fichier › Importer des textes</b>.",
])
story.append(box("Un export personnel ouvert avec un autre compte est refusé, avec un message indiquant le compte connecté : "
                 "le fichier n'est pas abîmé, il est simplement réservé à son propriétaire.", "warn"))
story.append(P("Importer", "h2"))
story.append(P(f"<b>Fichier › Importer des textes</b> ajoute les textes d'un fichier {code('.fxe')} (personnel ou partageable) ou d'un ancien export {code('.json')} de la 1.0. "
               "Le nombre de textes trouvés est affiché avant confirmation ; un texte de même abréviation est remplacé."))
story += bullets([
    "La police propre de chaque texte, sa mise en forme et son image font partie de l'export.",
    "Un export de la version 2.0 reste importable par la 1.4 : les réglages propres à la 2.0 y sont simplement ignorés.",
])

# 12. Raccourcis clavier
story += chapter(12, "Raccourcis clavier")
story += table(["Touches", "Action", "Où"], [
    [f"{kbd('Ctrl')}+{kbd('Alt')}+{kbd('F')}", "Afficher ou masquer Frappe Express", "Partout"],
    [f"{kbd('Ctrl')}+{kbd('Alt')}+{kbd('Espace')}", "Choisir un texte (mini-fenêtre)", "Partout"],
    [kbd("F1"), "Aide intégrée illustrée", "Fenêtre principale"],
    [f"{kbd('Ctrl')}+{kbd('N')}", "Nouveau texte", "Fenêtre principale"],
    [f"{kbd('Ctrl')}+{kbd('Maj')}+{kbd('N')}", "Nouvelle valeur secrète", "Fenêtre principale"],
    [f"{kbd('Ctrl')}+{kbd('S')}", "Enregistrer le texte", "Fenêtre principale"],
    [f"{kbd('Ctrl')}+{kbd('D')}", "Dupliquer le texte affiché", "Fenêtre principale"],
    [f"{kbd('Ctrl')}+{kbd('P')}", "Ouvrir les Paramètres", "Fenêtre principale"],
    [f"{kbd('Ctrl')}+{kbd('F')}", "Rechercher dans la liste", "Fenêtre principale"],
    [f"{kbd('Ctrl')}+{kbd('G')} / {kbd('I')} / {kbd('U')}", "Gras / italique / souligné", "Zone de texte"],
    [f"{kbd('Ctrl')}+{kbd('Maj')}+{kbd('V')}", "Coller en texte brut", "Zone de texte"],
    [f"{kbd('Ctrl')}+{kbd('Maj')}+{kbd('8')}", "Afficher / masquer les marques ¶", "Zone de texte"],
    [kbd("Suppr"), "Supprimer le texte sélectionné", "Liste des textes"],
    ["Clic droit", "Remettre à zéro un compteur d'usage", "Liste des textes"],
    [kbd("Échap"), "Effacer la recherche ; sinon masquer la fenêtre / fermer la mini-fenêtre", "—"],
], [52, 74, 40])

# 13. Dépannage
story += chapter(13, "Dépannage et limites")
story += table(["Symptôme", "Solution"], [
    ["Rien ne se passe en tapant une abréviation", "Vérifiez que la barre d'état indique <b>● Actif</b> et que le préfixe correspond. Essayez dans le Bloc-notes."],
    ["Les abréviations ne répondent plus alors que l'outil est lancé", "Windows a pu couper la détection clavier (PC très chargé, sortie de veille). Frappe Express la rétablit seul en 1 à 2 secondes ; sinon : menu <b>Outils</b> ou clic droit sur l'icône › <b>Réactiver la détection clavier</b>."],
    ["Un raccourci ne répond pas", "Il est sans doute utilisé par une autre application : choisissez-en un autre dans les Paramètres."],
    ["« Mot de passe non inséré »", "Le curseur n'était pas dans un champ « mot de passe » masqué : cliquez dans le bon champ et recommencez. <b>Outils › Diagnostiquer le champ actif</b> montre ce que Windows rapporte sur ce champ. Console, bureau à distance, Citrix, Java : recréez le mot de passe avec « Utilisable aussi hors d'un champ mot de passe »."],
    ["Le thème sombre ne s'applique pas", "Windows 10 version 1809 ou ultérieure est nécessaire ; sur une version plus ancienne, l'interface reste claire."],
    ["Des caractères manquent dans une application lente", "Baissez le seuil de collage (par exemple 50)."],
    ["L'image d'un texte n'apparaît pas", "L'application réceptrice n'accepte que du texte à cet endroit : ce n'est pas une panne (voir le chapitre « Les images »)."],
    ["La mise en forme (gras, couleurs…) n'apparaît pas", "Même cause : l'application n'accepte que du texte brut ; le texte est inséré en entier (voir « La mise en forme du texte »)."],
    ["Import refusé : « export personnel d'un autre compte »", "Ouvrez la session du compte qui a fait l'export, ou demandez un export partageable."],
    ["Rien n'est inséré dans une application « administrateur »", "Windows interdit à un programme standard d'écrire dans une fenêtre lancée en administrateur."],
    ["L'icône a disparu", "Relancez Frappe Express depuis le menu Démarrer : l'instance existante s'affiche."],
], [56, 110])
story.append(box(f"Le journal de fonctionnement se trouve dans {code('%APPDATA%\\FrappeExpress\\journal.log')} "
                 "(menu <b>Fichier › Ouvrir le dossier de configuration</b>).", "info"))

# 14. Désinstallation, licence
story += chapter(14, "Désinstallation et licence")
story.append(P("Désinstaller", "h2"))
story.append(P("Paramètres Windows › Applications › <b>Frappe Express</b> › Désinstaller. Frappe Express est fermé automatiquement. "
               f"Vos textes ({code('%APPDATA%\\FrappeExpress')}) sont conservés : supprimez ce dossier pour les effacer définitivement."))
story.append(P("Licence", "h2"))
story += bullets([
    "<b>© Nov. 2026 S.BAILLEUL</b> — <b>Distribué sous licence GNU GPL v3 ou ultérieure</b> — réalisé avec l'IA Claude Opus 5.5.",
    "Frappe Express est un <b>logiciel libre</b> : vous pouvez l'utiliser, l'étudier, le copier, le modifier et le redistribuer selon les termes de la GNU General Public License, version 3 ou (à votre choix) toute version ultérieure.",
    "Toute version redistribuée, modifiée ou non, doit rester sous cette même licence et être accompagnée de son code source.",
    "Code source et texte complet de la licence : <b>github.com/laboseb/FrappeExpress</b> (fichier LICENSE).",
    "Il est fourni <b>« en l'état », sans garantie</b> d'aucune sorte. L'auteur ne saurait être tenu responsable d'un dommage lié à son utilisation.",
    "Aucune donnée n'est collectée ni transmise : Frappe Express fonctionne entièrement hors ligne.",
])
story.append(KeepTogether([P("Historique des versions", "h2")] + table(["Version", "Principales évolutions"], [
    ["2.2.5", "Préfixe affiché en grand (Paramètres, avec son nom et un exemple ; détail d'un texte) ; en-têtes de colonnes lisibles en thème sombre."],
    ["2.2.4", "Tri de la liste A-Z / Z-A par abréviation ou libellé (clic sur l'en-tête, mémorisé) ; valeurs secrètes à abréviation masquée (secret parfait)."],
    ["2.2.3", "Frappe Express devient un logiciel libre, distribué sous licence GNU GPL v3 ou ultérieure."],
    ["2.2.2", "Valeurs secrètes : recherche approfondie du champ dans les panneaux d'extension de navigateur ; fenêtre au contenu non décrit signalée « impossible de vérifier ». Rafraîchissement du cache d'icônes à l'installation."],
    ["2.2.1", "Correctif de l'aperçu de l'image : le texte ne se décale plus et n'est plus coupé."],
    ["2.2.0", "Nouvelle identité visuelle : logo, icône, bandeaux bleu marine et beige-or, installateur et splash screen, mode d'emploi ; aperçu de l'image dans la zone de texte, avant ou après le texte."],
    ["2.1.2", "Analyse en direct redessinée et rédigée en langage courant (application, type de champ, conseil) ; détails techniques repliables."],
    ["2.1.1", "« Nouvelle valeur secrète » et case « Valeur secrète (masquée) » à la place de « Nouveau mot de passe » et « Mot de passe (texte secret) »."],
    ["2.1.0", "Bouton « Nouveau mot de passe » (violet, Ctrl+Maj+N) ; analyse en direct du champ actif ; boutons de création regroupés sous la liste."],
    ["2.0.1", "Mots de passe : détection plus fiable dans Chrome, Edge, Teams et les applications Electron ; caractère de masquage pris en compte ; diagnostic du champ actif (menu Outils) ; contrôles décrits dans le journal."],
    ["2.0.0", "Mots de passe insérés uniquement dans un champ masqué (option pour consoles et bureau à distance) ; police propre à chaque texte ; thème clair / sombre / comme Windows ; nouveau logo ; fenêtre redimensionnable et mémorisée ; fenêtre Paramètres ; Dupliquer ; infobulles ; corrections (liste qui revenait en haut, fenêtre trop haute à 150 %, insertion d'un mauvais texte pendant une modification de la liste, AltGr)."],
    ["1.4.0", "Chiffrement par compte Windows (clé dérivée du SID, lisible sur tout PC du domaine) ; exports personnel ou partageable ; mise en forme du texte (gras, italique, souligné, barré, taille, couleur, surlignage) ; police du collage enrichi ; copier-coller avec mise en forme ; marques ¶ ; option « Entrée à la fin » ; fenêtre élargie."],
    ["1.3.0", "Compteur d'usage par abréviation (colonne « Usages ») : tri par usage, remise à zéro d'un compteur ou de tous."],
    ["1.2.0", "Images : une abréviation peut insérer une image, seule ou avec un texte, par collage enrichi en un seul geste ; import depuis un fichier ou le presse-papiers ; stockage chiffré."],
    ["1.1.2", "Rétablissement automatique de la détection clavier si Windows la coupe ; entrée « Réactiver la détection clavier »."],
    ["1.1.1", "Démarrage avec Windows désactivable par chaque utilisateur, même après une installation pour tous."],
    ["1.1.0", "Fichiers chiffrés, mots de passe non consultables, liste numérotée, boutons colorés, raccourci « Afficher Frappe Express », aide intégrée illustrée."],
    ["1.0.0", "Première version : abréviations, mini-fenêtre, variables, import/export, démarrage avec Windows, installateur."],
], [22, 144])))

# Chaque titre de chapitre reste sur la même page que ses premiers contenus
grouped, i = [], 0
while i < len(story):
    f = story[i]
    if isinstance(f, H1):
        j = i + 1
        block = [f]
        # titre + filet + espace + jusqu'à 2 blocs de contenu
        while j < len(story) and len(block) < 5 and not isinstance(story[j], (H1, PageBreak, CondPageBreak)):
            block.append(story[j])
            j += 1
        grouped.append(KeepTogether(block))
        i = j
    else:
        grouped.append(f)
        i += 1
story = grouped

doc = Doc(OUT)
doc.multiBuild(story)
print("OK", OUT)
