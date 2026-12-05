// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Aide intégrée : fenêtre native avec sommaire, contenu mis en forme et illustrations.
//! Les illustrations PNG sont incluses dans l'exécutable et décodées par GDI+.

use std::cell::{Cell, RefCell};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreatePen, CreateSolidBrush,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect, RoundRect, SelectObject,
    SetBkMode, SetBrushOrgEx, SetStretchBltMode, SetTextColor, StretchBlt, HBITMAP, HDC, HFONT,
    PAINTSTRUCT, DT_CALCRECT, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    DT_WORDBREAK, SRCCOPY,
};
use windows_sys::Win32::Graphics::GdiPlus::{
    GdipCreateBitmapFromStream, GdipCreateHBITMAPFromBitmap, GdipDisposeImage, GdipGetImageHeight,
    GdipGetImageWidth, GdiplusStartup, GdiplusStartupInput, GpBitmap, GpImage,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows_sys::Win32::UI::Shell::SHCreateMemStream;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::theme::pal;
use crate::ui::{make_font, paint_banner};
use crate::util::{sc, wide, APP_VERSION};

const HELP_CLASS: &str = "FrappeExpressHelp";
const VIEW_CLASS: &str = "FrappeExpressHelpView";
const IDC_TOPICS: u16 = 301;
const BANNER: i32 = 56;

// Couleurs : palette du thème courant (clair ou sombre), voir theme.rs
const ORANGE: u32 = 0x00227EE6;

// ---------------------------------------------------------------- Contenu
enum B {
    /// Titre de section
    H(&'static str),
    /// Paragraphe
    P(&'static str),
    /// Élément de liste à puce
    Li(&'static str),
    /// Encadré « conseil » (bleu)
    Tip(&'static str),
    /// Encadré « attention » (orange)
    Warn(&'static str),
    /// Illustration (index dans IMAGES) + légende
    Img(usize, &'static str),
    /// Combinaison de touches + description
    Keys(&'static [&'static str], &'static str),
}

struct Topic {
    title: &'static str,
    blocks: &'static [B],
}

static IMAGES: [&[u8]; 12] = [
    include_bytes!("../res/aide/abreviation.png"),
    include_bytes!("../res/aide/fenetre.png"),
    include_bytes!("../res/aide/motdepasse.png"),
    include_bytes!("../res/aide/minifenetre.png"),
    include_bytes!("../res/aide/notification.png"),
    include_bytes!("../res/aide/parametres.png"),
    include_bytes!("../res/aide/images.png"),
    include_bytes!("../res/aide/miseenforme.png"),
    include_bytes!("../res/aide/securite.png"),
    include_bytes!("../res/aide/fenetre_sombre.png"),
    include_bytes!("../res/aide/motdepasse_champ.png"),
    include_bytes!("../res/aide/analyse_direct.png"),
];
const IMG_ABBR: usize = 0;
const IMG_WINDOW: usize = 1;
const IMG_PASSWORD: usize = 2;
const IMG_PICKER: usize = 3;
const IMG_TRAY: usize = 4;
const IMG_SETTINGS: usize = 5;
const IMG_IMAGES: usize = 6;
const IMG_FORMAT: usize = 7;
const IMG_SECURITY: usize = 8;
const IMG_DARK: usize = 9;
const IMG_PASSWORD_FIELD: usize = 10;
const IMG_LIVE: usize = 11;

static TOPICS: &[Topic] = &[
    Topic {
        title: "Bienvenue",
        blocks: &[
            B::H("Frappe Express"),
            B::P("Frappe Express insère vos textes prédéfinis (formules, signatures, adresses, consignes, mots de passe…) à l'endroit où se trouve le curseur, dans n'importe quelle application Windows : messagerie, traitement de texte, navigateur, logiciel métier…"),
            B::Img(IMG_ABBR, "Une abréviation tapée est aussitôt remplacée par son texte."),
            B::P("Trois façons de travailler :"),
            B::Li("Taper une abréviation précédée du préfixe, par exemple ;bjr : elle est remplacée instantanément."),
            B::Li("Ouvrir la mini-fenêtre « Choisir un texte » pour retrouver un texte dans une liste, sans connaître son abréviation."),
            B::Li("Afficher la fenêtre de gestion pour créer, modifier ou supprimer vos textes."),
            B::Tip("Frappe Express reste actif en arrière-plan, avec une icône dans la zone de notification près de l'horloge. Fermer sa fenêtre ne l'arrête pas."),
        ],
    },
    Topic {
        title: "Démarrage rapide",
        blocks: &[
            B::H("Démarrage rapide"),
            B::Li("1. Ouvrez le Bloc-notes et tapez ;bjr : « Bonjour, » apparaît."),
            B::Li("2. Tapez ;date : la date du jour s'affiche."),
            B::Li("3. Appuyez sur Ctrl+Alt+F : la fenêtre Frappe Express passe au premier plan."),
            B::Li("4. Cliquez sur « Nouveau texte » (sous la liste), saisissez une abréviation et son texte, puis cliquez sur Enregistrer."),
            B::Li("5. Essayez votre nouvelle abréviation dans n'importe quelle application."),
            B::Img(IMG_WINDOW, "La fenêtre de gestion : vos textes à gauche, le détail à droite ; le bouton Paramètres en haut à droite."),
        ],
    },
    Topic {
        title: "Les abréviations",
        blocks: &[
            B::H("Les abréviations"),
            B::P("Une abréviation est remplacée dès que son dernier caractère est tapé : inutile d'appuyer sur Espace ou Entrée."),
            B::Li("Majuscules et minuscules sont équivalentes : ;BJR et ;bjr déclenchent le même texte."),
            B::Li("Le préfixe (par défaut « ; ») évite les remplacements involontaires dans un texte normal. Il se change dans les paramètres (par exemple « // »). Dans le détail d'un texte, il s'affiche en grand, collé devant la case Abréviation."),
            B::Li("Les flèches, la souris, Entrée, Tab et Échap annulent une abréviation en cours de frappe. Retour arrière corrige normalement."),
            B::Warn("Si une abréviation en commence une autre (;rdv et ;rdvtel), la plus courte se déclenche toujours en premier. Frappe Express vous prévient lors de l'enregistrement."),
            B::Tip("Préférez des abréviations sans accent : une lettre accentuée tapée en deux temps (^ puis e) n'est pas reconnue dans une abréviation. Les textes, eux, peuvent contenir tous les accents."),
        ],
    },
    Topic {
        title: "Gérer mes textes",
        blocks: &[
            B::H("Gérer mes textes"),
            B::Img(IMG_WINDOW, "Fenêtre principale."),
            B::P("La liste « Mes textes » est numérotée, avec des lignes alternées pour faciliter la lecture. Le champ Rechercher filtre la liste ; le numéro d'un texte reste le même pendant la recherche. Échap dans le champ Rechercher efface la recherche."),
            B::H("Trier la liste (version 2.2.4)"),
            B::Li("Clic sur l'en-tête « Abréviation » (ou « N° ») : tri de A à Z ; nouveau clic : de Z à A."),
            B::Li("Clic sur l'en-tête « Libellé » : tri des libellés de A à Z ; nouveau clic : de Z à A. Les accents et majuscules sont ignorés (« Élève » se range avec « eleve »)."),
            B::Li("Une petite flèche dans l'en-tête indique la colonne et le sens du tri. Le tri choisi est conservé d'une session à l'autre."),
            B::P("La fenêtre se redimensionne et s'agrandit : la liste et la zone de texte profitent de la place. Sa taille et sa position sont mémorisées."),
            B::H("Compteur d'usage"),
            B::P("La colonne « Usages » indique combien de fois chaque texte a été inséré (abréviation ou mini-fenêtre), de 0 à 9999. C'est un simple aperçu statistique : il est conservé dans un export personnel, mais remis à zéro dans un export partageable."),
            B::Li("Clic sur l'en-tête « Usages » : trie la liste du plus utilisé au moins utilisé. Nouveau clic : retour au tri par abréviation de A à Z."),
            B::Li("Clic droit sur une ligne : remettre à zéro le compteur de ce texte, ou tous les compteurs."),
            B::Li("Menu Fichier › Remettre à zéro tous les compteurs d'usage (avec confirmation)."),
            B::Li("La barre d'état affiche le total des insertions."),
            B::Li("Nouveau texte (sous la liste) : prépare la saisie d'un nouveau texte (Ctrl+N)."),
            B::Li("Nouvelle valeur secrète (bouton violet, sous la liste) : prépare directement la saisie masquée d'une valeur secrète — mot de passe, code PIN, clé… (Ctrl+Maj+N). Voir « Valeurs secrètes »."),
            B::Li("Enregistrer (bouton vert) : enregistre le texte affiché (Ctrl+S). Il n'est actif que s'il y a des modifications à enregistrer."),
            B::Li("Dupliquer : prépare un nouveau texte à partir de celui qui est affiché (contenu, mise en forme, police, image), avec une abréviation libre à compléter (Ctrl+D). Non disponible pour un mot de passe."),
            B::Li("Supprimer (bouton orange) : supprime le texte affiché, après confirmation (touche Suppr dans la liste)."),
            B::H("Police du texte"),
            B::P("Chaque texte peut avoir sa propre police (nom et taille), choisie avec le bouton « Police » du détail. « Par défaut » revient à la police du collage enrichi, réglée dans les Paramètres (Calibri 11 par défaut). Un texte doté de sa propre police est signalé « [Police] » dans la liste et inséré par collage enrichi (voir « Mise en forme du texte »)."),
            B::H("Entrée à la fin"),
            B::P("Cochez « Entrée à la fin » (à côté de « Texte à insérer ») pour que Frappe Express appuie sur la touche Entrée juste après l'insertion : pratique pour valider un formulaire, une recherche ou une connexion (identifiant, mot de passe). La mini-fenêtre l'indique par « [Puis touche Entrée] »."),
            B::P("L'abréviation contient 1 à 30 caractères sans espace et doit être unique. Le libellé est facultatif : il décrit le texte dans les listes. Le texte peut faire plusieurs lignes."),
            B::Tip("Si vous changez de texte ou fermez la fenêtre avec des modifications non enregistrées, Frappe Express vous propose de les enregistrer."),
        ],
    },
    Topic {
        title: "Images (texte + image)",
        blocks: &[
            B::H("Associer une image à une abréviation"),
            B::P("Une abréviation peut insérer une image seule, ou un texte accompagné d'une image (logo de service, pictogramme, schéma, QR code…), en un seul geste."),
            B::Img(IMG_IMAGES, "La même abréviation dans deux applications : chacune garde ce qu'elle sait afficher."),
            B::H("Ajouter une image"),
            B::Li("Dans le détail du texte, zone « Image » : Choisir… (fichier PNG, JPG, BMP ou GIF) ou Coller l'image (capture d'écran Win+Maj+S, image copiée, ou fichier image copié dans l'Explorateur)."),
            B::Li("Position : l'image est placée avant ou après le texte. Le texte est facultatif : une abréviation peut n'insérer qu'une image."),
            B::Li("Largeur max : l'image est réduite à cette largeur (400 px par défaut) pour ne pas envahir un message. Pour l'agrandir, importez-la de nouveau avec une largeur plus grande."),
            B::Li("La vignette montre l'image ; « [Image] » la signale dans les listes."),
            B::Li("Aperçu fidèle : l'image s'affiche aussi dans la zone « Texte à insérer », à l'endroit où elle sera insérée — en haut si elle est placée avant le texte, juste après la dernière ligne si elle est placée après (elle suit le texte pendant la frappe). Elle est réduite si nécessaire pour tenir dans la zone. Ce n'est qu'un aperçu : elle ne fait pas partie du texte modifiable."),
            B::H("Comment l'image est insérée"),
            B::P("Frappe Express dépose en une fois, dans le presse-papiers, plusieurs versions du même contenu (texte mis en forme avec image, image seule, texte brut), puis colle. C'est l'application réceptrice qui choisit la version la plus riche qu'elle sait afficher. Votre presse-papiers est ensuite restauré."),
            B::Keys(&["Image affichée"], "Outlook, Word, WordPad, LibreOffice, Teams, messageries web (Outlook web, Gmail…), éditeurs riches."),
            B::Keys(&["Texte seul"], "Bloc-notes, consoles, champs de saisie simples (identifiant, recherche…), de nombreux logiciels métier."),
            B::Warn("Si l'image n'apparaît pas, Frappe Express fonctionne normalement : c'est l'application réceptrice qui ne sait pas afficher d'image à cet endroit. Elle reçoit alors uniquement le texte. Pour un élément composé d'une image seule, rien n'est inséré dans ce type d'application."),
            B::Tip("Le texte accompagnant une image est inséré dans la police du texte (bouton « Police » du détail), à défaut dans la police du collage enrichi (Calibri 11 par défaut), avec sa mise en forme éventuelle (voir « Mise en forme du texte »)."),
            B::Li("Les images sont enregistrées chiffrées avec vos textes et incluses dans les exports."),
            B::Li("Un mot de passe ne peut pas comporter d'image."),
            B::Tip("Évitez d'y enregistrer une signature manuscrite scannée ou un cachet officiel : toute personne utilisant votre session ouverte pourrait les insérer."),
        ],
    },
    Topic {
        title: "Mise en forme du texte",
        blocks: &[
            B::H("Mise en forme du texte"),
            B::P("Comme dans un traitement de texte, vous pouvez mettre en forme tout ou partie d'un texte : sélectionnez des mots dans la zone « Texte à insérer », puis utilisez la barre située juste au-dessus."),
            B::Img(IMG_FORMAT, "La mise en forme est conservée si l'application l'accepte ; sinon le texte est inséré en brut."),
            B::Keys(&["G"], "Gras (Ctrl+G)."),
            B::Keys(&["I"], "Italique (Ctrl+I)."),
            B::Keys(&["S"], "Souligné (Ctrl+U)."),
            B::Keys(&["ab"], "Barré."),
            B::Keys(&["11"], "Taille du texte, de 8 à 36 points."),
            B::Keys(&["Couleur"], "Couleur du texte : 8 couleurs prêtes à l'emploi, « Automatique » ou « Autres couleurs… »."),
            B::Keys(&["Surlignage"], "Fond coloré : jaune, vert, bleu clair, rose, gris, « Aucun surlignage » ou « Autres couleurs… »."),
            B::Keys(&["¶"], "Affiche ou masque les marques de mise en page (Ctrl+Maj+8) : ¶ fin de paragraphe, · espace, → tabulation. Elles servent seulement à l'affichage et ne sont jamais insérées."),
            B::Keys(&["◐"], "Thème sombre uniquement : zone de texte sombre ou claire. Par défaut, elle reste claire (« page claire ») pour voir les couleurs telles qu'elles seront insérées."),
            B::Keys(&["Sans mise en forme"], "Retire toute mise en forme de la sélection, ou de tout le texte si rien n'est sélectionné."),
            B::Li("Une infobulle rappelle le rôle et le raccourci de chaque bouton."),
            B::Li("« [Mis en forme] » signale ces textes dans la liste « Mes textes »."),
            B::Li("Police et taille de base : celle du texte (bouton « Police » du détail), sinon le réglage « Police du collage enrichi » des Paramètres (Calibri 11 par défaut)."),
            B::H("Copier-coller un texte déjà mis en forme"),
            B::P("Copiez un passage dans Word, Outlook, WordPad, LibreOffice, un navigateur ou Teams, puis collez-le (Ctrl+V) dans la zone « Texte à insérer » : sa mise en forme est conservée."),
            B::Li("Sont conservés : gras, italique, souligné, barré, taille, couleur du texte et surlignage."),
            B::Li("La police est remplacée par la police de base du texte ; les listes à puces ou numérotées deviennent « • » ou « 1. » ; les cellules d'un tableau sont séparées par une tabulation."),
            B::Li("Ne sont pas repris : images (utilisez la zone « Image »), alignements, retraits et mise en page."),
            B::Li("Ctrl+Maj+V : coller en texte brut (le texte prend la mise en forme du curseur)."),
            B::Li("Clic droit dans la zone de texte : Annuler, Couper, Copier, Coller avec la mise en forme, Coller en texte brut, Supprimer, Sans mise en forme, Tout sélectionner, Afficher les marques."),
            B::Li("Variables : mettez une variable entière ({date}…) dans un même style ; elle prend la mise en forme de ses accolades."),
            B::Li("Un mot de passe n'a jamais de mise en forme."),
            B::H("Comment le texte mis en forme est inséré"),
            B::P("Un texte mis en forme, ou doté de sa propre police, est toujours inséré par collage enrichi, en un seul geste, quel que soit le seuil de collage : Frappe Express dépose le texte mis en forme et sa version brute dans le presse-papiers, colle, puis restaure votre presse-papiers. L'application réceptrice garde la version la plus riche qu'elle sait afficher. Un texte sans mise en forme est inséré exactement comme avant."),
            B::Keys(&["Mise en forme conservée"], "Outlook, Word, WordPad, LibreOffice, Teams, messageries web (Outlook web, Gmail…), éditeurs riches."),
            B::Keys(&["Texte brut"], "Bloc-notes, consoles, champs de saisie simples, de nombreux logiciels métier."),
            B::Warn("Si la mise en forme n'apparaît pas, Frappe Express fonctionne normalement : l'application réceptrice n'accepte que du texte brut à cet endroit. Le texte est alors inséré en entier, simplement sans mise en forme — comme pour les images."),
            B::Tip("Les couleurs de surlignage proposées sont celles de Word et d'Outlook : elles s'affichent à l'identique. Une couleur choisie par « Autres couleurs… » peut être remplacée par la plus proche dans certains logiciels."),
        ],
    },
    Topic {
        title: "Valeurs secrètes",
        blocks: &[
            B::H("Valeurs secrètes (mots de passe, codes…)"),
            B::P("Une valeur secrète est un texte confidentiel — mot de passe, code PIN, clé de licence… — qui n'est jamais affiché. Cliquez sur le bouton violet « Nouvelle valeur secrète » sous la liste (Ctrl+Maj+N), ou cochez « Valeur secrète (masquée) » pendant la création d'un texte. Saisissez l'abréviation, puis la valeur deux fois, dans des champs masqués, et enregistrez. Dans la suite de ce sujet, « mot de passe » désigne une valeur secrète."),
            B::Img(IMG_PASSWORD, "Dans la liste, un mot de passe apparaît uniquement sous forme de 8 points."),
            B::Li("Après enregistrement, sa valeur n'est plus jamais affichée : ni dans la liste, ni dans l'éditeur, ni dans la mini-fenêtre."),
            B::Li("Il reste utilisable normalement, par son abréviation ou par la mini-fenêtre."),
            B::Li("Il est toujours inséré par frappe simulée, jamais via le presse-papiers : il n'apparaît donc pas dans l'historique Win+V."),
            B::H("Abréviation masquée : le secret parfait (version 2.2.4)"),
            B::P("À la création d'une valeur secrète, cochez « Masquer aussi l'abréviation ». L'abréviation se saisit alors en points, et, une fois la valeur enregistrée, elle n'est plus jamais affichée : ni dans la liste (●●●●●●), ni dans l'éditeur, ni dans la mini-fenêtre, les messages ou le journal. Seul le libellé, obligatoire dans ce cas, reste visible pour mémoire."),
            B::Li("Vous devez retenir l'abréviation : c'est elle que vous tapez, de mémoire, dans le champ mot de passe. Personne ne peut la retrouver en regardant votre écran."),
            B::Li("La recherche et la mini-fenêtre ne tiennent pas compte d'une abréviation masquée (elles ne doivent rien laisser deviner) : on y retrouve la valeur par son libellé."),
            B::Li("Les valeurs à abréviation masquée sont rangées en fin de liste, par libellé, quel que soit le tri choisi."),
            B::Warn("Abréviation oubliée ? Elle ne peut pas être retrouvée : supprimez la valeur secrète, puis recréez-la."),
            B::H("Uniquement dans un champ « mot de passe » (version 2.0)"),
            B::P("Un mot de passe n'est inséré que si le curseur se trouve dans un champ « mot de passe », c'est-à-dire un champ dont le contenu est masqué à l'écran (points ou astérisques). Ailleurs (Bloc-notes, messagerie, traitement de texte…), rien n'est inséré : l'abréviation tapée est effacée et une notification l'indique. Il est ainsi impossible de faire apparaître un mot de passe en clair simplement en tapant son abréviation dans un éditeur de texte."),
            B::Img(IMG_PASSWORD_FIELD, "Même abréviation, deux résultats : insérée dans le champ masqué, refusée dans le Bloc-notes."),
            B::Li("Champs reconnus : champs mot de passe des applications Windows classiques, des navigateurs (Edge, Chrome, Firefox…), des applications WPF et modernes. Un champ qui propose un bouton « afficher le mot de passe » reste un champ mot de passe."),
            B::Li("Le contrôle s'applique aussi à la mini-fenêtre « Choisir un texte »."),
            B::Li("En cas de doute (application qui ne renseigne pas la nature de ses champs, délai dépassé), le mot de passe n'est pas inséré : la sécurité prime."),
            B::H("Comment le champ est reconnu"),
            B::P("Frappe Express interroge Windows sur le champ qui a le focus clavier, de deux façons :"),
            B::Li("Champ Windows classique (zone d'édition) : il porte l'indicateur « mot de passe » (style ES_PASSWORD) ou un caractère de masquage. Réponse immédiate."),
            B::Li("Autres applications (navigateurs, Teams, applications Electron, WPF, modernes) : Frappe Express lit la propriété « IsPassword » que l'application publie pour l'accessibilité (UI Automation). Les navigateurs Chrome et Edge préparent ces informations à la demande : la question est donc posée jusqu'à 4 fois (moins d'une seconde) avant de conclure."),
            B::H("Vérifier un champ : analyse en direct"),
            B::P("Menu Outils › Analyse en direct du champ actif (ou clic droit sur l'icône) : une petite fenêtre reste affichée dans un coin de l'écran, sans jamais prendre le focus. Cliquez dans n'importe quel champ de n'importe quelle application : elle indique aussitôt, en vert ou en rouge et en mots simples, si une valeur secrète y serait insérée, dans quelle application et quel type de champ vous êtes, avec un conseil adapté. « Afficher les détails techniques » montre ce que Windows rapporte exactement (utile pour le support). Même commande, ou sa croix, pour la fermer."),
            B::Img(IMG_LIVE, "Analyse en direct : champ mot de passe d'un navigateur (autorisé) et message Outlook (refusé)."),
            B::Tip("Un doute sur un champ ? Menu Outils › Diagnostiquer le champ actif (ou clic droit sur l'icône) : vous disposez de 5 secondes pour cliquer dans le champ ; Frappe Express affiche alors ce que Windows en dit et s'il y insérerait un mot de passe. Chaque contrôle est aussi décrit dans le journal, sans jamais la valeur du mot de passe."),
            B::Li("Pour un mot de passe destiné à une console (invite « Password: »), au bureau à distance, à Citrix ou à une application Java, cochez à sa création « Utilisable aussi hors d'un champ mot de passe ». Ce choix, comme le mot de passe, n'est plus modifiable ensuite."),
            B::H("Autres règles"),
            B::Li("Cochez « Entrée à la fin » à la création pour valider la connexion automatiquement après la saisie du mot de passe. Ce réglage n'est plus modifiable ensuite (comme le mot de passe lui-même)."),
            B::Li("Les variables {date}, {heure}… ne sont pas interprétées dans un mot de passe ; il n'a jamais de mise en forme, de police propre ni d'image, et ne peut pas être dupliqué."),
            B::Warn("Un mot de passe enregistré ne peut être ni consulté ni modifié. En cas de doute ou de changement, supprimez-le puis recréez-le."),
        ],
    },
    Topic {
        title: "Choisir un texte (mini-fenêtre)",
        blocks: &[
            B::H("La mini-fenêtre « Choisir un texte »"),
            B::P("Utile quand vous avez oublié une abréviation, ou pour les textes rarement utilisés. Appuyez sur son raccourci (par défaut Ctrl+Alt+Espace) : une petite fenêtre s'ouvre sous le curseur."),
            B::Img(IMG_PICKER, "Tapez quelques lettres pour filtrer, puis Entrée pour insérer."),
            B::Li("La recherche porte sur l'abréviation, le libellé et le contenu (sauf celui des mots de passe). À pertinence égale, les textes les plus utilisés apparaissent en premier."),
            B::Li("↑ ↓ pour choisir, Entrée ou double-clic pour insérer, Échap pour fermer."),
            B::Li("Le texte est inséré dans l'application d'origine, à l'endroit du curseur."),
            B::Tip("Vous n'en avez pas l'usage ? Dans les Paramètres, cliquez sur « Effacer » à côté de son raccourci : il sera désactivé."),
        ],
    },
    Topic {
        title: "Afficher Frappe Express",
        blocks: &[
            B::H("Afficher Frappe Express d'un raccourci"),
            B::P("Depuis n'importe quelle application, ce raccourci met la fenêtre de Frappe Express au premier plan. S'il est utilisé alors qu'elle est déjà devant, il la masque."),
            B::Keys(&["Ctrl", "Alt", "F"], "Raccourci par défaut, modifiable dans les Paramètres."),
            B::P("La fenêtre s'ouvre aussi par un clic sur l'icône de la zone de notification, ou en relançant Frappe Express depuis le menu Démarrer."),
        ],
    },
    Topic {
        title: "Variables",
        blocks: &[
            B::H("Variables"),
            B::P("Ces mots-clés sont remplacés au moment de l'insertion :"),
            B::Keys(&["{date}"], "Date du jour, par exemple 01/11/2026."),
            B::Keys(&["{heure}"], "Heure actuelle, par exemple 14:35."),
            B::Keys(&["{utilisateur}"], "Identifiant Windows de la session."),
            B::Keys(&["{presse-papiers}"], "Texte contenu dans le presse-papiers."),
            B::Tip("Exemple de texte : « Vu le {date} à {heure}. »"),
        ],
    },
    Topic {
        title: "Paramètres",
        blocks: &[
            B::H("Paramètres"),
            B::P("Les réglages ont leur propre fenêtre : bouton « Paramètres… » en haut à droite de la fenêtre principale, menu Outils › Paramètres (Ctrl+P), ou menu de l'icône près de l'horloge."),
            B::Img(IMG_SETTINGS, "La fenêtre Paramètres."),
            B::H("Abréviations et insertion"),
            B::Li("Préfixe des abréviations : 1 à 5 caractères sans espace, tapés avant chaque abréviation. Il s'affiche en grand à droite de la case, avec son nom en toutes lettres (« point-virgule », « virgule », « deux-points »…) et un exemple, pour ne pas confondre des caractères voisins."),
            B::Li("Coller au-delà de N caractères : les textes courts sont frappés (fonctionne partout) ; les textes longs sont collés, ce qui est plus rapide. Votre presse-papiers est ensuite restauré. 0 = toujours frapper."),
            B::Li("Expansion automatique : met en pause ou réactive les abréviations."),
            B::H("Raccourcis clavier"),
            B::Li("Afficher Frappe Express / Choisir un texte : cliquez dans la zone puis appuyez sur la combinaison voulue (avec Ctrl ou Alt, ou une touche F1 à F24). Retour arrière, Suppr ou le bouton « Effacer » vide la zone et désactive le raccourci."),
            B::H("Apparence"),
            B::Li("Thème : « Comme Windows » (suit le mode clair ou sombre de Windows, même en cours de route), « Clair » ou « Sombre ». Voir le sujet « Thème clair / sombre »."),
            B::Li("Police du collage enrichi : police et taille de base des textes mis en forme et des textes accompagnés d'une image, quand ils n'ont pas leur propre police (Calibri 11 par défaut)."),
            B::H("Démarrage"),
            B::Li("Démarrer avec Windows : voir le sujet « Démarrage avec Windows »."),
            B::P("Le préfixe, le seuil et les raccourcis s'appliquent avec OK ou Appliquer (Annuler abandonne la saisie) ; le thème, la police et les cases à cocher s'appliquent immédiatement."),
        ],
    },
    Topic {
        title: "Thème clair / sombre",
        blocks: &[
            B::H("Thème clair ou sombre"),
            B::P("Frappe Express s'affiche en clair ou en sombre : fenêtre principale, Paramètres, mini-fenêtre, aide, menus, barre de titre et barres de défilement."),
            B::Img(IMG_DARK, "La fenêtre principale en thème sombre (zone de texte en « page claire »)."),
            B::Li("Menu Affichage, ou Paramètres › Apparence › Thème : « Comme Windows » (par défaut), « Clair » ou « Sombre »."),
            B::Li("« Comme Windows » suit le réglage Paramètres Windows › Personnalisation › Couleurs › Mode d'application par défaut, y compris quand il change en cours de journée."),
            B::H("Zone de texte : page claire ou sombre"),
            B::P("En thème sombre, la zone « Texte à insérer » reste claire par défaut : vous voyez les couleurs et le surlignage tels qu'ils seront insérés dans un courriel ou un document, presque toujours sur fond blanc. Le bouton ◐ de la barre de mise en forme (ou Affichage › Zone de texte sombre) l'assombrit ; le texte sans couleur s'affiche alors en clair, et il est toujours inséré et copié avec la couleur automatique."),
            B::Tip("Sur fond sombre, un texte coloré en bleu foncé ou rouge foncé est moins lisible : c'est pourquoi la page claire est proposée par défaut."),
            B::H("Limites"),
            B::Li("Les boîtes de message, les sélecteurs de couleur et de police, et les fenêtres Ouvrir / Enregistrer sont fournis par Windows : ils gardent leur propre apparence."),
            B::Li("Le thème sombre nécessite Windows 10 version 1809 ou plus récent. Sur une version antérieure (par exemple Windows 10 Entreprise 2016 LTSB), l'interface reste claire, sans autre conséquence."),
        ],
    },
    Topic {
        title: "Démarrage avec Windows",
        blocks: &[
            B::H("Démarrage avec Windows et zone de notification"),
            B::P("Avec la case « Démarrer avec Windows », Frappe Express se lance discrètement à chaque ouverture de session et se place directement dans la zone de notification."),
            B::Img(IMG_TRAY, "Clic sur l'icône : ouvrir la fenêtre. Clic droit : menu rapide."),
            B::Tip("Pourquoi pas un « service Windows » ? Les services s'exécutent dans une session isolée, sans accès au clavier ni aux fenêtres de l'utilisateur : ils ne pourraient pas insérer de texte. Frappe Express fonctionne donc en résident de session."),
            B::P("Installé « pour tous les utilisateurs » par l'administrateur, le démarrage automatique concerne toutes les sessions. Chaque utilisateur peut néanmoins le désactiver pour lui-même en décochant la case, sans droits administrateur."),
        ],
    },
    Topic {
        title: "Sécurité et chiffrement",
        blocks: &[
            B::H("Vos données sont chiffrées"),
            B::P("Textes, mots de passe, images, compteurs et paramètres sont enregistrés chiffrés dans le fichier %APPDATA%\\FrappeExpress\\config.dat. Rien n'est jamais écrit en clair sur le disque, et Frappe Express ne communique avec aucun serveur : vos données ne quittent pas votre poste, sauf si vous les exportez vous-même."),
            B::Img(IMG_SECURITY, "La clé est calculée à partir de votre compte Windows : elle n'est jamais stockée."),
            B::H("Comment le chiffrement est constitué"),
            B::Li("Algorithme AES-256-GCM : chiffrement à clé de 256 bits, la référence actuelle (banques, connexions HTTPS, VPN). Il est « authentifié » : la moindre modification du fichier, même d'un seul octet, est détectée et le fichier est refusé."),
            B::Li("Clé propre à votre compte Windows : elle est dérivée (HKDF-SHA256) d'un secret interne au programme et de l'identifiant de sécurité (SID) de votre compte de session — en entreprise, votre compte Active Directory."),
            B::Li("Nonce aléatoire de 96 bits tiré à chaque enregistrement : enregistrer deux fois le même contenu produit deux fichiers différents."),
            B::Li("En-tête authentifié : le fichier porte une empreinte non réversible du compte propriétaire, ce qui permet de reconnaître aussitôt le fichier d'un autre compte."),
            B::H("Une clé par compte, pas par poste"),
            B::P("La clé n'est pas tirée au hasard lors de l'installation : elle est recalculée à chaque démarrage à partir de votre compte. Conséquences :"),
            B::Li("Le même compte Active Directory sur un autre PC du domaine obtient la même clé : votre configuration et vos exports personnels y sont lisibles (voir « Import, export, changement de PC »)."),
            B::Li("Un autre compte, sur le même PC ou ailleurs, obtient une autre clé : vos fichiers lui sont illisibles."),
            B::Li("Aucune clé n'est enregistrée sur le disque : rien à sauvegarder ni à perdre ; désinstaller ou réinstaller Frappe Express ne change rien."),
            B::Warn("Compte local (PC hors domaine) : son identifiant est propre à ce PC. Un export personnel n'y est lisible que sur ce même PC ; pour changer de poste, utilisez un export partageable (sans les mots de passe)."),
            B::H("Ce que le chiffrement protège… et ses limites"),
            B::Li("Il protège contre la lecture du fichier copié par un tiers, par un autre compte du poste, depuis une sauvegarde ou une clé USB égarée, et contre toute altération."),
            B::Li("Il ne protège pas une session laissée ouverte : toute personne devant votre poste déverrouillé peut insérer vos textes. Verrouillez votre session (Win+L) en vous absentant."),
            B::Li("Depuis la version 2.0, un mot de passe n'est inséré que dans un champ « mot de passe » masqué : une personne devant votre poste ne peut pas l'afficher en tapant son abréviation dans un éditeur de texte (voir « Valeurs secrètes »)."),
            B::Tip("Par transparence : le secret interne étant intégré au programme, une personne disposant à la fois de votre fichier, de l'identifiant de votre compte et de compétences en analyse de logiciels pourrait en théorie le déchiffrer. Pour des comptes à privilèges, un coffre-fort de mots de passe d'entreprise reste préférable."),
            B::H("Fichiers particuliers"),
            B::Li("Fichier d'un autre compte trouvé au démarrage (profil copié) : il est mis de côté sous config.dat.autre-compte, jamais écrasé, et une configuration neuve est créée."),
            B::Li("Fichiers des versions 1.1 à 1.3 (clé commune à toutes les installations) : convertis automatiquement au chiffrement par compte au premier démarrage de la 1.4."),
            B::Li("Fichier abîmé : conservé sous config.dat.corrompu ; la configuration par défaut est rétablie. Fichier config.json en clair de la 1.0 : converti puis supprimé."),
        ],
    },
    Topic {
        title: "Import, export, changement de PC",
        blocks: &[
            B::H("Exporter"),
            B::P("Menu Fichier › Exporter les textes : Frappe Express propose deux types d'export, tous deux chiffrés en AES-256-GCM (fichier .fxe)."),
            B::Keys(&["Export personnel"], "Lisible uniquement par votre compte Windows, sur n'importe quel PC du domaine. Mots de passe inclus si vous le souhaitez ; compteurs d'usage conservés. Pour changer de PC ou faire une sauvegarde."),
            B::Keys(&["Export partageable"], "Lisible par tout utilisateur de Frappe Express. Les mots de passe ne sont jamais inclus et les compteurs sont remis à zéro. Pour diffuser une bibliothèque de textes à des collègues."),
            B::H("Changer de PC"),
            B::Li("1. Sur l'ancien PC : Fichier › Exporter les textes › Export personnel (mots de passe compris si besoin)."),
            B::Li("2. Copiez le fichier .fxe (clé USB, dossier réseau personnel, OneDrive…)."),
            B::Li("3. Sur le nouveau PC, ouvrez une session avec le même compte, installez Frappe Express, puis Fichier › Importer des textes."),
            B::Warn("Un export personnel ouvert avec un autre compte est refusé, avec un message indiquant le compte connecté : le fichier n'est pas abîmé, il est simplement réservé à son propriétaire."),
            B::H("Importer"),
            B::P("Menu Fichier › Importer des textes : ajoute les textes d'un fichier .fxe (personnel ou partageable) ou d'un ancien export .json de la 1.0. Le nombre de textes trouvés est affiché avant confirmation ; un texte de même abréviation est remplacé."),
            B::Li("La police propre de chaque texte, sa mise en forme et son image font partie de l'export."),
            B::Li("Un export de la version 2.0 reste importable par la 1.4 : les réglages propres à la 2.0 (police d'un texte, mot de passe utilisable hors d'un champ masqué) y sont simplement ignorés."),
        ],
    },
    Topic {
        title: "Raccourcis clavier",
        blocks: &[
            B::H("Raccourcis clavier"),
            B::Keys(&["Ctrl", "Alt", "F"], "Afficher ou masquer Frappe Express (partout)."),
            B::Keys(&["Ctrl", "Alt", "Espace"], "Choisir un texte dans la mini-fenêtre (partout)."),
            B::Keys(&["F1"], "Ouvrir cette aide."),
            B::Keys(&["Ctrl", "N"], "Nouveau texte."),
            B::Keys(&["Ctrl", "Maj", "N"], "Nouvelle valeur secrète."),
            B::Keys(&["Ctrl", "S"], "Enregistrer le texte."),
            B::Keys(&["Ctrl", "D"], "Dupliquer le texte affiché."),
            B::Keys(&["Ctrl", "P"], "Ouvrir les Paramètres."),
            B::Keys(&["Ctrl", "F"], "Rechercher dans la liste."),
            B::Keys(&["Ctrl", "G"], "Gras (dans la zone de texte) ; Ctrl+I : italique ; Ctrl+U : souligné."),
            B::Keys(&["Ctrl", "Maj", "V"], "Coller en texte brut (Ctrl+V conserve la mise en forme)."),
            B::Keys(&["Ctrl", "Maj", "8"], "Afficher ou masquer les marques de mise en page ¶."),
            B::Keys(&["Suppr"], "Supprimer le texte sélectionné (dans la liste)."),
            B::Keys(&["Clic droit"], "Remettre à zéro un compteur d'usage (dans la liste)."),
            B::Keys(&["Échap"], "Effacer la recherche ; sinon masquer la fenêtre / fermer la mini-fenêtre."),
        ],
    },
    Topic {
        title: "Limites et dépannage",
        blocks: &[
            B::H("Limites connues"),
            B::Li("Applications lancées en administrateur : Windows interdit à un programme standard d'y écrire. Les abréviations n'y fonctionnent pas, sauf si Frappe Express est lui-même lancé en administrateur."),
            B::Li("Bureau à distance, Citrix : la frappe fonctionne en général ; le collage dépend du partage du presse-papiers. En cas de souci, réglez le seuil de collage sur 0."),
            B::Li("Écrans sécurisés (verrouillage, contrôle de compte) : rien n'y est inséré, volontairement."),
            B::Li("Mots de passe : certaines applications (consoles, bureau à distance, Citrix, applications Java sans passerelle d'accessibilité, logiciels métier anciens) n'indiquent pas à Windows qu'un champ est masqué. Le mot de passe y est alors refusé ; créez-le avec la case « Utilisable aussi hors d'un champ mot de passe » si vous devez l'y utiliser."),
            B::H("Dépannage"),
            B::Li("Rien ne se passe : vérifiez que l'expansion automatique est active (clic droit sur l'icône) et que le préfixe correspond. Essayez dans le Bloc-notes."),
            B::Li("Les abréviations ne répondent plus alors que l'outil est lancé : Windows a pu retirer la détection clavier (PC très chargé, sortie de veille). Frappe Express la rétablit automatiquement en une à deux secondes ; vous pouvez aussi utiliser « Réactiver la détection clavier » (menu Outils, ou clic droit sur l'icône)."),
            B::Li("Un raccourci ne répond pas : il est peut-être utilisé par une autre application ; choisissez-en un autre."),
            B::Li("« Valeur secrète non insérée » : le curseur n'était pas dans un champ « mot de passe » masqué (voir le sujet « Valeurs secrètes »). Cliquez dans le champ voulu puis recommencez. Pour savoir ce que Windows rapporte sur ce champ : Outils › Diagnostiquer le champ actif."),
            B::Li("Panneau d'une extension de navigateur (Bitwarden…) : si l'analyse indique « Impossible de vérifier ce champ », le navigateur ne décrit pas le contenu de ce panneau ; la valeur secrète n'y est pas insérée par prudence."),
            B::Li("L'ancien logo reste affiché dans la barre des tâches : Windows a gardé l'icône en cache. Détachez puis épinglez de nouveau Frappe Express, ou réinstallez la version 2.2.2 qui vide ce cache."),
            B::Li("Le thème sombre ne s'applique pas : Windows 10 1809 ou plus récent est nécessaire (voir « Thème clair / sombre »)."),
            B::Li("Caractères manquants dans une application lente : baissez le seuil de collage (par exemple 50)."),
            B::Li("L'image d'un texte n'apparaît pas : l'application réceptrice n'accepte que du texte à cet endroit ; ce n'est pas une panne (voir le sujet « Images »)."),
            B::Li("La mise en forme (gras, couleurs…) n'apparaît pas : même cause, l'application n'accepte que du texte brut ; le texte est inséré en entier (voir « Mise en forme du texte »)."),
            B::Li("« Export personnel d'un autre compte Windows » à l'import : ouvrez la session du compte qui a fait l'export, ou demandez un export partageable."),
            B::Li("L'icône a disparu : relancez Frappe Express depuis le menu Démarrer ; l'instance existante s'affiche."),
            B::P("Le journal de fonctionnement se trouve dans %APPDATA%\\FrappeExpress\\journal.log (menu Fichier › Ouvrir le dossier de configuration)."),
        ],
    },
    Topic {
        title: "Historique des versions",
        blocks: &[
            B::H("Historique des versions"),
            B::P("© Nov. 2026 S.BAILLEUL — Distribué sous licence GNU GPL v3 ou ultérieure — AI Claude Opus 5.5."),
            B::P("Numérotation MAJEUR.MINEUR.CORRECTIF : majeur pour un changement incompatible, mineur pour une nouvelle fonction, correctif pour une correction."),
            B::H("Version 2.2.5"),
            B::Li("Le préfixe s'affiche en grand dans une pastille : dans les Paramètres, avec son nom en toutes lettres (« point-virgule »…) et un exemple ; dans le détail d'un texte ou d'une valeur secrète, collé devant l'abréviation."),
            B::Li("Thème sombre : les en-têtes de colonnes de la liste sont de nouveau lisibles."),
            B::H("Version 2.2.4"),
            B::Li("Tri de la liste : clic sur l'en-tête « Abréviation » ou « Libellé » pour trier de A à Z, puis de Z à A ; le tri est mémorisé."),
            B::Li("Valeurs secrètes : option « Masquer aussi l'abréviation » (secret parfait) ; seul le libellé reste affiché."),
            B::H("Version 2.2.3"),
            B::Li("Frappe Express devient un logiciel libre, distribué sous licence GNU GPL v3 ou ultérieure. Sources : github.com/laboseb/FrappeExpress."),
            B::H("Version 2.2.2"),
            B::Li("Valeurs secrètes : recherche approfondie du champ quand l'application ne désigne qu'une fenêtre (panneaux d'extension de navigateur comme Bitwarden, fenêtres surgissantes). Une fenêtre au contenu non décrit est signalée « impossible de vérifier » et non plus « aucun champ »."),
            B::Li("Installateur : rafraîchit le cache d'icônes de Windows (l'ancien logo pouvait rester affiché dans la barre des tâches)."),
            B::H("Version 2.2.1"),
            B::Li("Correctif : avec une image, le texte de la zone « Texte à insérer » ne se décale plus vers le bas et n'est plus coupé ; l'aperçu de l'image reste affiché."),
            B::H("Version 2.2.0"),
            B::Li("Aperçu de l'image dans la zone « Texte à insérer », avant ou après le texte, tel qu'il sera inséré."),
            B::Li("Nouvelle identité visuelle : logo « e » bleu marine (icône, bandeau des fenêtres, aide, installateur, splash screen, mode d'emploi) ; bandeaux aux couleurs du logo (bleu marine et beige-or) ; slogan « L'efficacité au bout des doigts »."),
            B::H("Version 2.1.2"),
            B::Li("Analyse en direct redessinée : en-tête coloré avec pastille, phrases simples (« Vous pouvez insérer une valeur secrète ici » / « Pas de valeur secrète ici »), nom courant de l'application et du type de champ, conseil adapté ; détails techniques repliables."),
            B::H("Version 2.1.1"),
            B::Li("« Nouveau mot de passe » devient « Nouvelle valeur secrète », et la case « Mot de passe (texte secret) » devient « Valeur secrète (masquée) » : une valeur secrète peut être un mot de passe, un code PIN, une clé…"),
            B::H("Version 2.1.0"),
            B::Li("Bouton violet « Nouveau mot de passe » (Ctrl+Maj+N) : saisie masquée directe ; les boutons de création sont regroupés sous la liste, les actions sur le texte affiché (Enregistrer, Dupliquer, Supprimer) restent dans le détail."),
            B::Li("Analyse en direct du champ actif (menu Outils ou icône) : petite fenêtre qui indique en continu si un mot de passe serait inséré dans le champ où se trouve le curseur."),
            B::H("Version 2.0.1"),
            B::Li("Mots de passe : détection plus fiable dans Chrome, Edge, Teams et les applications Electron (interrogation répétée le temps que le navigateur prépare ses informations d'accessibilité) ; caractère de masquage des champs Windows pris en compte."),
            B::Li("Nouveau : Outils › Diagnostiquer le champ actif ; chaque contrôle de champ est décrit dans le journal."),
            B::Li("« Réactiver la détection clavier » aussi disponible dans le menu Outils (en plus du menu de l'icône)."),
            B::H("Version 2.0.0"),
            B::Li("Mots de passe insérés uniquement dans un champ « mot de passe » masqué (champs Windows classiques, navigateurs, WPF, applications modernes) ; ailleurs, l'abréviation est effacée et une notification l'indique. Option à la création pour les consoles et le bureau à distance. Changement de comportement pour les mots de passe existants : d'où le passage en 2.0."),
            B::Li("Police propre à chaque texte (nom et taille), à défaut la police du collage enrichi ; « [Police] » dans la liste."),
            B::Li("Thème clair / sombre / comme Windows (menus, barre de titre, listes, boutons, aide, mini-fenêtre) ; zone de texte en page claire par défaut, sombre au choix (bouton ◐)."),
            B::Li("Nouveau logo dans le bandeau des fenêtres, l'icône, l'installateur et le mode d'emploi."),
            B::Li("Fenêtre principale redimensionnable et agrandissable, taille et position mémorisées (elle débordait de l'écran en mise à l'échelle 150 %)."),
            B::Li("Paramètres dans une fenêtre dédiée (bouton Paramètres…, Ctrl+P) avec OK / Annuler / Appliquer ; boutons « Effacer » pour désactiver un raccourci."),
            B::Li("Bouton Dupliquer (Ctrl+D) ; bouton Enregistrer actif seulement en cas de modification ; infobulles sur la barre de mise en forme ; Échap efface d'abord la recherche ; mini-fenêtre : textes les plus utilisés en premier."),
            B::Li("Corrections : la liste ne revient plus en haut après chaque insertion ; une abréviation tapée pendant une modification de la liste ne peut plus insérer un autre texte ; AltGr+S / N / F ne déclenche plus Enregistrer / Nouveau / Rechercher ; verrou mémoire libéré lors de la lecture d'une image vide du presse-papiers."),
            B::H("Version 1.4.0"),
            B::Li("Chiffrement par compte Windows : clé dérivée (HKDF-SHA256) de l'identifiant du compte de session (Active Directory) ; configuration et exports personnels lisibles uniquement par ce compte, sur tout PC du domaine. Conversion automatique des fichiers 1.1 à 1.3."),
            B::Li("Deux types d'export : personnel (votre compte, mots de passe possibles) ou partageable (sans mots de passe)."),
            B::Li("Mise en forme du texte : gras, italique, souligné, barré, taille, couleur, surlignage ; collage enrichi avec repli en texte brut ; marque « [Mis en forme] »."),
            B::Li("Nouveau réglage « Police du collage enrichi » (Calibri 11 par défaut)."),
            B::Li("Copier-coller d'un texte mis en forme (Word, Outlook, navigateur…) dans l'éditeur : la mise en forme est conservée ; Ctrl+Maj+V pour coller en texte brut."),
            B::Li("Marques de mise en page affichables (bouton ¶, Ctrl+Maj+8) : ¶ fin de paragraphe, · espace, → tabulation."),
            B::Li("Option « Entrée à la fin » par texte : la touche Entrée est envoyée après l'insertion (formulaires, connexions)."),
            B::Li("Fenêtre principale élargie pour plus de confort ; menu contextuel (clic droit) dans la zone de texte ; aide « Sécurité et chiffrement » détaillée."),
            B::H("Version 1.3.0"),
            B::Li("Compteur d'usage par abréviation (colonne « Usages », 0 à 9999) : tri par usage, remise à zéro d'un compteur ou de tous, total dans la barre d'état."),
            B::H("Version 1.2.0"),
            B::Li("Images : une abréviation peut insérer une image, seule ou avec un texte (avant ou après), par collage enrichi en un seul geste. Import depuis un fichier ou le presse-papiers, réduction automatique, stockage chiffré, export inclus."),
            B::H("Version 1.1.2"),
            B::Li("Correctif important : quand Windows retire la détection clavier (PC très chargé, sortie de veille), Frappe Express s'en aperçoit et la rétablit automatiquement en une à deux secondes."),
            B::Li("Détection clavier en priorité haute ; nouvelle entrée « Réactiver la détection clavier » dans le menu de l'icône."),
            B::H("Version 1.1.1"),
            B::Li("Correctif : la case « Démarrer avec Windows » n'est plus grisée après une installation pour tous les utilisateurs ; chacun peut désactiver le démarrage automatique pour sa session."),
            B::H("Version 1.1.0"),
            B::Li("Fichier de configuration et exports chiffrés (AES-256-GCM), migration automatique depuis la 1.0."),
            B::Li("Mots de passe : saisie masquée et confirmée, affichage en 8 points, jamais consultables ni modifiables, toujours insérés par frappe."),
            B::Li("Liste numérotée à lignes alternées ; boutons Enregistrer (vert) et Supprimer (orange)."),
            B::Li("Nouveau raccourci « Afficher Frappe Express » (Ctrl+Alt+F)."),
            B::Li("Aide intégrée illustrée, consultable dans l'application."),
            B::H("Version 1.0.0"),
            B::Li("Première version stable : reprise complète du prototype « Rust Text Expander Pro 3.0 »."),
            B::Li("Moteur clavier fiable, mini-fenêtre, insertion hybride frappe/collage, variables, import/export, démarrage avec Windows, installateur."),
        ],
    },
];

// ---------------------------------------------------------------- État
#[derive(Clone, Copy)]
struct HelpHandles {
    wnd: HWND,
    list: HWND,
    view: HWND,
    f_h: HFONT,
    f_p: HFONT,
    f_b: HFONT,
    f_small: HFONT,
    f_title: HFONT,
    f_banner: HFONT,
}

thread_local! {
    static HH: Cell<Option<HelpHandles>> = const { Cell::new(None) };
    static TOPIC: Cell<usize> = const { Cell::new(0) };
    /// Colonne des descriptions pour les blocs « touches » du sujet courant.
    static KEY_COL: Cell<i32> = const { Cell::new(0) };
    static SCROLL: Cell<i32> = const { Cell::new(0) };
    static TOTAL: Cell<i32> = const { Cell::new(0) };
    static BITMAPS: RefCell<Vec<Option<(HBITMAP, i32, i32)>>> = const { RefCell::new(Vec::new()) };
    static GDIP: Cell<bool> = const { Cell::new(false) };
}

pub fn register_classes(hinst: HINSTANCE, icon: HICON) {
    unsafe {
        let cursor = LoadCursorW(null_mut(), IDC_ARROW);
        let c1 = wide(HELP_CLASS);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(help_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: icon,
            hCursor: cursor,
            hbrBackground: null_mut(), // fond peint selon le thème (WM_ERASEBKGND)
            lpszMenuName: std::ptr::null(),
            lpszClassName: c1.as_ptr(),
            hIconSm: icon,
        };
        RegisterClassExW(&wc);
        let c2 = wide(VIEW_CLASS);
        let wc2 = WNDCLASSEXW {
            style: 0x0003, // CS_HREDRAW | CS_VREDRAW
            lpfnWndProc: Some(view_proc),
            lpszClassName: c2.as_ptr(),
            hbrBackground: null_mut(),
            ..wc
        };
        RegisterClassExW(&wc2);
    }
}

/// Ouvre (ou ramène au premier plan) la fenêtre d'aide.
pub fn show() {
    if let Some(hh) = HH.with(|c| c.get()) {
        unsafe {
            ShowWindow(hh.wnd, SW_SHOW);
            if IsIconic(hh.wnd) != 0 {
                ShowWindow(hh.wnd, SW_RESTORE);
            }
            SetForegroundWindow(hh.wnd);
        }
        return;
    }
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let title = wide(&format!("Aide de Frappe Express — version {}", APP_VERSION));
        let wnd = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            wide(HELP_CLASS).as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            sc(980),
            sc(720),
            null_mut(),
            null_mut(),
            hinst,
            std::ptr::null(),
        );
        let f_p = make_font(10, 400, "Segoe UI");
        let list = CreateWindowExW(
            0,
            wide("LISTBOX").as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32 | 0x0010 /* LBS_OWNERDRAWFIXED */ | 0x0040 /* LBS_HASSTRINGS */,
            0,
            0,
            10,
            10,
            wnd,
            IDC_TOPICS as usize as HMENU,
            hinst,
            std::ptr::null(),
        );
        let view = CreateWindowExW(
            0,
            wide(VIEW_CLASS).as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL,
            0,
            0,
            10,
            10,
            wnd,
            null_mut(),
            hinst,
            std::ptr::null(),
        );
        let hh = HelpHandles {
            wnd,
            list,
            view,
            f_h: make_font(17, 600, "Segoe UI Semibold"),
            f_p,
            f_b: make_font(10, 700, "Segoe UI"),
            f_small: make_font(9, 400, "Segoe UI"),
            f_title: make_font(15, 600, "Segoe UI Semibold"),
            f_banner: make_font(9, 400, "Segoe UI"),
        };
        HH.with(|c| c.set(Some(hh)));
        crate::theme::apply_to_window(wnd);
        SendMessageW(list, WM_SETFONT, f_p as usize, 1);
        for t in TOPICS {
            let w = wide(t.title);
            SendMessageW(list, LB_ADDSTRING, 0, w.as_ptr() as isize);
        }
        SendMessageW(list, LB_SETCURSEL, 0, 0);
        TOPIC.with(|c| c.set(0));
        layout_children();
        ShowWindow(wnd, SW_SHOW);
        SetForegroundWindow(wnd);
        SetFocus(list);
        update_scrollbar();
    }
}

/// Applique le thème courant à la fenêtre d'aide si elle existe.
pub fn apply_theme() {
    if let Some(hh) = HH.with(|c| c.get()) {
        crate::theme::apply_to_window(hh.wnd);
    }
}

pub fn close() {
    if let Some(hh) = HH.with(|c| c.get()) {
        unsafe {
            DestroyWindow(hh.wnd);
        }
    }
}

/// Navigation clavier (Tab) et molette dans la fenêtre d'aide.
pub fn is_dialog_message(msg: &MSG) -> bool {
    let Some(hh) = HH.with(|c| c.get()) else { return false };
    unsafe {
        if GetAncestor(msg.hwnd, GA_ROOT) != hh.wnd {
            return false;
        }
        if msg.message == WM_MOUSEWHEEL && msg.hwnd != hh.view {
            SendMessageW(hh.view, WM_MOUSEWHEEL, msg.wParam, msg.lParam);
            return true;
        }
        if msg.message == WM_KEYDOWN && msg.hwnd == hh.list {
            // Page préc./suiv. depuis le sommaire : défilement du contenu
            if msg.wParam == 0x21 || msg.wParam == 0x22 {
                SendMessageW(hh.view, WM_KEYDOWN, msg.wParam, msg.lParam);
                return true;
            }
        }
        if msg.message == WM_KEYDOWN && msg.wParam == 0x1B {
            ShowWindow(hh.wnd, SW_HIDE);
            return true;
        }
        IsDialogMessageW(hh.wnd, msg) != 0
    }
}

unsafe fn layout_children() {
    let Some(hh) = HH.with(|c| c.get()) else { return };
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hh.wnd, &mut rc);
    let top = sc(BANNER) + sc(10);
    let lw = sc(230);
    MoveWindow(hh.list, sc(10), top, lw, (rc.bottom - top - sc(10)).max(10), 1);
    MoveWindow(hh.view, sc(10) + lw + sc(10), top, (rc.right - lw - sc(30)).max(10), (rc.bottom - top - sc(10)).max(10), 1);
}

unsafe extern "system" fn help_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let Some(hh) = HH.with(|c| c.get()) else { return DefWindowProcW(hwnd, msg, wp, lp) };
            crate::theme::buffered_paint(hwnd, |hdc, rc| {
                crate::theme::fill(hdc, rc, pal().bg);
                paint_banner(
                    hdc,
                    rc.right,
                    BANNER,
                    (hh.f_title, hh.f_b, hh.f_banner),
                    "Aide de Frappe Express",
                    "Choisissez un sujet dans le sommaire",
                    &format!("version {}", APP_VERSION),
                    0,
                );
            });
            0
        }
        WM_ERASEBKGND => {
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            crate::theme::fill(wp as HDC, &rc, pal().bg);
            1
        }
        WM_CTLCOLORLISTBOX => crate::theme::brush_surface() as LRESULT,
        WM_SIZE => {
            layout_children();
            InvalidateRect(hwnd, std::ptr::null(), 0);
            update_scrollbar();
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lp as *mut MINMAXINFO);
            mmi.ptMinTrackSize.x = sc(700);
            mmi.ptMinTrackSize.y = sc(450);
            0
        }
        WM_MEASUREITEM => {
            let mis = &mut *(lp as *mut windows_sys::Win32::UI::Controls::MEASUREITEMSTRUCT);
            mis.itemHeight = sc(30) as u32;
            1
        }
        WM_DRAWITEM => {
            draw_topic_item(&*(lp as *const DRAWITEMSTRUCT_));
            1
        }
        WM_COMMAND => {
            if (wp & 0xFFFF) as u16 == IDC_TOPICS && ((wp >> 16) & 0xFFFF) as u32 == LBN_SELCHANGE {
                if let Some(hh) = HH.with(|c| c.get()) {
                    let sel = SendMessageW(hh.list, LB_GETCURSEL, 0, 0);
                    if sel >= 0 {
                        TOPIC.with(|c| c.set(sel as usize));
                        SCROLL.with(|c| c.set(0));
                        update_scrollbar();
                        InvalidateRect(hh.view, std::ptr::null(), 0);
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_DESTROY => {
            HH.with(|c| c.set(None));
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

type DRAWITEMSTRUCT_ = windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT;

/// Sommaire dessiné : élément sélectionné sur fond bleu, barre d'accent.
unsafe fn draw_topic_item(dis: &DRAWITEMSTRUCT_) {
    let Some(hh) = HH.with(|c| c.get()) else { return };
    if dis.itemID == u32::MAX {
        return;
    }
    let hdc = dis.hDC;
    let rc = dis.rcItem;
    let selected = dis.itemState & 0x0001 != 0;
    let p = pal();
    let bg = CreateSolidBrush(if selected { p.sel_bg } else { p.surface });
    FillRect(hdc, &rc, bg);
    DeleteObject(bg as _);
    if selected {
        let bar = CreateSolidBrush(p.accent);
        let r = RECT { left: rc.left, top: rc.top, right: rc.left + sc(4), bottom: rc.bottom };
        FillRect(hdc, &r, bar);
        DeleteObject(bar as _);
    }
    SetBkMode(hdc, 1);
    SetTextColor(hdc, if selected { p.accent } else { p.text });
    let old = SelectObject(hdc, if selected { hh.f_b } else { hh.f_p } as _);
    let title = TOPICS.get(dis.itemID as usize).map(|t| t.title).unwrap_or("");
    let mut w = wide(title);
    let mut r = RECT { left: rc.left + sc(14), top: rc.top, right: rc.right - sc(4), bottom: rc.bottom };
    DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
    SelectObject(hdc, old);
}

// ---------------------------------------------------------------- Images (GDI+)
unsafe fn release_com(p: *mut core::ffi::c_void) {
    if p.is_null() {
        return;
    }
    let vtbl = *(p as *const *const usize);
    let release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
    release(p);
}

unsafe fn decode_png(bytes: &[u8]) -> Option<(HBITMAP, i32, i32)> {
    decode_png_on(bytes, 0xFFFF_FFFF)
}

/// Décode un PNG (GDI+) en bitmap, la transparence étant composée sur la couleur `argb`.
pub(crate) unsafe fn decode_png_on(bytes: &[u8], argb: u32) -> Option<(HBITMAP, i32, i32)> {
    if !GDIP.with(|c| c.get()) {
        let input = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 0 };
        let mut token: usize = 0;
        if GdiplusStartup(&mut token, &input, null_mut()) != 0 {
            return None;
        }
        GDIP.with(|c| c.set(true));
    }
    let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
    if stream.is_null() {
        return None;
    }
    let mut bmp: *mut GpBitmap = null_mut();
    let status = GdipCreateBitmapFromStream(stream, &mut bmp);
    release_com(stream);
    if status != 0 || bmp.is_null() {
        return None;
    }
    let (mut w, mut hgt) = (0u32, 0u32);
    GdipGetImageWidth(bmp as *mut GpImage, &mut w);
    GdipGetImageHeight(bmp as *mut GpImage, &mut hgt);
    let mut hbm: HBITMAP = null_mut();
    let st = GdipCreateHBITMAPFromBitmap(bmp, &mut hbm, argb);
    GdipDisposeImage(bmp as *mut GpImage);
    if st != 0 || hbm.is_null() {
        return None;
    }
    Some((hbm, w as i32, hgt as i32))
}

fn image(i: usize) -> Option<(HBITMAP, i32, i32)> {
    BITMAPS.with(|b| {
        let mut b = b.borrow_mut();
        if b.is_empty() {
            *b = IMAGES.iter().map(|bytes| unsafe { decode_png(bytes) }).collect();
        }
        b.get(i).copied().flatten()
    })
}

/// Taille d'affichage d'une image : sa taille réelle à l'échelle de l'écran, réduite si trop large.
fn image_size(i: usize, max_w: i32) -> (i32, i32) {
    match image(i) {
        Some((_, w, hgt)) => {
            let (dw, dh) = (sc(w), sc(hgt));
            if dw > max_w && dw > 0 { (max_w, (dh as i64 * max_w as i64 / dw as i64) as i32) } else { (dw, dh) }
        }
        None => (0, 0),
    }
}

// ---------------------------------------------------------------- Mise en page et dessin du contenu
fn text_height(hdc: HDC, font: HFONT, text: &str, width: i32) -> i32 {
    unsafe {
        let old = SelectObject(hdc, font as _);
        let mut w = wide(text);
        let mut r = RECT { left: 0, top: 0, right: width.max(10), bottom: 0 };
        DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        SelectObject(hdc, old);
        r.bottom
    }
}

unsafe fn draw_text(hdc: HDC, font: HFONT, color: u32, text: &str, x: i32, y: i32, width: i32) -> i32 {
    let old = SelectObject(hdc, font as _);
    SetTextColor(hdc, color);
    let mut w = wide(text);
    let mut r = RECT { left: x, top: y, right: x + width, bottom: y + 10000 };
    let hgt = DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_WORDBREAK | DT_NOPREFIX);
    SelectObject(hdc, old);
    hgt
}

unsafe fn fill(hdc: HDC, r: &RECT, color: u32) {
    let b = CreateSolidBrush(color);
    FillRect(hdc, r, b);
    DeleteObject(b as _);
}

unsafe fn keycap_width(hdc: HDC, font: HFONT, k: &str) -> i32 {
    let old = SelectObject(hdc, font as _);
    let mut w = wide(k);
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
    SelectObject(hdc, old);
    r.right + sc(18)
}

/// Dessine (si `draw`) ou mesure un bloc ; renvoie sa hauteur.
unsafe fn block(hdc: HDC, hh: &HelpHandles, b: &B, x: i32, y: i32, width: i32, draw: bool) -> i32 {
    let pad = sc(12);
    match b {
        B::H(t) => {
            let hgt = text_height(hdc, hh.f_h, t, width);
            if draw {
                draw_text(hdc, hh.f_h, pal().accent, t, x, y + sc(6), width);
                let line = RECT { left: x, top: y + sc(10) + hgt, right: x + width, bottom: y + sc(12) + hgt };
                fill(hdc, &line, pal().rule);
            }
            hgt + sc(24)
        }
        B::P(t) => {
            let hgt = text_height(hdc, hh.f_p, t, width);
            if draw {
                draw_text(hdc, hh.f_p, pal().text, t, x, y, width);
            }
            hgt + sc(10)
        }
        B::Li(t) => {
            let ind = sc(22);
            let hgt = text_height(hdc, hh.f_p, t, width - ind);
            if draw {
                let dot = RECT { left: x + sc(7), top: y + sc(8), right: x + sc(13), bottom: y + sc(14) };
                fill(hdc, &dot, pal().accent);
                draw_text(hdc, hh.f_p, pal().text, t, x + ind, y, width - ind);
            }
            hgt + sc(7)
        }
        B::Tip(t) | B::Warn(t) => {
            let (bg, bar) = if matches!(b, B::Tip(_)) { (pal().tip_bg, pal().accent) } else { (pal().warn_bg, ORANGE) };
            let inner = width - pad * 2 - sc(5);
            let hgt = text_height(hdc, hh.f_p, t, inner) + pad * 2;
            if draw {
                fill(hdc, &RECT { left: x, top: y + sc(4), right: x + width, bottom: y + sc(4) + hgt }, bg);
                fill(hdc, &RECT { left: x, top: y + sc(4), right: x + sc(5), bottom: y + sc(4) + hgt }, bar);
                draw_text(hdc, hh.f_p, pal().text, t, x + sc(5) + pad, y + sc(4) + pad, inner);
            }
            hgt + sc(18)
        }
        B::Img(i, caption) => {
            let (dw, dh) = image_size(*i, width);
            let ch = text_height(hdc, hh.f_small, caption, width);
            if draw {
                let ix = x + (width - dw) / 2;
                let iy = y + sc(8);
                if let Some((hbm, w, hgt)) = image(*i) {
                    let mdc = CreateCompatibleDC(hdc);
                    let old = SelectObject(mdc, hbm as _);
                    SetStretchBltMode(hdc, 4); // HALFTONE
                    SetBrushOrgEx(hdc, 0, 0, null_mut());
                    StretchBlt(hdc, ix, iy, dw, dh, mdc, 0, 0, w, hgt, SRCCOPY);
                    SelectObject(mdc, old);
                    DeleteDC(mdc);
                    // cadre fin
                    let b = CreateSolidBrush(pal().border);
                    let fr = RECT { left: ix - 1, top: iy - 1, right: ix + dw + 1, bottom: iy + dh + 1 };
                    windows_sys::Win32::Graphics::Gdi::FrameRect(hdc, &fr, b);
                    DeleteObject(b as _);
                }
                let old = SelectObject(hdc, hh.f_small as _);
                SetTextColor(hdc, pal().muted);
                let mut w = wide(caption);
                let mut r = RECT { left: x, top: iy + dh + sc(6), right: x + width, bottom: iy + dh + sc(6) + ch };
                DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX);
                SelectObject(hdc, old);
            }
            dh + ch + sc(28)
        }
        B::Keys(keys, desc) => {
            let col = KEY_COL.with(|c| c.get()).max(sc(100));
            let kh = sc(26);
            let dh = text_height(hdc, hh.f_p, desc, width - col);
            if draw {
                let mut kx = x;
                for (n, k) in keys.iter().enumerate() {
                    if n > 0 {
                        draw_text(hdc, hh.f_p, pal().muted, "+", kx, y + sc(3), sc(14));
                        kx += sc(14);
                    }
                    let kw = keycap_width(hdc, hh.f_b, k);
                    let br = CreateSolidBrush(pal().key_bg);
                    let pen = CreatePen(0, 1, pal().key_border);
                    let ob = SelectObject(hdc, br as _);
                    let op = SelectObject(hdc, pen as _);
                    RoundRect(hdc, kx, y, kx + kw, y + kh, sc(6), sc(6));
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    DeleteObject(br as _);
                    DeleteObject(pen as _);
                    let old = SelectObject(hdc, hh.f_b as _);
                    SetTextColor(hdc, pal().text);
                    let mut w = wide(k);
                    let mut r = RECT { left: kx, top: y, right: kx + kw, bottom: y + kh };
                    DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    SelectObject(hdc, old);
                    kx += kw + sc(2);
                }
                draw_text(hdc, hh.f_p, pal().text, desc, x + col, y + sc(3), width - col);
            }
            kh.max(dh + sc(3)) + sc(10)
        }
    }
}

const MARGIN: i32 = 26;

/// Calcule la colonne des descriptions d'après la plus large combinaison de touches du sujet.
unsafe fn set_key_column(hdc: HDC, hh: &HelpHandles, topic: &Topic) {
    let mut widest = 0;
    for b in topic.blocks {
        if let B::Keys(keys, _) = b {
            let w: i32 = keys.iter().map(|k| keycap_width(hdc, hh.f_b, k) + sc(2)).sum::<i32>() + sc(14) * (keys.len() as i32 - 1).max(0);
            widest = widest.max(w);
        }
    }
    KEY_COL.with(|c| c.set((widest + sc(18)).clamp(sc(100), sc(240))));
}

/// Hauteur totale du sujet courant pour une largeur donnée.
unsafe fn content_height(hdc: HDC, hh: &HelpHandles, width: i32) -> i32 {
    let topic = &TOPICS[TOPIC.with(|c| c.get()).min(TOPICS.len() - 1)];
    let inner = width - sc(MARGIN) * 2;
    set_key_column(hdc, hh, topic);
    let mut y = sc(18);
    for b in topic.blocks {
        y += block(hdc, hh, b, 0, 0, inner, false);
    }
    y + sc(24)
}

unsafe fn update_scrollbar() {
    let Some(hh) = HH.with(|c| c.get()) else { return };
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hh.view, &mut rc);
    let hdc = windows_sys::Win32::Graphics::Gdi::GetDC(hh.view);
    let total = content_height(hdc, &hh, rc.right);
    windows_sys::Win32::Graphics::Gdi::ReleaseDC(hh.view, hdc);
    TOTAL.with(|c| c.set(total));
    let max_scroll = (total - rc.bottom).max(0);
    let pos = SCROLL.with(|c| c.get()).clamp(0, max_scroll);
    SCROLL.with(|c| c.set(pos));
    let si = SCROLLINFO {
        cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        nMin: 0,
        nMax: total.max(1) - 1,
        nPage: rc.bottom.max(0) as u32,
        nPos: pos,
        nTrackPos: 0,
    };
    windows_sys::Win32::UI::Controls::SetScrollInfo(hh.view, SB_VERT, &si, 1);
}

unsafe fn scroll_to(pos: i32) {
    let Some(hh) = HH.with(|c| c.get()) else { return };
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hh.view, &mut rc);
    let max_scroll = (TOTAL.with(|c| c.get()) - rc.bottom).max(0);
    let p = pos.clamp(0, max_scroll);
    if p != SCROLL.with(|c| c.get()) {
        SCROLL.with(|c| c.set(p));
        let si = SCROLLINFO {
            cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
            fMask: SIF_POS,
            nMin: 0,
            nMax: 0,
            nPage: 0,
            nPos: p,
            nTrackPos: 0,
        };
        windows_sys::Win32::UI::Controls::SetScrollInfo(hh.view, SB_VERT, &si, 1);
        InvalidateRect(hh.view, std::ptr::null(), 0);
    }
}

unsafe extern "system" fn view_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(hh) = HH.with(|c| c.get()) {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                // Double tampon : pas de scintillement au défilement
                let mdc = CreateCompatibleDC(hdc);
                let bmp = CreateCompatibleBitmap(hdc, rc.right.max(1), rc.bottom.max(1));
                let old = SelectObject(mdc, bmp as _);
                fill(mdc, &rc, pal().bg);
                SetBkMode(mdc, 1);
                let topic = &TOPICS[TOPIC.with(|c| c.get()).min(TOPICS.len() - 1)];
                let x = sc(MARGIN);
                let inner = rc.right - x * 2;
                set_key_column(mdc, &hh, topic);
                let mut y = sc(18) - SCROLL.with(|c| c.get());
                for b in topic.blocks {
                    let hgt = block(mdc, &hh, b, x, y, inner, false);
                    if y + hgt >= 0 && y <= rc.bottom {
                        block(mdc, &hh, b, x, y, inner, true);
                    }
                    y += hgt;
                }
                BitBlt(hdc, 0, 0, rc.right, rc.bottom, mdc, 0, 0, SRCCOPY);
                SelectObject(mdc, old);
                DeleteObject(bmp as _);
                DeleteDC(mdc);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_VSCROLL => {
            let cur = SCROLL.with(|c| c.get());
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let page = (rc.bottom - sc(40)).max(sc(40));
            let new = match (wp & 0xFFFF) as i32 {
                0 => cur - sc(40),  // SB_LINEUP
                1 => cur + sc(40),  // SB_LINEDOWN
                2 => cur - page,    // SB_PAGEUP
                3 => cur + page,    // SB_PAGEDOWN
                5 | 4 => {
                    // SB_THUMBTRACK / SB_THUMBPOSITION
                    let mut si: SCROLLINFO = std::mem::zeroed();
                    si.cbSize = std::mem::size_of::<SCROLLINFO>() as u32;
                    si.fMask = SIF_TRACKPOS;
                    GetScrollInfo(hwnd, SB_VERT, &mut si);
                    si.nTrackPos
                }
                6 => 0,            // SB_TOP
                7 => i32::MAX / 2, // SB_BOTTOM
                _ => cur,
            };
            scroll_to(new);
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp >> 16) & 0xFFFF) as u16 as i16 as i32;
            scroll_to(SCROLL.with(|c| c.get()) - delta * sc(60) / 120);
            0
        }
        WM_KEYDOWN => {
            let cur = SCROLL.with(|c| c.get());
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let page = (rc.bottom - sc(40)).max(sc(40));
            match wp as u32 {
                0x26 => scroll_to(cur - sc(40)),
                0x28 => scroll_to(cur + sc(40)),
                0x21 => scroll_to(cur - page),
                0x22 | 0x20 => scroll_to(cur + page),
                0x24 => scroll_to(0),
                0x23 => scroll_to(i32::MAX / 2),
                _ => {}
            }
            0
        }
        WM_GETDLGCODE => 0x0001, // DLGC_WANTARROWS
        WM_LBUTTONDOWN => {
            SetFocus(hwnd);
            0
        }
        WM_SIZE => {
            update_scrollbar();
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_png_valides() {
        for img in IMAGES.iter() {
            assert_eq!(&img[..8], b"\x89PNG\r\n\x1a\n");
        }
    }

    #[test]
    fn sujets_complets() {
        assert!(TOPICS.len() >= 12);
        for t in TOPICS {
            assert!(!t.blocks.is_empty());
            for b in t.blocks {
                if let B::Img(i, _) = b {
                    assert!(*i < IMAGES.len());
                }
            }
        }
    }
}
