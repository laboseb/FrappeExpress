// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Chiffrement des fichiers de Frappe Express.
//!
//! Algorithme : AES-256-GCM (chiffrement authentifié : toute modification du fichier est détectée).
//!
//! Deux clés :
//! - **clé personnelle** (configuration et exports personnels) : dérivée par HKDF-SHA256 d'un secret
//!   interne au programme et de l'**identifiant de sécurité (SID) du compte Windows** de la session.
//!   Le SID d'un compte Active Directory est le même sur tous les postes du domaine : un fichier
//!   personnel est donc lisible par ce compte sur n'importe quel PC, et par lui seul.
//! - **clé partagée** (exports partageables, sans mots de passe) : interne au programme, identique
//!   pour tous — c'est aussi la clé des versions 1.0 à 1.3, conservée pour relire leurs fichiers.
//!
//! Formats :
//!   "FXE2" | empreinte du compte (8 o) | nonce aléatoire (12 o) | données chiffrées + étiquette (16 o)
//!   "FXS1" | nonce (12 o) | données chiffrées + étiquette        (export partageable)
//!   "FXE1" | nonce (12 o) | données chiffrées + étiquette        (versions 1.0 à 1.3, lecture seule)
//! L'en-tête FXE2 (magie + empreinte) est authentifié : il ne peut pas être modifié sans détection.

use aes_gcm::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};

const MAGIC_USER: &[u8; 4] = b"FXE2";
const MAGIC_SHARED: &[u8; 4] = b"FXS1";
const MAGIC_LEGACY: &[u8; 4] = b"FXE1";
const ID_LEN: usize = 8;
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;

// Secret interne : OU exclusif de deux tableaux (il n'apparaît jamais tel quel dans le binaire).
const K1: [u8; 32] = [
    0x3a, 0x91, 0x5e, 0xc7, 0x08, 0x6b, 0xf2, 0x14, 0xad, 0x57, 0xe0, 0x29, 0x9c, 0x43, 0x7f, 0xb6,
    0x61, 0xd8, 0x0e, 0xa5, 0x33, 0xfa, 0x4c, 0x97, 0x2b, 0xe6, 0x75, 0x1d, 0xc0, 0x88, 0x5a, 0x0f,
];
const K2: [u8; 32] = [
    0x7c, 0x24, 0xb3, 0x58, 0xe9, 0x01, 0x6d, 0xa2, 0x45, 0xfe, 0x13, 0x8a, 0x37, 0xd0, 0x6c, 0x99,
    0x0b, 0x52, 0xc4, 0x7e, 0xa1, 0x36, 0xdf, 0x48, 0x93, 0x1a, 0xbc, 0x67, 0x2e, 0xf5, 0x04, 0xd1,
];

/// Nature d'un fichier chiffré.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Clé personnelle (compte Windows)
    User,
    /// Clé partagée (export partageable)
    Shared,
    /// Ancien format (1.0 à 1.3)
    Legacy,
}

#[derive(Debug, PartialEq)]
pub enum DecryptError {
    /// Données non chiffrées par Frappe Express
    NotEncrypted,
    /// Fichier personnel d'un autre compte Windows
    OtherAccount,
    /// Fichier altéré ou illisible
    Corrupted,
}

impl std::fmt::Display for DecryptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            DecryptError::NotEncrypted => "format non reconnu",
            DecryptError::OtherAccount => "fichier personnel d'un autre compte Windows",
            DecryptError::Corrupted => "fichier altéré ou illisible",
        })
    }
}

fn internal_secret() -> [u8; 32] {
    let mut k = [0u8; 32];
    for i in 0..32 {
        k[i] = K1[i] ^ K2[i] ^ (i as u8).wrapping_mul(0x9d);
    }
    k
}

fn cipher_from(mut k: [u8; 32]) -> Aes256Gcm {
    let c = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&k));
    k.iter_mut().for_each(|b| *b = 0);
    c
}

fn shared_cipher() -> Aes256Gcm {
    cipher_from(internal_secret())
}

/// Clé personnelle : HKDF-SHA256(secret interne, sel fixe, info = SID du compte).
fn user_key(sid: &str) -> [u8; 32] {
    let mut ikm = internal_secret();
    let hk = Hkdf::<Sha256>::new(Some(b"FrappeExpress/cle-compte/v2"), &ikm);
    let mut okm = [0u8; 32];
    hk.expand(sid.as_bytes(), &mut okm).expect("longueur HKDF valide");
    ikm.iter_mut().for_each(|b| *b = 0);
    okm
}

/// Empreinte non secrète du compte (permet d'indiquer « autre compte » plutôt que « fichier altéré »).
fn account_id(sid: &str) -> [u8; ID_LEN] {
    let mut h = Sha256::new();
    h.update(b"FrappeExpress/empreinte-compte/v2\0");
    h.update(sid.as_bytes());
    let d = h.finalize();
    let mut out = [0u8; ID_LEN];
    out.copy_from_slice(&d[..ID_LEN]);
    out
}

// ---------------------------------------------------------------- Identité Windows
/// SID du compte de la session (ex. S-1-5-21-…-1234), mis en cache.
#[cfg(windows)]
pub fn current_sid() -> String {
    use std::sync::OnceLock;
    static SID: OnceLock<String> = OnceLock::new();
    SID.get_or_init(|| unsafe { read_sid() }.unwrap_or_else(|| {
        // Repli (ne devrait pas arriver) : identité textuelle de la session
        format!(
            "{}\\{}",
            std::env::var("USERDOMAIN").unwrap_or_default(),
            std::env::var("USERNAME").unwrap_or_default()
        )
        .to_lowercase()
    }))
    .clone()
}

#[cfg(windows)]
unsafe fn read_sid() -> Option<String> {
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, HANDLE};
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let mut token: HANDLE = std::ptr::null_mut();
    if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
        return None;
    }
    let mut buf = vec![0u8; 256];
    let mut len = 0u32;
    let ok = GetTokenInformation(token, TokenUser, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut len) != 0;
    CloseHandle(token);
    if !ok {
        return None;
    }
    let tu = &*(buf.as_ptr() as *const TOKEN_USER);
    let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
    if ConvertSidToStringSidW(tu.User.Sid, &mut p) == 0 || p.is_null() {
        return None;
    }
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
    LocalFree(p as _);
    Some(s)
}

#[cfg(not(windows))]
pub fn current_sid() -> String {
    "S-1-5-21-0-0-0-1000".into()
}

/// Nom du compte de la session (affichage seulement), ex. DOMAINE\jdupont.
pub fn current_account_name() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    match std::env::var("USERDOMAIN") {
        Ok(d) if !d.is_empty() => format!("{}\\{}", d, user),
        _ => user,
    }
}

// ---------------------------------------------------------------- Chiffrement
fn encrypt_user_with(plain: &[u8], sid: &str) -> Result<Vec<u8>, String> {
    let id = account_id(sid);
    let mut header = Vec::with_capacity(4 + ID_LEN);
    header.extend_from_slice(MAGIC_USER);
    header.extend_from_slice(&id);
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ct = cipher_from(user_key(sid))
        .encrypt(&nonce, Payload { msg: plain, aad: &header })
        .map_err(|_| "échec du chiffrement".to_string())?;
    let mut out = header;
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Chiffrement personnel (compte Windows de la session).
pub fn encrypt_user(plain: &[u8]) -> Result<Vec<u8>, String> {
    encrypt_user_with(plain, &current_sid())
}

/// Chiffrement partagé (export partageable, lisible par tout utilisateur de Frappe Express).
pub fn encrypt_shared(plain: &[u8]) -> Result<Vec<u8>, String> {
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ct = shared_cipher().encrypt(&nonce, plain).map_err(|_| "échec du chiffrement".to_string())?;
    let mut out = Vec::with_capacity(4 + NONCE_LEN + ct.len());
    out.extend_from_slice(MAGIC_SHARED);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Indique si des octets sont dans un format chiffré Frappe Express (quel qu'il soit).
pub fn is_encrypted(data: &[u8]) -> bool {
    data.len() >= 4 && (&data[..4] == MAGIC_USER || &data[..4] == MAGIC_SHARED || &data[..4] == MAGIC_LEGACY)
}

fn decrypt_with(data: &[u8], sid: &str) -> Result<(Vec<u8>, Kind), DecryptError> {
    if data.len() < 4 {
        return Err(DecryptError::NotEncrypted);
    }
    match &data[..4] {
        m if m == MAGIC_USER => {
            if data.len() < 4 + ID_LEN + NONCE_LEN + TAG_LEN {
                return Err(DecryptError::Corrupted);
            }
            let header = &data[..4 + ID_LEN];
            if data[4..4 + ID_LEN] != account_id(sid) {
                return Err(DecryptError::OtherAccount);
            }
            let nonce = Nonce::from_slice(&data[4 + ID_LEN..4 + ID_LEN + NONCE_LEN]);
            cipher_from(user_key(sid))
                .decrypt(nonce, Payload { msg: &data[4 + ID_LEN + NONCE_LEN..], aad: header })
                .map(|p| (p, Kind::User))
                .map_err(|_| DecryptError::Corrupted)
        }
        m if m == MAGIC_SHARED || m == MAGIC_LEGACY => {
            if data.len() < 4 + NONCE_LEN + TAG_LEN {
                return Err(DecryptError::Corrupted);
            }
            let nonce = Nonce::from_slice(&data[4..4 + NONCE_LEN]);
            let kind = if m == MAGIC_SHARED { Kind::Shared } else { Kind::Legacy };
            shared_cipher().decrypt(nonce, &data[4 + NONCE_LEN..]).map(|p| (p, kind)).map_err(|_| DecryptError::Corrupted)
        }
        _ => Err(DecryptError::NotEncrypted),
    }
}

/// Déchiffre un fichier Frappe Express, quel que soit son format.
pub fn decrypt_any(data: &[u8]) -> Result<(Vec<u8>, Kind), DecryptError> {
    decrypt_with(data, &current_sid())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SID_A: &str = "S-1-5-21-1111111111-2222222222-3333333333-1104";
    const SID_B: &str = "S-1-5-21-1111111111-2222222222-3333333333-1105";

    #[test]
    fn personnel_aller_retour() {
        let c = encrypt_user_with("Bonjour, été 🔐".as_bytes(), SID_A).unwrap();
        assert_eq!(&c[..4], b"FXE2");
        assert!(!c.windows(7).any(|w| w == b"Bonjour"));
        let (p, k) = decrypt_with(&c, SID_A).unwrap();
        assert_eq!(p, "Bonjour, été 🔐".as_bytes());
        assert_eq!(k, Kind::User);
    }

    #[test]
    fn autre_compte_refuse() {
        let c = encrypt_user_with(b"secret", SID_A).unwrap();
        assert_eq!(decrypt_with(&c, SID_B), Err(DecryptError::OtherAccount));
    }

    #[test]
    fn cles_differentes_par_compte() {
        assert_ne!(user_key(SID_A), user_key(SID_B));
        assert_eq!(user_key(SID_A), user_key(SID_A)); // même compte = même clé, sur tout poste
        assert_ne!(user_key(SID_A), internal_secret());
    }

    #[test]
    fn en_tete_authentifie() {
        // Remplacer l'empreinte par celle d'un autre compte ne suffit pas à déchiffrer
        let mut c = encrypt_user_with(b"secret", SID_A).unwrap();
        c[4..12].copy_from_slice(&account_id(SID_B));
        assert_eq!(decrypt_with(&c, SID_B), Err(DecryptError::Corrupted));
        let mut c2 = encrypt_user_with(b"secret", SID_A).unwrap();
        let n = c2.len() - 1;
        c2[n] ^= 1;
        assert_eq!(decrypt_with(&c2, SID_A), Err(DecryptError::Corrupted));
    }

    #[test]
    fn partage_et_ancien_format() {
        let s = encrypt_shared(b"commun").unwrap();
        assert_eq!(decrypt_with(&s, SID_B).unwrap(), (b"commun".to_vec(), Kind::Shared));
        // Fichier 1.0-1.3 (FXE1) : même clé interne, relu pour migration
        let mut legacy = s.clone();
        legacy[..4].copy_from_slice(b"FXE1");
        assert_eq!(decrypt_with(&legacy, SID_A).unwrap().1, Kind::Legacy);
        assert_eq!(decrypt_with(b"{\"json\":1}", SID_A), Err(DecryptError::NotEncrypted));
    }

    #[test]
    fn nonce_different() {
        assert_ne!(encrypt_user_with(b"x", SID_A).unwrap(), encrypt_user_with(b"x", SID_A).unwrap());
    }
}
