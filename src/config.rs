// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Configuration persistante, chiffrée : %APPDATA%\FrappeExpress\config.dat
//! (l'ancien fichier en clair config.json de la 1.0 est migré puis supprimé automatiquement).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::crypto;
use crate::picture::ImageData;
use crate::rich::{self, Span};
use crate::util::data_dir;

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;

pub const MAX_ABBR_LEN: usize = 30;
pub const MAX_PREFIX_LEN: usize = 5;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Snippet {
    pub abreviation: String,
    pub libelle: String,
    pub texte: String,
    /// Mot de passe : jamais réaffiché après enregistrement, toujours inséré par frappe.
    #[serde(rename = "mot_de_passe")]
    pub secret: bool,
    /// Image associée (facultative), collée avec le texte en un seul geste.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageData>,
    /// Image placée avant le texte (sinon après).
    pub image_avant: bool,
    /// Nombre d'insertions (statistique simple, plafonnée à 9999, remise à zéro à la demande).
    pub utilisations: u32,
    /// Texte mis en forme (segments). Absent : texte brut. Le champ `texte` reste toujours
    /// le texte brut équivalent (recherche, repli quand l'application cible refuse la mise en forme).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mise_en_forme: Option<Vec<Span>>,
    /// Appuyer sur Entrée après l'insertion (validation d'un formulaire, d'une connexion…).
    pub entree_finale: bool,
    /// Police propre à ce texte (None : police du collage enrichi). Version 2.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub police: Option<rich::Font>,
    /// Mot de passe utilisable hors d'un champ masqué (console, bureau à distance…).
    /// Par défaut (false), un mot de passe n'est inséré que dans un champ « mot de passe ». Version 2.0.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hors_champ_masque: bool,
    /// Valeur secrète dont l'abréviation n'est jamais réaffichée (« secret parfait ») :
    /// seul le libellé reste visible, l'utilisateur tape l'abréviation de mémoire. Version 2.2.4.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub abrev_masquee: bool,
}

/// Affichage d'une abréviation masquée.
pub const ABBR_MASK: &str = "●●●●●●";

/// Clé de tri alphabétique : minuscules, accents ignorés (é = e, ç = c…).
pub fn sort_key(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'œ' => 'o',
            'æ' => 'a',
            c => c,
        })
        .collect()
}

/// Valeur maximale du compteur d'usage.
pub const MAX_UTILISATIONS: u32 = 9999;

impl Snippet {
    /// Abréviation masquée (seulement pour une valeur secrète).
    pub fn abbr_hidden(&self) -> bool {
        self.secret && self.abrev_masquee
    }

    /// Abréviation telle qu'elle peut être affichée (masquée si besoin), préfixe compris.
    pub fn shown_abbr(&self, prefix: &str) -> String {
        if self.abbr_hidden() {
            format!("{}{}", prefix, ABBR_MASK)
        } else {
            format!("{}{}", prefix, self.abreviation)
        }
    }

    pub fn has_image(&self) -> bool {
        self.image.is_some() && !self.secret
    }

    /// Texte mis en forme : segments mis en forme ou police propre (jamais pour un mot de passe).
    pub fn is_formatted(&self) -> bool {
        !self.secret && (self.police.is_some() || self.has_styled_spans())
    }

    /// Au moins un segment porte une mise en forme (gras, couleur…).
    pub fn has_styled_spans(&self) -> bool {
        !self.secret && self.mise_en_forme.as_deref().map(rich::is_formatted).unwrap_or(false)
    }

    /// Police de base à l'insertion : la sienne, sinon celle du collage enrichi.
    pub fn font(&self, default: &rich::Font) -> rich::Font {
        self.police.as_ref().map(|f| f.sanitized()).unwrap_or_else(|| default.clone())
    }

    /// Segments à insérer (un seul segment brut si le texte n'est pas mis en forme).
    pub fn spans(&self) -> Vec<Span> {
        match &self.mise_en_forme {
            Some(v) if self.has_styled_spans() => v.clone(),
            _ => vec![Span::plain(&self.texte)],
        }
    }

    /// Compte une insertion (sans dépasser 9999).
    pub fn count_use(&mut self) {
        self.utilisations = (self.utilisations + 1).min(MAX_UTILISATIONS);
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    /// Version du format de fichier.
    pub format: u32,
    /// Caractère(s) à taper avant l'abréviation (ex. « ; »).
    pub prefixe: String,
    /// Raccourci global « Choisir un texte » (mini-fenêtre) : touche virtuelle (0 = désactivé).
    pub raccourci_touche: u32,
    /// Modificateurs de ce raccourci (MOD_ALT | MOD_CONTROL | MOD_SHIFT).
    pub raccourci_modificateurs: u32,
    /// Raccourci global « Afficher Frappe Express » : touche virtuelle (0 = désactivé).
    pub raccourci_fenetre_touche: u32,
    pub raccourci_fenetre_modificateurs: u32,
    /// Au-delà de ce nombre de caractères, le texte est collé via le presse-papiers (0 = toujours frappé).
    pub seuil_collage: usize,
    /// Délai (ms) avant restauration du presse-papiers après un collage.
    pub delai_collage_ms: u32,
    /// Expansion automatique des abréviations active.
    pub expansion_active: bool,
    /// Démarrage automatique désactivé pour cet utilisateur (y compris quand l'installateur
    /// l'a activé pour tous les utilisateurs) : l'instance lancée avec /tray s'arrête aussitôt.
    pub demarrage_auto_desactive: bool,
    /// Afficher les marques de mise en page (¶ · →) dans la zone de texte de l'éditeur.
    pub marques_visibles: bool,
    /// Police et taille du collage enrichi (texte mis en forme, texte accompagnant une image).
    pub police_collage: String,
    pub taille_collage: u16,
    /// Thème de l'interface : 0 = comme Windows, 1 = clair, 2 = sombre. Version 2.0.
    pub theme: u8,
    /// En thème sombre : zone de texte de l'éditeur sombre (sinon « page claire »). Version 2.0.
    pub page_sombre: bool,
    /// Tri de la liste (2.2.4) : 0 abréviation A-Z, 1 abréviation Z-A, 2 libellé A-Z,
    /// 3 libellé Z-A, 4 usages décroissants.
    pub tri: u8,
    /// Position et taille de la fenêtre principale (pixels écran), mémorisées. Version 2.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fenetre: Option<Placement>,
    pub textes: Vec<Snippet>,
}

/// Position mémorisée de la fenêtre principale.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub largeur: i32,
    pub hauteur: i32,
    pub agrandie: bool,
}

impl Default for Config {
    fn default() -> Self {
        let s = |a: &str, l: &str, t: &str| Snippet {
            abreviation: a.into(),
            libelle: l.into(),
            texte: t.into(),
            ..Default::default()
        };
        let mut c = Config {
            format: 2,
            prefixe: ";".into(),
            raccourci_touche: 0x20, // Espace
            raccourci_modificateurs: MOD_CONTROL | MOD_ALT,
            raccourci_fenetre_touche: 0x46, // F
            raccourci_fenetre_modificateurs: MOD_CONTROL | MOD_ALT,
            seuil_collage: 300,
            delai_collage_ms: 400,
            expansion_active: true,
            demarrage_auto_desactive: false,
            police_collage: "Calibri".into(),
            taille_collage: 11,
            marques_visibles: false,
            theme: 0,
            page_sombre: false,
            tri: 0,
            fenetre: None,
            textes: vec![
                s("bjr", "Formule d'ouverture", "Bonjour,\n\n"),
                s("cdt", "Formule de politesse", "Cordialement,\n\n{utilisateur}"),
                s("date", "Date du jour", "{date}"),
                s("heure", "Heure actuelle", "{heure}"),
                s(
                    "adr",
                    "Adresse postale (exemple à personnaliser)",
                    "Service ...\n12 rue de l'Exemple\n00000 Ville",
                ),
            ],
        };
        c.sort();
        c
    }
}

impl Config {
    pub fn paste_font(&self) -> rich::Font {
        rich::Font { nom: self.police_collage.clone(), taille: self.taille_collage }.sanitized()
    }

    /// Ordre de rangement : par abréviation ; les abréviations masquées en dernier, rangées
    /// par libellé (leur position ne trahit ainsi rien de l'abréviation).
    pub fn sort(&mut self) {
        self.textes.sort_by_key(|s| {
            if s.abbr_hidden() {
                (true, sort_key(&s.libelle), s.abreviation.to_lowercase())
            } else {
                (false, s.abreviation.to_lowercase(), String::new())
            }
        });
    }

    /// Index d'une abréviation (comparaison insensible à la casse).
    pub fn find(&self, abbr: &str) -> Option<usize> {
        let a = abbr.to_lowercase();
        self.textes.iter().position(|s| s.abreviation.to_lowercase() == a)
    }
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.dat")
}

fn legacy_path() -> PathBuf {
    data_dir().join("config.json")
}

/// Résultat du chargement : configuration + éventuel avertissement à afficher.
pub fn load() -> (Config, Option<String>) {
    let path = config_path();
    if let Ok(bytes) = std::fs::read(&path) {
        let parsed = match crypto::decrypt_any(&bytes) {
            Ok((plain, kind)) => serde_json::from_slice::<Config>(&plain).map(|c| (c, kind)).map_err(|e| e.to_string()),
            Err(crypto::DecryptError::OtherAccount) => {
                // Fichier d'un autre compte Windows (profil copié…) : mis de côté, jamais écrasé
                let aside = path.with_extension("dat.autre-compte");
                let _ = std::fs::rename(&path, &aside);
                let c = Config::default();
                let _ = save(&c);
                return (
                    c,
                    Some(format!(
                        "Le fichier de configuration trouvé appartient à un autre compte Windows : \
                         il ne peut être lu que par ce compte.\n\n\
                         Il a été mis de côté sous :\n{}\n\n\
                         Une configuration vierge a été créée pour votre compte ({}).",
                        aside.display(),
                        crypto::current_account_name()
                    )),
                );
            }
            Err(e) => Err(e.to_string()),
        };
        return match parsed {
            Ok((mut c, kind)) => {
                sanitize(&mut c);
                if kind != crypto::Kind::User {
                    // Versions 1.1 à 1.3 : réenregistrement avec la clé du compte Windows
                    if save(&c).is_ok() {
                        crate::util::log_line("Configuration convertie au chiffrement par compte Windows.");
                    }
                }
                (c, None)
            }
            Err(e) => {
                let backup = path.with_extension("dat.corrompu");
                let _ = std::fs::copy(&path, &backup);
                let c = Config::default();
                let _ = save(&c);
                (
                    c,
                    Some(format!(
                        "Le fichier de configuration était illisible ({}).\n\n\
                         Une copie a été conservée sous :\n{}\n\n\
                         La configuration par défaut a été rétablie.",
                        e,
                        backup.display()
                    )),
                )
            }
        };
    }
    // Migration depuis la version 1.0 (fichier JSON en clair)
    let legacy = legacy_path();
    if let Ok(data) = std::fs::read_to_string(&legacy) {
        if let Ok(mut c) = serde_json::from_str::<Config>(data.trim_start_matches('\u{feff}')) {
            sanitize(&mut c);
            c.format = 2;
            if save(&c).is_ok() {
                let _ = std::fs::remove_file(&legacy);
                let _ = std::fs::remove_file(legacy.with_extension("json.tmp"));
                crate::util::log_line("Configuration 1.0 migrée vers le format chiffré.");
            }
            return (c, None);
        }
    }
    let c = Config::default();
    let _ = save(&c);
    (c, None)
}

/// Corrige les valeurs incohérentes.
fn sanitize(c: &mut Config) {
    c.prefixe = c.prefixe.chars().filter(|ch| !ch.is_whitespace()).take(MAX_PREFIX_LEN).collect();
    if c.prefixe.is_empty() {
        c.prefixe = ";".into();
    }
    c.delai_collage_ms = c.delai_collage_ms.clamp(100, 5000);
    c.textes.retain(|s| !s.abreviation.trim().is_empty());
    if c.theme > 2 {
        c.theme = 0;
    }
    if c.tri > 4 {
        c.tri = 0;
    }
    for s in c.textes.iter_mut() {
        s.abreviation = s.abreviation.chars().filter(|ch| !ch.is_whitespace()).take(MAX_ABBR_LEN).collect();
        if s.secret {
            // Un mot de passe n'a jamais d'image, de mise en forme ni de police propre
            s.image = None;
            s.mise_en_forme = None;
            s.police = None;
        } else {
            s.hors_champ_masque = false;
            s.abrev_masquee = false;
            s.police = s.police.as_ref().map(|f| f.sanitized());
        }
    }
    // Doublons : on conserve la première occurrence
    let mut seen = std::collections::HashSet::new();
    c.textes.retain(|s| seen.insert(s.abreviation.to_lowercase()));
    c.sort();
}

/// Écriture atomique et chiffrée (fichier temporaire puis renommage).
pub fn save(c: &Config) -> Result<(), String> {
    let path = config_path();
    let tmp = path.with_extension("dat.tmp");
    let data = serde_json::to_vec(c).map_err(|e| e.to_string())?;
    let enc = crypto::encrypt_user(&data)?;
    std::fs::write(&tmp, enc).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct ExportFile {
    application: String,
    version: String,
    textes: Vec<Snippet>,
}

/// Export chiffré (.fxe).
/// - personnel : clé du compte Windows (lisible par ce compte seul, sur tout poste du domaine) ;
/// - partageable : clé commune, lisible par tous — les mots de passe en sont toujours exclus.
pub fn export_to(path: &str, textes: &[Snippet], personal: bool) -> Result<(), String> {
    let list: Vec<Snippet> = textes.iter().filter(|t| personal || !t.secret).cloned().collect();
    let f = ExportFile {
        application: "Frappe Express".into(),
        version: crate::util::APP_VERSION.into(),
        textes: list,
    };
    let data = serde_json::to_vec(&f).map_err(|e| e.to_string())?;
    let enc = if personal { crypto::encrypt_user(&data)? } else { crypto::encrypt_shared(&data)? };
    std::fs::write(path, enc).map_err(|e| e.to_string())
}

/// Lit un export (.fxe personnel ou partageable, export des versions 1.1 à 1.3, ou JSON 1.0).
pub fn import_from(path: &str) -> Result<Vec<Snippet>, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let plain = if crypto::is_encrypted(&bytes) {
        match crypto::decrypt_any(&bytes) {
            Ok((p, _)) => p,
            Err(crypto::DecryptError::OtherAccount) => {
                return Err(format!(
                    "ce fichier est un export personnel d'un autre compte Windows : il ne peut être importé \
                     que par le compte qui l'a créé. Vous êtes connecté avec le compte {}",
                    crypto::current_account_name()
                ))
            }
            Err(e) => return Err(e.to_string()),
        }
    } else {
        bytes
    };
    let text = String::from_utf8(plain).map_err(|_| "format invalide".to_string())?;
    #[derive(Deserialize)]
    struct AnyFile {
        #[serde(default)]
        textes: Vec<Snippet>,
    }
    let f: AnyFile = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("format invalide : {}", e))?;
    let list: Vec<Snippet> = f
        .textes
        .into_iter()
        .map(|mut s| {
            s.abreviation = s.abreviation.chars().filter(|c| !c.is_whitespace()).take(MAX_ABBR_LEN).collect();
            if s.secret {
                s.image = None;
                s.mise_en_forme = None;
                s.police = None;
            } else {
                s.hors_champ_masque = false;
                s.police = s.police.as_ref().map(|f| f.sanitized());
            }
            s
        })
        .filter(|s| !s.abreviation.is_empty() && (!s.texte.is_empty() || s.image.is_some()))
        .collect();
    if list.is_empty() {
        return Err("aucun texte trouvé dans ce fichier".into());
    }
    Ok(list)
}

/// Fusionne une liste importée : ajoute les nouveaux, remplace ceux de même abréviation.
/// Renvoie (ajoutés, remplacés).
pub fn merge(c: &mut Config, list: Vec<Snippet>) -> (usize, usize) {
    let (mut added, mut replaced) = (0, 0);
    for s in list {
        match c.find(&s.abreviation) {
            Some(i) => {
                c.textes[i] = s;
                replaced += 1;
            }
            None => {
                c.textes.push(s);
                added += 1;
            }
        }
    }
    c.sort();
    (added, replaced)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaut_trie_et_unique() {
        let c = Config::default();
        let mut v: Vec<_> = c.textes.iter().map(|s| s.abreviation.clone()).collect();
        let sorted = { let mut x = v.clone(); x.sort(); x };
        assert_eq!(v, sorted);
        v.dedup();
        assert_eq!(v.len(), c.textes.len());
    }

    #[test]
    fn sanitize_doublons_espaces() {
        let mut c = Config::default();
        c.textes.push(Snippet { abreviation: "B JR".into(), texte: "x".into(), ..Default::default() });
        c.textes.push(Snippet { abreviation: "  ".into(), texte: "x".into(), ..Default::default() });
        c.prefixe = " ;; ".into();
        c.delai_collage_ms = 10;
        sanitize(&mut c);
        assert_eq!(c.prefixe, ";;");
        assert_eq!(c.delai_collage_ms, 100);
        assert_eq!(c.textes.iter().filter(|s| s.abreviation.to_lowercase() == "bjr").count(), 1);
        assert!(c.textes.iter().all(|s| !s.abreviation.is_empty()));
    }

    #[test]
    fn fusion() {
        let mut c = Config::default();
        let n = c.textes.len();
        let (a, r) = merge(
            &mut c,
            vec![
                Snippet { abreviation: "BJR".into(), libelle: "x".into(), texte: "Salut".into(), ..Default::default() },
                Snippet { abreviation: "nouveau".into(), texte: "N".into(), ..Default::default() },
            ],
        );
        assert_eq!((a, r), (1, 1));
        assert_eq!(c.textes.len(), n + 1);
        assert_eq!(c.textes[c.find("bjr").unwrap()].texte, "Salut");
    }

    #[test]
    fn json_partiel_accepte() {
        let c: Config = serde_json::from_str(r#"{"prefixe":"!","textes":[{"abreviation":"a","texte":"b"}]}"#).unwrap();
        assert_eq!(c.prefixe, "!");
        assert_eq!(c.seuil_collage, 300);
        assert_eq!(c.textes[0].libelle, "");
    }

    #[test]
    fn secret_serialise_et_chiffre() {
        let mut c = Config::default();
        c.textes.push(Snippet { abreviation: "mdp".into(), texte: "S3cr3t!".into(), secret: true, ..Default::default() });
        let json = serde_json::to_vec(&c).unwrap();
        assert!(String::from_utf8_lossy(&json).contains("\"mot_de_passe\":true"));
        let enc = crypto::encrypt_user(&json).unwrap();
        assert!(!enc.windows(7).any(|w| w == b"S3cr3t!"));
        let back: Config = serde_json::from_slice(&crypto::decrypt_any(&enc).unwrap().0).unwrap();
        assert!(back.textes.iter().any(|s| s.secret && s.texte == "S3cr3t!"));
    }

    #[test]
    fn ancien_format_sans_champs_nouveaux() {
        let c: Config = serde_json::from_str(r#"{"prefixe":";","textes":[{"abreviation":"a","libelle":"","texte":"b"}]}"#).unwrap();
        assert!(!c.textes[0].secret);
        assert_eq!(c.raccourci_fenetre_touche, 0x46);
    }

    #[test]
    fn abreviation_masquee_et_tri() {
        let mut c = Config::default();
        c.textes.clear();
        c.textes.push(Snippet { abreviation: "zz".into(), texte: "x".into(), ..Default::default() });
        c.textes.push(Snippet { abreviation: "aa".into(), libelle: "Banque".into(), texte: "s".into(), secret: true, abrev_masquee: true, ..Default::default() });
        c.textes.push(Snippet { abreviation: "mm".into(), texte: "y".into(), abrev_masquee: true, ..Default::default() });
        sanitize(&mut c);
        // Un texte ordinaire ne peut pas avoir d'abréviation masquée
        assert!(!c.textes[c.find("mm").unwrap()].abrev_masquee);
        // L'abréviation masquée est rangée en dernier, quelle que soit sa valeur
        assert_eq!(c.textes.last().unwrap().abreviation, "aa");
        let t = &c.textes[c.find("aa").unwrap()];
        assert_eq!(t.shown_abbr(";"), format!(";{}", ABBR_MASK));
        assert!(!t.shown_abbr(";").contains("aa"));
        assert_eq!(c.textes[c.find("zz").unwrap()].shown_abbr(";"), ";zz");
        let json = serde_json::to_string(&c).unwrap();
        let back: Config = serde_json::from_str(&json).unwrap();
        assert!(back.textes[back.find("aa").unwrap()].abrev_masquee);
        assert_eq!(sort_key("Élève Ça"), "eleve ca");
    }

    #[test]
    fn police_propre_et_options_2_0() {
        let mut t = Snippet { abreviation: "a".into(), texte: "b".into(), ..Default::default() };
        let def = rich::Font::default();
        assert!(!t.is_formatted());
        assert_eq!(t.font(&def), def);
        t.police = Some(rich::Font { nom: "Arial".into(), taille: 14 });
        assert!(t.is_formatted());
        assert_eq!(t.font(&def).nom, "Arial");
        t.police = Some(rich::Font { nom: " ".into(), taille: 200 });
        assert_eq!(t.font(&def), def);
        // Fichier 1.4 : champs 2.0 absents
        let c: Config = serde_json::from_str(r#"{"textes":[{"abreviation":"m","texte":"x","mot_de_passe":true}]}"#).unwrap();
        assert!(!c.textes[0].hors_champ_masque);
        assert!(c.textes[0].police.is_none());
        assert_eq!(c.theme, 0);
        // Un mot de passe ne garde ni police ni image
        let mut c = Config::default();
        c.textes.push(Snippet { abreviation: "p".into(), texte: "x".into(), secret: true, police: Some(def.clone()), ..Default::default() });
        c.textes.push(Snippet { abreviation: "q".into(), texte: "x".into(), hors_champ_masque: true, ..Default::default() });
        c.theme = 9;
        sanitize(&mut c);
        assert!(c.textes[c.find("p").unwrap()].police.is_none());
        assert!(!c.textes[c.find("q").unwrap()].hors_champ_masque);
        assert_eq!(c.theme, 0);
    }

    #[test]
    fn compteur_plafonne() {
        let mut t = Snippet { abreviation: "a".into(), texte: "b".into(), utilisations: 9998, ..Default::default() };
        t.count_use();
        t.count_use();
        assert_eq!(t.utilisations, MAX_UTILISATIONS);
        let c: Config = serde_json::from_str(r#"{"textes":[{"abreviation":"a","texte":"b"}]}"#).unwrap();
        assert_eq!(c.textes[0].utilisations, 0);
    }
}
