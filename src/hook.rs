// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Crochet clavier bas niveau (WH_KEYBOARD_LL) exécuté dans un thread dédié.
//!
//! Principes retenus (corrections du prototype) :
//! - le crochet ne fait AUCUNE insertion lui-même : il détecte l'abréviation, avale la
//!   dernière touche et poste un message à la fenêtre principale, qui injecte le texte ;
//! - les frappes injectées par Frappe Express (marquées INJECT_TAG) sont ignorées ; celles
//!   d'autres sources (clavier visuel, outils d'accessibilité, lecteurs) restent prises en compte ;
//! - ToUnicodeEx est appelé avec le drapeau 0x4 pour ne pas casser les touches mortes
//!   (^ ¨ ` ~ du clavier AZERTY) ;
//! - aucun verrou bloquant : si la liste des déclencheurs est en cours de mise à jour,
//!   la frappe est simplement laissée passer (le système retire les crochets trop lents) ;
//! - auto-réparation (1.1.2) : Windows retire silencieusement un crochet qui a tardé à répondre
//!   (PC très chargé, sortie de veille…). Le thread du crochet tourne en priorité maximale, compte
//!   les frappes reçues, et peut être réinstallé à chaud (chien de garde de la fenêtre principale).

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, RwLock};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThread, GetCurrentThreadId, SetThreadPriority};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, ToUnicodeEx,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, PostMessageW,
    PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, LLKHF_INJECTED,
    MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

/// Message posté à la fenêtre principale : wParam = index du texte,
/// lParam = nb de retours arrière (16 bits bas) | génération de la liste des déclencheurs (16 bits hauts).
pub const WM_APP_EXPAND: u32 = 0x8000 + 10;
/// Marqueur posé dans dwExtraInfo de chaque frappe injectée par Frappe Express (« FEXP »).
pub const INJECT_TAG: usize = 0x4645_5850;

pub struct Trigger {
    /// Préfixe + abréviation, en minuscules.
    pub chars: Vec<char>,
    pub index: usize,
}

pub static TRIGGERS: RwLock<Vec<Trigger>> = RwLock::new(Vec::new());
pub static ENABLED: AtomicBool = AtomicBool::new(true);
pub static TARGET_HWND: AtomicIsize = AtomicIsize::new(0);
static OWN_PID: AtomicU32 = AtomicU32::new(0);
pub static HOOK_OK: AtomicBool = AtomicBool::new(false);
/// Nombre de frappes (touches enfoncées) reçues par le crochet : sert au chien de garde.
pub static HOOK_KEYS: AtomicU32 = AtomicU32::new(0);
static HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);
static HOOK_TID: AtomicU32 = AtomicU32::new(0);
static LAST_LOG: AtomicU64 = AtomicU64::new(0);
/// Génération de la liste des déclencheurs (incrémentée à chaque mise à jour) : permet à la fenêtre
/// principale de vérifier qu'un index reçu correspond toujours au même texte (2.0).
static GENERATION: AtomicU32 = AtomicU32::new(0);
/// Message interne au thread du crochet : réinstallation demandée.
const WM_HOOK_REINSTALL: u32 = 0x8000 + 20;

struct Buffer {
    chars: Vec<char>,
    last_fg: isize,
}
static BUFFER: Mutex<Buffer> = Mutex::new(Buffer { chars: Vec::new(), last_fg: 0 });
const BUFFER_MAX: usize = 64;

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Reconstruit la table des déclencheurs à partir de la configuration.
/// Renvoie la nouvelle génération (16 bits) de la table.
pub fn set_triggers(prefix: &str, abbrs: &[String]) -> u16 {
    let list: Vec<Trigger> = abbrs
        .iter()
        .enumerate()
        .map(|(i, a)| Trigger {
            chars: prefix.chars().chain(a.chars()).map(lower).collect(),
            index: i,
        })
        .collect();
    let gen = match TRIGGERS.write() {
        Ok(mut t) => {
            *t = list;
            // Incrémentée sous le verrou : le crochet lit toujours une génération cohérente avec la table
            (GENERATION.fetch_add(1, Ordering::Relaxed).wrapping_add(1) & 0xFFFF) as u16
        }
        Err(_) => (GENERATION.load(Ordering::Relaxed) & 0xFFFF) as u16,
    };
    clear_buffer();
    gen
}

/// Assemble le paramètre lParam de WM_APP_EXPAND.
pub fn pack_expand(backspaces: usize, gen: u16) -> isize {
    ((backspaces.min(0xFFFF) as u32) | ((gen as u32) << 16)) as isize
}

/// Décompose le paramètre lParam de WM_APP_EXPAND : (retours arrière, génération).
pub fn unpack_expand(lp: isize) -> (usize, u16) {
    let v = lp as u32;
    ((v & 0xFFFF) as usize, (v >> 16) as u16)
}

pub fn clear_buffer() {
    if let Ok(mut b) = BUFFER.lock() {
        b.chars.clear();
    }
}

/// Recherche le déclencheur le plus long qui termine le tampon.
pub fn find_match<'a>(buffer: &[char], triggers: &'a [Trigger]) -> Option<&'a Trigger> {
    triggers
        .iter()
        .filter(|t| !t.chars.is_empty() && t.chars.len() <= buffer.len())
        .filter(|t| {
            let start = buffer.len() - t.chars.len();
            buffer[start..].iter().map(|&c| lower(c)).eq(t.chars.iter().copied())
        })
        .max_by_key(|t| t.chars.len())
}

pub fn start() {
    unsafe {
        OWN_PID.store(GetCurrentProcessId(), Ordering::Relaxed);
    }
    std::thread::spawn(|| unsafe {
        // Priorité maximale : le crochet doit répondre vite, même quand le PC est très chargé
        SetThreadPriority(GetCurrentThread(), 15 /* THREAD_PRIORITY_TIME_CRITICAL */);
        HOOK_TID.store(GetCurrentThreadId(), Ordering::Relaxed);
        if !install() {
            crate::util::log_line("ERREUR : impossible d'installer le crochet clavier.");
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOOK_REINSTALL {
                let old = HOOK_HANDLE.swap(0, Ordering::Relaxed);
                if old != 0 {
                    UnhookWindowsHookEx(old as _); // sans effet si Windows l'a déjà retiré
                }
                if !install() {
                    crate::util::log_line("ERREUR : réinstallation du crochet clavier impossible.");
                }
            }
        }
    });
}

/// Installe le crochet (appelé uniquement depuis son thread).
unsafe fn install() -> bool {
    let hmod = GetModuleHandleW(std::ptr::null());
    let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), hmod, 0);
    if hook.is_null() {
        HOOK_OK.store(false, Ordering::Relaxed);
        return false;
    }
    HOOK_HANDLE.store(hook as isize, Ordering::Relaxed);
    HOOK_OK.store(true, Ordering::Relaxed);
    clear_buffer();
    true
}

/// Demande la réinstallation du crochet (depuis n'importe quel thread).
/// Le motif est journalisé, au plus une fois toutes les 10 minutes.
pub fn request_reinstall(reason: &str) {
    let tid = HOOK_TID.load(Ordering::Relaxed);
    if tid == 0 {
        return;
    }
    unsafe {
        PostThreadMessageW(tid, WM_HOOK_REINSTALL, 0, 0);
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if now.saturating_sub(LAST_LOG.load(Ordering::Relaxed)) >= 600 {
        LAST_LOG.store(now, Ordering::Relaxed);
        crate::util::log_line(&format!("Crochet clavier réinstallé ({}).", reason));
    }
}

/// Version de test uniquement : simule le retrait du crochet par Windows.
#[cfg(feature = "test-unhook")]
pub fn simulate_removal() {
    let old = HOOK_HANDLE.load(Ordering::Relaxed);
    if old != 0 {
        unsafe {
            UnhookWindowsHookEx(old as _);
        }
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == 0 /* HC_ACTION */ && (wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN) {
        HOOK_KEYS.fetch_add(1, Ordering::Relaxed);
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
        let ours = kb.flags & LLKHF_INJECTED != 0 && kb.dwExtraInfo == INJECT_TAG;
        if !ours && ENABLED.load(Ordering::Relaxed) && handle_key(kb) {
            return 1; // touche avalée : elle n'atteint pas l'application
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

fn down(vk: i32) -> bool {
    unsafe { GetAsyncKeyState(vk) < 0 }
}

/// Traite une frappe physique. Renvoie true si elle doit être avalée.
unsafe fn handle_key(kb: &KBDLLHOOKSTRUCT) -> bool {
    let vk = kb.vkCode;
    let Ok(mut buf) = BUFFER.try_lock() else { return false };

    let fg = GetForegroundWindow();
    let mut pid: u32 = 0;
    let tid = GetWindowThreadProcessId(fg, &mut pid);
    // Pas d'expansion dans les fenêtres de Frappe Express elles-mêmes
    if pid == OWN_PID.load(Ordering::Relaxed) {
        buf.chars.clear();
        return false;
    }
    if fg as isize != buf.last_fg {
        buf.chars.clear();
        buf.last_fg = fg as isize;
    }

    match vk {
        // Modificateurs seuls, verrouillages : aucun effet sur le tampon
        0x10 | 0x11 | 0x12 | 0xA0..=0xA5 | 0x14 | 0x90 | 0x91 => return false,
        0x08 => {
            // Retour arrière
            buf.chars.pop();
            return false;
        }
        _ => {}
    }

    // Touche Windows maintenue ou Ctrl sans Alt (raccourci type Ctrl+C) : on oublie la saisie
    let ctrl = down(0x11);
    let alt = down(0x12);
    if down(0x5B) || down(0x5C) || (ctrl && !alt) {
        buf.chars.clear();
        return false;
    }

    let mut ks = [0u8; 256];
    for k in [0x10, 0x11, 0x12, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5] {
        if down(k) {
            ks[k as usize] = 0x80;
        }
    }
    if GetKeyState(0x14) & 1 != 0 {
        ks[0x14] = 0x01;
    }
    let hkl = GetKeyboardLayout(tid);
    let mut out = [0u16; 8];
    let n = if vk == 0xE7 {
        // VK_PACKET : caractère Unicode injecté (clavier visuel...), porté par scanCode
        out[0] = kb.scanCode as u16;
        1
    } else {
        // 0x4 : ne pas modifier l'état du clavier (préserve les touches mortes, Windows 10 1607+)
        ToUnicodeEx(vk, kb.scanCode, ks.as_ptr(), out.as_mut_ptr(), out.len() as i32, 0x4, hkl)
    };
    if n < 0 {
        return false; // touche morte : le caractère viendra avec la frappe suivante
    }
    if n == 0 {
        buf.chars.clear(); // flèches, Échap, Origine, Fin, Suppr, F1-F12...
        return false;
    }
    let typed: Vec<char> = String::from_utf16_lossy(&out[..n as usize]).chars().collect();
    if typed.iter().any(|c| c.is_control()) {
        buf.chars.clear(); // Entrée, Tab, Échap...
        return false;
    }
    buf.chars.extend(typed.iter().copied());
    let excess = buf.chars.len().saturating_sub(BUFFER_MAX);
    if excess > 0 {
        buf.chars.drain(..excess);
    }

    let Ok(triggers) = TRIGGERS.try_read() else { return false };
    if let Some(t) = find_match(&buf.chars, &triggers) {
        // La frappe courante est avalée : seuls les caractères précédents sont à effacer.
        let backspaces = t.chars.len().saturating_sub(typed.len());
        let index = t.index;
        buf.chars.clear();
        let gen = (GENERATION.load(Ordering::Relaxed) & 0xFFFF) as u16;
        let hwnd = TARGET_HWND.load(Ordering::Relaxed);
        if hwnd != 0 {
            PostMessageW(hwnd as _, WM_APP_EXPAND, index, pack_expand(backspaces, gen));
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trig(s: &str, i: usize) -> Trigger {
        Trigger { chars: s.chars().map(lower).collect(), index: i }
    }

    #[test]
    fn correspondance_simple() {
        let t = vec![trig(";bjr", 0), trig(";cdt", 1)];
        let b: Vec<char> = "xx ;bjr".chars().collect();
        assert_eq!(find_match(&b, &t).unwrap().index, 0);
        let b: Vec<char> = "xx ;bj".chars().collect();
        assert!(find_match(&b, &t).is_none());
    }

    #[test]
    fn insensible_casse() {
        let t = vec![trig(";Mail", 3)];
        let b: Vec<char> = ";MAIL".chars().collect();
        assert_eq!(find_match(&b, &t).unwrap().index, 3);
    }

    #[test]
    fn plus_long_prioritaire() {
        let t = vec![trig(";a", 0), trig("x;a", 1)];
        let b: Vec<char> = "zx;a".chars().collect();
        assert_eq!(find_match(&b, &t).unwrap().index, 1);
    }

    #[test]
    fn accents() {
        let t = vec![trig(";été", 0)];
        let b: Vec<char> = ";ÉTÉ".chars().collect();
        assert_eq!(find_match(&b, &t).unwrap().index, 0);
    }

    #[test]
    fn parametre_expansion() {
        assert_eq!(unpack_expand(pack_expand(5, 0xABCD)), (5, 0xABCD));
        assert_eq!(unpack_expand(pack_expand(0, 0)), (0, 0));
        assert_eq!(unpack_expand(pack_expand(70_000, 1)), (0xFFFF, 1));
    }

    #[test]
    fn tampon_trop_court() {
        let t = vec![trig(";longue", 0)];
        let b: Vec<char> = "ue".chars().collect();
        assert!(find_match(&b, &t).is_none());
    }
}
