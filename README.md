<p align="center"><img src="res/logo_complet.png" alt="Frappe Express" width="360"></p>

# Frappe Express

**L'efficacité au bout des doigts** : insertion de textes prédéfinis au curseur, dans toutes les applications Windows.

Outil natif Win32 écrit en Rust, pour Windows 10 et 11.

## Télécharger

- **Installateur Windows** : page [Releases](../../releases/latest), fichier `FrappeExpress-Setup-2.2.5.exe`
- **Version actuelle : 2.2.5** (historique dans [HISTORIQUE.md](HISTORIQUE.md))
- **Mode d'emploi (PDF)** : [livrables/FrappeExpress-Mode-emploi.pdf](livrables/FrappeExpress-Mode-emploi.pdf)
- **Sources** : bouton vert **Code**, puis **Download ZIP**.

## Fonctions principales

- Abréviations déclenchées à la frappe (préfixe configurable) ou par la mini-fenêtre de recherche ; liste triable A-Z / Z-A par abréviation ou libellé.
- Textes mis en forme (gras, couleurs, surlignage…), police propre à chaque texte, image avant ou après le texte, variables `{date}`, `{heure}`, `{utilisateur}`, `{presse-papiers}`.
- **Valeurs secrètes** : insérées uniquement dans un champ « mot de passe » masqué (Win32, UI Automation, MSAA), avec analyse en direct du champ actif ; abréviation masquée en option (secret parfait).
- Thème clair ou sombre, fenêtre Paramètres, aide intégrée et mode d'emploi PDF.
- Installateur Inno Setup (pour l'utilisateur ou pour tous les utilisateurs).

## Compiler

Prérequis : [Rust](https://rustup.rs) avec les outils de compilation Visual Studio (C++), et Inno Setup 6.4 à 7.x.

```
build_all.cmd
```

Le script lance les tests, compile `FrappeExpress.exe` et génère l'installateur dans `dist\`.
Le numéro de version se change uniquement dans `Cargo.toml`.

## Contenu

| Dossier / fichier | Rôle |
|---|---|
| `src/` | Code source Rust |
| `res/` | Logo, icône, splash screen, images de l'installateur, manifeste |
| `res/aide/` | Illustrations de l'aide intégrée |
| `outils/documentation/` | Scripts Python qui génèrent les illustrations et le mode d'emploi PDF |
| `livrables/` | Mode d'emploi PDF |
| `setup.iss` | Script Inno Setup |
| `LICENSE` | Texte de la licence GNU GPL v3 |
| `HISTORIQUE.md` | Historique des versions |
| `LISEZMOI.txt` | Notice détaillée (compilation, installation) |

## Licence

© Nov. 2026 S. BAILLEUL — Distribué sous licence GNU GPL v3 ou ultérieure (GPL-3.0-or-later).
Texte complet dans [LICENSE](LICENSE). Logiciel fourni sans aucune garantie.
