// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Fonctions utilitaires : chaînes UTF-16, DPI, chemins, registre, journal.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY, HKEY_CURRENT_USER,
    HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowTextLengthW, GetWindowTextW, MessageBoxW, SetWindowTextW, MB_ICONERROR,
    MB_ICONINFORMATION, MB_ICONQUESTION, MB_ICONWARNING, MB_OK, MB_YESNO, MB_YESNOCANCEL,
    MB_SETFOREGROUND,
};

pub const APP_NAME: &str = "Frappe Express";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_DATE: &str = env!("BUILD_DATE");
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "FrappeExpress";

/// Chaîne Rust -> UTF-16 terminée par un zéro.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Tampon UTF-16 (éventuellement terminé par zéro) -> chaîne Rust.
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn get_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }
}

pub fn set_text(hwnd: HWND, s: &str) {
    let w = wide(s);
    unsafe {
        SetWindowTextW(hwnd, w.as_ptr());
    }
}

// ---------------------------------------------------------------- DPI
static DPI: AtomicU32 = AtomicU32::new(96);

pub fn init_dpi() {
    let dpi = unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForSystem() };
    if dpi >= 96 {
        DPI.store(dpi, Ordering::Relaxed);
    }
}

pub fn dpi() -> u32 {
    DPI.load(Ordering::Relaxed)
}

/// Mise à l'échelle d'une dimension exprimée en pixels à 96 ppp.
pub fn sc(v: i32) -> i32 {
    (v as i64 * dpi() as i64 / 96) as i32
}

// ---------------------------------------------------------------- Boîtes de message
fn mbox(owner: HWND, text: &str, flags: u32) -> i32 {
    let t = wide(text);
    let c = wide(APP_NAME);
    unsafe { MessageBoxW(owner, t.as_ptr(), c.as_ptr(), flags | MB_SETFOREGROUND) }
}

pub fn info(owner: HWND, text: &str) {
    mbox(owner, text, MB_OK | MB_ICONINFORMATION);
}
pub fn warn(owner: HWND, text: &str) {
    mbox(owner, text, MB_OK | MB_ICONWARNING);
}
pub fn error(owner: HWND, text: &str) {
    mbox(owner, text, MB_OK | MB_ICONERROR);
}
/// Renvoie true si l'utilisateur répond Oui.
pub fn ask_yes_no(owner: HWND, text: &str) -> bool {
    mbox(owner, text, MB_YESNO | MB_ICONQUESTION) == 6 // IDYES
}
/// Renvoie 6 (Oui), 7 (Non) ou 2 (Annuler).
pub fn ask_yes_no_cancel(owner: HWND, text: &str) -> i32 {
    mbox(owner, text, MB_YESNOCANCEL | MB_ICONQUESTION)
}

/// Boîte de choix Windows (TaskDialog) avec boutons de commande détaillés.
/// `choices` : (identifiant, « Titre\nexplication »). Renvoie None si annulé.
/// Repli sur une boîte Oui/Non/Annuler si TaskDialog est indisponible.
pub fn choose(owner: HWND, instruction: &str, content: &str, choices: &[(i32, &str)]) -> Option<i32> {
    use windows_sys::Win32::UI::Controls::{TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON};
    let title = wide(APP_NAME);
    let instr = wide(instruction);
    let cont = wide(content);
    let texts: Vec<Vec<u16>> = choices.iter().map(|(_, t)| wide(t)).collect();
    let buttons: Vec<TASKDIALOG_BUTTON> = choices
        .iter()
        .zip(texts.iter())
        .map(|((id, _), t)| TASKDIALOG_BUTTON { nButtonID: *id, pszButtonText: t.as_ptr() })
        .collect();
    let mut cfg: TASKDIALOGCONFIG = unsafe { std::mem::zeroed() };
    cfg.cbSize = std::mem::size_of::<TASKDIALOGCONFIG>() as u32;
    cfg.hwndParent = owner;
    cfg.dwFlags = 0x0010 | 0x0008 | 0x1000; // USE_COMMAND_LINKS | ALLOW_CANCELLATION | POSITION_RELATIVE_TO_WINDOW
    cfg.dwCommonButtons = 0x0008; // Annuler
    cfg.pszWindowTitle = title.as_ptr();
    cfg.Anonymous1.pszMainIcon = 0xFFFD as *const u16; // TD_INFORMATION_ICON
    cfg.pszMainInstruction = instr.as_ptr();
    cfg.pszContent = cont.as_ptr();
    cfg.cButtons = buttons.len() as u32;
    cfg.pButtons = buttons.as_ptr();
    cfg.nDefaultButton = choices.first().map(|c| c.0).unwrap_or(0);
    let mut pressed: i32 = 0;
    let hr = unsafe { TaskDialogIndirect(&cfg, &mut pressed, std::ptr::null_mut(), std::ptr::null_mut()) };
    if hr >= 0 {
        return if choices.iter().any(|c| c.0 == pressed) { Some(pressed) } else { None };
    }
    // Repli : deux choix au plus, Oui = premier, Non = second
    let msg = format!(
        "{}\n\n{}\n\nOui : {}\nNon : {}",
        instruction,
        content,
        choices.first().map(|c| c.1.lines().next().unwrap_or("")).unwrap_or(""),
        choices.get(1).map(|c| c.1.lines().next().unwrap_or("")).unwrap_or("")
    );
    match ask_yes_no_cancel(owner, &msg) {
        6 => choices.first().map(|c| c.0),
        7 => choices.get(1).map(|c| c.0),
        _ => None,
    }
}

// ---------------------------------------------------------------- Chemins
pub fn exe_path() -> String {
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
    String::from_utf16_lossy(&buf[..n as usize])
}

/// %APPDATA%\FrappeExpress (créé si nécessaire).
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("FrappeExpress");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn log_line(msg: &str) {
    use std::io::Write;
    let path = data_dir().join("journal.log");
    // Rotation simple : au-delà de 512 Ko, on repart d'un fichier vide.
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 512 * 1024 {
            let _ = std::fs::remove_file(&path);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let (d, h) = now_strings();
        let _ = writeln!(f, "{} {} [v{}] {}", d, h, APP_VERSION, msg);
    }
}

/// (date JJ/MM/AAAA, heure HH:MM:SS) locales.
pub fn now_strings() -> (String, String) {
    let st = unsafe {
        let mut st = std::mem::zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut st);
        st
    };
    let st: windows_sys::Win32::Foundation::SYSTEMTIME = st;
    (
        format!("{:02}/{:02}/{:04}", st.wDay, st.wMonth, st.wYear),
        format!("{:02}:{:02}:{:02}", st.wHour, st.wMinute, st.wSecond),
    )
}

// ---------------------------------------------------------------- Démarrage automatique
fn reg_value_exists(root: HKEY) -> bool {
    let key = wide(RUN_KEY);
    let name = wide(RUN_VALUE);
    let mut size: u32 = 0;
    let r = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        )
    };
    r == 0
}

/// Démarrage automatique pour l'utilisateur courant (HKCU\...\Run).
pub fn autostart_user() -> bool {
    reg_value_exists(HKEY_CURRENT_USER)
}

/// Démarrage automatique pour tous les utilisateurs (posé par l'installateur en mode administrateur).
pub fn autostart_machine() -> bool {
    reg_value_exists(HKEY_LOCAL_MACHINE)
}

pub fn set_autostart_user(enable: bool) -> bool {
    let key = wide(RUN_KEY);
    let name = wide(RUN_VALUE);
    unsafe {
        if enable {
            let cmd = format!("\"{}\" /tray", exe_path());
            let data = wide(&cmd);
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                data.as_ptr() as *const _,
                (data.len() * 2) as u32,
            ) == 0
        } else {
            let r = RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
            r == 0 || r == 2 // ERROR_FILE_NOT_FOUND : déjà absent
        }
    }
}

/// Ouvre un fichier ou un dossier avec l'application associée.
pub fn shell_open(path: &str) {
    let op = wide("open");
    let p = wide(path);
    unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            p.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        );
    }
}
