# Frappe Express — historique des versions

Numérotation **MAJEUR.MINEUR.CORRECTIF** (versionnage sémantique) :

- **MAJEUR** : changement incompatible (format de configuration, comportement de base) ;
- **MINEUR** : nouvelle fonctionnalité compatible ;
- **CORRECTIF** : correction de bogue.

Le numéro de version est défini **à un seul endroit** : `version` dans `Cargo.toml`.
Il est repris automatiquement dans le titre de la fenêtre, la boîte « À propos », les
propriétés du fichier .exe (onglet Détails), l'aide et le nom de l'installateur.

Pour publier une nouvelle version : modifier `Cargo.toml`, ajouter une entrée ci-dessous
et dans le sujet « Historique des versions » de l'aide intégrée (`src/help.rs`), puis lancer `build_all.cmd`.

---

## 2.2.5 — 05/12/2026

- Préfixe affiché en grand dans une pastille (couleur d'accent, police Consolas grasse) : dans les Paramètres, à droite de la case, avec son nom en toutes lettres (« point-virgule », « 2 × barre oblique »…) et un exemple, mis à jour à chaque frappe ; dans le détail d'un texte ou d'une valeur secrète (y compris à abréviation masquée), collé devant la case Abréviation. La pastille s'élargit pour un préfixe de plusieurs caractères.
- Thème sombre : texte des en-têtes de colonnes de la liste (N°, Abréviation, Libellé, Usages) illisible, noir sur gris foncé. L'en-tête est désormais entièrement dessiné par Frappe Express en thème sombre (fond, texte clair, séparateurs, survol, flèche de tri), quel que soit le comportement du thème Windows.

## 2.2.4 — 03/12/2026

- Tri de la liste : clic sur l'en-tête « Abréviation » (ou « N° ») pour trier de A à Z puis de Z à A, sur « Libellé » de même (majuscules et accents ignorés), « Usages » inchangé. Flèche de tri dans l'en-tête ; tri mémorisé dans la configuration (`tri`).
- Valeurs secrètes : case « Masquer aussi l'abréviation (secret parfait) » à la création. L'abréviation se saisit en points et n'est plus jamais affichée (liste ●●●●●●, éditeur, mini-fenêtre, messages, journal) ; libellé obligatoire ; ignorée par la recherche ; rangée en fin de liste par libellé pour que sa position ne trahisse rien. Option enregistrée (`abrev_masquee`), réservée aux valeurs secrètes.

## 2.2.3 — 03/12/2026

- Licence : Frappe Express est désormais distribué sous licence GNU GPL v3 ou ultérieure (GPL-3.0-or-later), à la place de « Freeware sans garantie ». Fichier LICENSE ajouté, mention mise à jour dans « À propos », l'aide, le PDF, le splash screen, l'installateur et les propriétés de l'exécutable.

## 2.2.2 — 02/12/2026

- Valeurs secrètes : quand UI Automation ne désigne qu'une fenêtre ou un panneau (cas du panneau de l'extension Bitwarden dans Brave), une recherche approfondie est tentée : chaîne du focus MSAA (fenêtre et pages web « Chrome_RenderWidgetHostHWND »), puis, pour les fenêtres surgissantes, recherche UI Automation de l'élément ayant le focus clavier. Un champ n'est reconnu masqué que s'il a lui-même le focus et se déclare protégé / mot de passe. Les essais apparaissent dans les détails techniques, le diagnostic et le journal.
- Une fenêtre ou un panneau au contenu non décrit donne désormais « Impossible de vérifier ce champ » (et non « aucun champ de saisie »), avec un conseil adapté.
- Installateur : `ChangesAssociations=yes` et `ie4uinit.exe -show` pour vider le cache d'icônes de l'utilisateur (l'ancien logo pouvait rester dans la barre des tâches).

## 2.2.1 — 02/12/2026

- Correctif : avec une image, la zone de texte se décalait un peu plus vers le bas à chaque mise à jour (changement de position, redimensionnement, texte affiché) jusqu'à couper la dernière ligne, puis l'aperçu de l'image disparaissait en laissant un espace vide. La zone de saisie est maintenant recalculée à chaque fois à partir de la taille réelle de l'éditeur (fonction testée : appels répétés = même résultat), y compris sans image après un redimensionnement.

## 2.2.0 — 02/12/2026

### Nouvelle identité visuelle
- Nouveau logo (« e » bleu marine, « Frappe Express », slogan « L'efficacité au bout des doigts ») intégré partout : icône de l'application (tuile blanche arrondie, lisible sur fond clair ou sombre, glyphe agrandi aux petites tailles), bandeau des fenêtres (principale, Paramètres, mini-fenêtre, aide), boîte « À propos », installateur (images de l'assistant, splash screen avec le logo complet), aide intégrée et mode d'emploi PDF.
- Bandeaux aux couleurs du logo : bleu marine, sous-titres et bouton « Paramètres… » beige-or (thème clair et sombre).
### Aperçu de l'image dans la zone de texte
- L'image d'un texte s'affiche dans la zone « Texte à insérer », à l'endroit où elle sera insérée : en haut (« Avant le texte ») ou juste après la dernière ligne (« Après le texte », elle suit le texte pendant la frappe, et reste visible en bas si le texte remplit la zone). Réduite si nécessaire, liseré discret : c'est un aperçu, pas un objet du texte. Mise à jour au changement d'image, de position, de taille de fenêtre, au défilement et au thème.

### Vérifications
- Lecture de l'état rendue non bloquante dans tout le code de peinture ; avertissements clippy des tests corrigés.

### Divers
- `res/logo_source.png` : nouveau logo ; `outils/documentation/logo.py` adapté (glyphe détouré, tuile, logo complet).

## 2.1.2 — 02/12/2026

- Fenêtre « Analyse en direct du champ actif » redessinée : en-tête teinté (vert / rouge / orange) avec pastille ✓ ✕ ?, phrase principale en langage courant (« Vous pouvez insérer une valeur secrète ici », « Pas de valeur secrète ici », « Impossible de vérifier ce champ »), explication, nom courant de l'application (« Microsoft Outlook » plutôt que OUTLOOK.EXE), nature du champ en mots simples, conseil adapté à la situation.
- Détails techniques (programme, classe, ES_PASSWORD, UI Automation, méthode) repliés derrière « Afficher les détails techniques ».

## 2.1.1 — 02/12/2026

- Libellés plus clairs : le bouton « Nouveau mot de passe » devient **« Nouvelle valeur secrète »** et la case « Mot de passe (texte secret) » devient **« Valeur secrète (masquée) »** ; messages, menus, mini-fenêtre, exports et aide alignés (une valeur secrète peut être un mot de passe, un code PIN, une clé…). Le terme « champ mot de passe » désigne toujours le champ masqué de l'application cible.

## 2.1.0 — 02/12/2026

### Mots de passe
- Bouton violet **« Nouveau mot de passe »** (Ctrl+Maj+N, aussi dans le menu Fichier) : l'éditeur s'ouvre directement en saisie masquée. La case « Mot de passe (texte secret) » reste disponible.
- **Analyse en direct du champ actif** (menu Outils ou menu de l'icône) : petite fenêtre toujours visible, qui ne prend jamais le focus, et indique toutes les 0,6 s si un mot de passe serait inséré dans le champ où se trouve le curseur (vert : autorisé, rouge : refusé), avec les indicateurs Windows correspondants. Analyse faite dans un thread : l'interface ne se fige jamais.

### Ergonomie
- Boutons de création (« Nouveau texte », « Nouveau mot de passe ») regroupés sous la liste ; Enregistrer, Dupliquer et Supprimer restent dans le détail.
- Menu Fichier : Nouveau texte (Ctrl+N), Nouveau mot de passe (Ctrl+Maj+N).

## 2.0.1 — 02/12/2026

### Mots de passe : détection des champs plus fiable
- Navigateurs à moteur Chromium (Chrome, Edge, Teams, applications Electron) : leur arbre d'accessibilité n'est construit qu'à la demande et peut être désactivé après un temps d'inactivité ; la première interrogation ne voyait alors que la page, et le mot de passe était refusé à tort. L'interrogation UI Automation est maintenant répétée (jusqu'à 4 fois, environ 0,8 s) avant de conclure.
- Zones d'édition Win32 : le caractère de masquage (`EM_GETPASSWORDCHAR`) est pris en compte en plus du style `ES_PASSWORD`.
- Chaque contrôle est décrit dans le journal (application, classe du champ, réponses Win32 et UI Automation, durée), jamais la valeur du mot de passe.
- Nouveau : **Outils › Diagnostiquer le champ actif** (aussi dans le menu de l'icône) : après 5 secondes pour cliquer dans le champ voulu, affiche ce que Windows en dit et la décision qui serait prise.

### Compilation
- `build_all.cmd` trouve Inno Setup où qu'il soit installé : variable `ISCC_PATH`, registre (Inno Setup 7 et 6), association des fichiers .iss, dossiers habituels, PATH.
- `setup.iss` compilé depuis l'éditeur Inno Setup : version lue dans `target\release\FrappeExpress.exe` (et non plus 1.0.0).

### Ergonomie
- « Réactiver la détection clavier » aussi accessible par le menu Outils de la fenêtre principale (en plus du menu de l'icône).

## 2.0.0 — 02/12/2026

Version majeure : le comportement des mots de passe existants change (voir ci-dessous).

### Mots de passe : uniquement dans un champ masqué
- Un mot de passe n'est inséré que si le curseur se trouve dans un **champ « mot de passe »** (contenu masqué à l'écran). Ailleurs (Bloc-notes, messagerie, traitement de texte…), rien n'est inséré : l'abréviation tapée est effacée, une notification et le journal l'indiquent.
- Détection : style `ES_PASSWORD` des zones d'édition Win32 (applications classiques, WinForms, Delphi), puis propriété `IsPassword` d'UI Automation (navigateurs, WPF, UWP, Java avec passerelle d'accessibilité). Appel UI Automation sur un thread dédié, délai maximal 1,5 s ; en cas de doute, refus.
- S'applique aussi à la mini-fenêtre « Choisir un texte ».
- Nouvelle case à la création d'un mot de passe : « Utilisable aussi hors d'un champ mot de passe » (consoles, bureau à distance, Citrix…), non modifiable ensuite.

### Police propre à chaque texte
- Bouton « Police » dans le détail : nom et taille de base propres au texte ; « Par défaut » revient à la police du collage enrichi. Marque « [Police] » dans la liste.
- Un texte doté d'une police propre est inséré par collage enrichi ; police incluse dans les exports.

### Thème clair / sombre
- Réglage « Comme Windows » (par défaut, suit Windows en direct), « Clair » ou « Sombre » : menu Affichage ou Paramètres › Apparence.
- Barre de titre, barre de menus, menus, listes, champs, boutons, cases à cocher, barres de défilement, infobulles, mini-fenêtre et aide.
- Zone de texte de l'éditeur en « page claire » par défaut ; page sombre au choix (bouton ◐) ; la couleur automatique reste automatique à l'enregistrement et à la copie.
- Windows 10 1809 minimum ; en dessous (ex. 2016 LTSB), interface claire.

### Ergonomie
- Nouveau logo : bandeau des fenêtres, icône, installateur (splash et assistant), mode d'emploi.
- Fenêtre principale redimensionnable et agrandissable ; taille, position et état mémorisés.
- Paramètres dans une fenêtre dédiée (bouton « Paramètres… » du bandeau, Ctrl+P, menu de l'icône) avec OK / Annuler / Appliquer ; champs de raccourci repensés et boutons « Effacer ».
- Bouton « Dupliquer » (Ctrl+D) ; « Enregistrer » actif seulement en cas de modification ; infobulles ; Échap efface d'abord la recherche ; mini-fenêtre : textes les plus utilisés en premier ; barre d'état intégrée.

### Corrections
- Fenêtre plus haute que l'écran en mise à l'échelle 150 % (bas de fenêtre inaccessible).
- La liste « Mes textes » revenait en haut (et clignotait) après chaque insertion.
- Une abréviation détectée pendant une modification de la liste (enregistrement, suppression, import) pouvait insérer un autre texte : la liste transmise au crochet clavier est désormais versionnée.
- AltGr+S / N / F déclenchait Enregistrer / Nouveau / Rechercher.
- Verrou mémoire non libéré à la lecture d'une image vide du presse-papiers.

### Compatibilité
- `config.dat` 1.4 lu sans conversion ; nouveaux champs facultatifs. Un export 2.0 reste importable par la 1.4 (réglages 2.0 ignorés).

## 1.4.0 — 04/11/2026

### Sécurité : chiffrement par compte Windows
- La clé AES-256 n'est plus commune à toutes les installations : elle est **dérivée (HKDF-SHA256) d'un secret interne et de l'identifiant de sécurité (SID) du compte de session** — le compte Active Directory en entreprise. Elle est recalculée à chaque démarrage et n'est jamais stockée.
- Nouveau format `FXE2` : en-tête authentifié portant une empreinte non réversible du compte propriétaire ; nonce aléatoire de 96 bits à chaque enregistrement (inchangé).
- `config.dat` et les exports personnels ne sont lisibles que par le même compte, **sur n'importe quel PC du domaine** (transfert de configuration d'un poste à l'autre).
- Fichier d'un autre compte trouvé au démarrage : mis de côté sous `config.dat.autre-compte`, jamais écrasé.
- Conversion automatique des fichiers 1.1 à 1.3 (format `FXE1`) au premier démarrage.

### Export
- Deux types d'export au choix : **personnel** (votre compte uniquement, mots de passe possibles, compteurs conservés) ou **partageable** (format `FXS1`, sans mots de passe, compteurs remis à zéro).
- Import d'un export personnel d'un autre compte : refus explicite indiquant le compte connecté.

### Mise en forme du texte
- Zone de texte enrichie avec barre de mise en forme : **gras, italique, souligné, barré, taille (8 à 36), couleur du texte** (8 couleurs + « Autres couleurs… ») et **surlignage** (jaune, vert, bleu clair, rose, gris + « Autres couleurs… ») ; bouton « Sans mise en forme » ; raccourcis Ctrl+G / Ctrl+I / Ctrl+U.
- Insertion par collage enrichi en un seul geste (RTF + HTML + texte brut, combinable avec une image) : l'application réceptrice garde la mise en forme si elle l'accepte, sinon le texte brut complet.
- Nouveau réglage **« Police du collage enrichi »** (Calibri 11 par défaut), utilisé aussi pour le texte accompagnant une image.
- Marque « [Mis en forme] » dans les listes et la mini-fenêtre ; collage en texte brut dans l'éditeur ; menu contextuel (clic droit) dans la zone de texte.

### Copier-coller avec mise en forme
- Ctrl+V dans la zone de texte conserve gras, italique, souligné, barré, taille, couleur et surlignage d'un passage copié dans Word, Outlook, WordPad, LibreOffice (RTF) ou un navigateur, Teams, Outlook web (HTML). Police ramenée à celle du collage enrichi, listes converties en « • » / « 1. », images et mise en page ignorées. Ctrl+Maj+V : texte brut.
- Marques de mise en page affichables (bouton ¶, Ctrl+Maj+8, réglage mémorisé) : ¶ fin de paragraphe, · espace, → tabulation.

### Entrée à la fin
- Nouvelle case par texte : la touche Entrée est envoyée juste après l'insertion (valider un formulaire, une recherche, une connexion). Fonctionne aussi pour les mots de passe et via la mini-fenêtre (« [Puis touche Entrée] »).

### Interface et aide
- Fenêtre principale élargie (liste et détail plus confortables).
- Aide : nouveaux sujets « Mise en forme du texte », « Sécurité et chiffrement » (fonctionnement détaillé, limites) et « Import, export, changement de PC ».
- « À propos » : © Nov. 2026 S.BAILLEUL — Freeware sans garantie — AI Claude Opus 5.5.

## 1.3.0 — 03/11/2026

- Compteur d'usage par abréviation : nouvelle colonne « Usages » (0 à 9999, plafonnée) dans la liste « Mes textes », incrémentée à chaque insertion (abréviation ou mini-fenêtre, mots de passe et textes avec image compris).
- Clic sur l'en-tête « Usages » : tri par usage décroissant (nouveau clic : ordre alphabétique).
- Remise à zéro : clic droit sur une ligne (compteur de ce texte ou tous), ou menu Fichier › Remettre à zéro tous les compteurs d'usage (avec confirmation).
- Total des insertions dans la barre d'état.
- Compteurs enregistrés chiffrés, par lot (quelques secondes après l'usage, et à la fermeture) ; non inclus dans les exports.

## 1.2.0 — 02/11/2026

### Nouveauté : images
- Une abréviation peut insérer une **image**, seule ou accompagnée d'un texte (image avant ou après le texte).
- Insertion par **collage enrichi en un seul geste** : le presse-papiers reçoit en une fois le RTF (texte + image), le HTML, l'image (PNG et DIB) et le texte brut ; l'application réceptrice choisit le format le plus riche qu'elle comprend. Une application qui n'accepte pas les images (Bloc-notes, champs simples, nombreux logiciels métier) reçoit le texte seul : comportement normal, expliqué dans l'aide.
- HTML adapté à la cible : image en fichier local pour Word / Outlook classique, image intégrée (data URI) pour les navigateurs, Teams et le nouvel Outlook.
- Import depuis un fichier (PNG, JPG, BMP, GIF) ou depuis le presse-papiers (capture d'écran, image copiée, fichier copié dans l'Explorateur) ; réduction à une largeur maximale (400 px par défaut) ; vignette d'aperçu ; mention « [Image] » dans les listes.
- Images stockées chiffrées dans la configuration et incluses dans les exports `.fxe`.
- Nouveau sujet « Images » dans l'aide intégrée.

## 1.1.2 — 01/11/2026

- Correctif important : les abréviations pouvaient cesser de fonctionner alors que l'outil restait lancé. Windows retire en effet silencieusement un crochet clavier qui a tardé à répondre (PC très chargé, compilation, sortie de veille…).
  - Le thread du crochet tourne désormais en priorité maximale.
  - Chien de garde : une entrée brute clavier (Raw Input), indépendante du crochet, compte les frappes ; si 3 frappes réelles ne sont pas vues par le crochet, celui-ci est réinstallé automatiquement (contrôle chaque seconde). Événement noté dans le journal.
  - Réinstallation automatique à la sortie de veille.
  - Nouvelle entrée « Réactiver la détection clavier » dans le menu de l'icône.

## 1.1.1 — 01/11/2026

- Correctif : après une installation « pour tous les utilisateurs », la case « Démarrer avec Windows » restait grisée et non désactivable. Elle est maintenant toujours modifiable : la décocher désactive le démarrage automatique pour la session de l'utilisateur, sans droits administrateur (l'instance lancée au démarrage s'arrête aussitôt).

## 1.1.0 — 01/11/2026

### Sécurité
- Fichier de configuration chiffré (AES-256-GCM, clé interne au programme, détection d'altération) : `config.dat` remplace `config.json`, converti automatiquement puis supprimé.
- Exports chiffrés (`.fxe`) ; les anciens exports JSON restent importables.
- Mots de passe (textes secrets) : saisie masquée et confirmée, affichés uniquement sous forme de 8 points, jamais consultables ni modifiables après enregistrement (suppression puis recréation), toujours insérés par frappe simulée (jamais via le presse-papiers), exclus de la recherche, export optionnel.

### Ergonomie
- Liste « Mes textes » numérotée, lignes alternées blanc / bleu pâle.
- Boutons Enregistrer (vert) et Supprimer (orange).
- Nouveau raccourci global « Afficher Frappe Express » (Ctrl+Alt+F par défaut) : met la fenêtre au premier plan, ou la masque si elle y est déjà. La mini-fenêtre « Choisir un texte » reste disponible et désactivable.
- Aide intégrée à l'application (fenêtre native, sommaire, 14 sujets, illustrations) : plus de page HTML.

## 1.0.0 — 01/11/2026 — première version stable

Reprise complète du prototype « Rust Text Expander Pro 3.0 » (généré avec Gemini, non fonctionnel).

### Défauts du prototype corrigés
- Les frappes injectées par l'outil repassaient dans le crochet clavier, ce qui produisait un écho et un tampon corrompu : elles sont maintenant ignorées.
- Le mauvais nombre de retours arrière laissait le dernier caractère de l'abréviation : il est maintenant avalé.
- L'insertion se faisait depuis le crochet clavier lui-même, avec des verrous partagés avec l'interface : risque de blocage et de retrait silencieux du crochet par Windows.
- `ToUnicodeEx` cassait les touches mortes (^ ¨) dans toutes les applications.
- Les retours à la ligne n'étaient pas reproduits (caractère U+000A ignoré par la plupart des applications).
- `config.json` était écrit dans le dossier courant (Program Files, non modifiable).
- L'icône de notification n'apparaissait jamais (ressource absente) et fermer la fenêtre quittait l'application.
- L'interface `egui` alourdissait l'exécutable sans pouvoir fonctionner fenêtre masquée.

### Nouveautés
- Mini-fenêtre d'insertion (Ctrl+Alt+Espace, raccourci configurable) avec recherche, aperçu et positionnement sous le curseur.
- Insertion hybride : frappe Unicode, ou collage au-delà d'un seuil, avec sauvegarde et restauration complète du presse-papiers (exclu de l'historique Win+V).
- Variables `{date}`, `{heure}`, `{utilisateur}`, `{presse-papiers}`.
- Libellés, recherche, détection des abréviations qui se masquent, import / export JSON.
- Démarrage avec Windows en mode résident (HKCU ou HKLM selon l'installation), instance unique.
- Aide HTML intégrée (F1), journal d'erreurs, configuration protégée contre la corruption.
- Interface Win32 native en français, adaptée à la haute résolution, exécutable autonome.
- Installateur Inno Setup en français (utilisateur courant ou tous les utilisateurs) : nouvelle icône, splash screen au lancement, images d'assistant haute résolution ; compatible Inno Setup 6.4 à 7.1.
- Accepte les frappes du clavier visuel Windows et des outils d'accessibilité (seules les frappes de Frappe Express sont ignorées).
