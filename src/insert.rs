// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Insertion du texte au curseur de l'application active :
//! frappe Unicode simulée, ou collage via le presse-papiers (sauvegardé puis restauré).
//! Textes avec image : collage enrichi en un seul geste (RTF + HTML + image + texte brut) ;
//! l'application réceptrice choisit le format le plus riche qu'elle comprend.

use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE,
};

use crate::picture::{self, ImageData};
use crate::rich::{self, Font, Span};
use crate::util::{now_strings, wide};

const CF_UNICODETEXT: u32 = 13;
const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0D;
const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_V: u16 = 0x56;

fn sleep(ms: u64) {
    std::thread::sleep(std::time::Duration::from_millis(ms));
}

/// Attente qui continue de traiter les messages de la fenêtre (le système ou l'application
/// réceptrice peuvent avoir besoin de nous pendant qu'elle lit le presse-papiers).
/// Les abréviations (WM_APP_EXPAND) et raccourcis (WM_HOTKEY) restent en file d'attente :
/// ils seront traités après, jamais imbriqués dans l'insertion en cours.
fn pump_wait(ms: u64) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE, WM_HOTKEY};
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    let ranges = [(0u32, WM_HOTKEY - 1), (WM_HOTKEY + 1, crate::hook::WM_APP_EXPAND - 1), (crate::hook::WM_APP_EXPAND + 1, 0xFFFF)];
    while std::time::Instant::now() < deadline {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            for (lo, hi) in ranges {
                while PeekMessageW(&mut msg, std::ptr::null_mut(), lo, hi, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        sleep(10);
    }
}

fn key(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: crate::hook::INJECT_TAG,
            },
        },
    }
}

fn unicode(unit: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: unit,
                dwFlags: KEYEVENTF_UNICODE | if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: crate::hook::INJECT_TAG,
            },
        },
    }
}

/// Envoie les événements par petits paquets (certaines applications perdent des caractères
/// quand on leur en envoie des centaines d'un coup).
fn send(inputs: &[INPUT]) {
    for chunk in inputs.chunks(40) {
        unsafe {
            SendInput(chunk.len() as u32, chunk.as_ptr(), std::mem::size_of::<INPUT>() as i32);
        }
        if inputs.len() > 40 {
            sleep(4);
        }
    }
}

/// Touche Entrée finale (option « Entrée à la fin » d'un texte), après l'insertion.
pub fn press_enter() {
    sleep(30);
    send(&[key(VK_RETURN, false), key(VK_RETURN, true)]);
}

fn is_down(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

/// Attend que l'utilisateur relâche Maj/Ctrl/Alt/Windows (jusqu'à 1 s),
/// puis relâche artificiellement Maj et Ctrl s'ils sont encore enfoncés
/// (sinon Ctrl+V deviendrait Ctrl+Maj+V, Entrée deviendrait Maj+Entrée...).
fn release_modifiers() {
    let mods = [VK_SHIFT, VK_CONTROL, VK_MENU, 0x5B, 0x5C];
    for _ in 0..100 {
        if !mods.iter().any(|&m| is_down(m)) {
            return;
        }
        sleep(10);
    }
    let mut ups = Vec::new();
    for vk in [VK_SHIFT, VK_CONTROL, 0xA0, 0xA1, 0xA2, 0xA3] {
        if is_down(vk) {
            ups.push(key(vk, true));
        }
    }
    if !ups.is_empty() {
        send(&ups);
    }
}

/// Remplace les variables {date}, {heure}, {utilisateur}, {presse-papiers}.
pub fn resolve_variables(text: &str) -> String {
    if !text.contains('{') {
        return text.to_string();
    }
    let (date, heure) = now_strings();
    let mut out = text
        .replace("{date}", &date)
        .replace("{heure}", &heure[..5])
        .replace("{utilisateur}", &std::env::var("USERNAME").unwrap_or_default());
    if out.contains("{presse-papiers}") {
        out = out.replace("{presse-papiers}", &clipboard_text().unwrap_or_default());
    }
    out
}

/// Normalise les fins de ligne en \n.
fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn erase(backspaces: usize) {
    if backspaces > 0 {
        let mut v = Vec::with_capacity(backspaces * 2);
        for _ in 0..backspaces {
            v.push(key(VK_BACK, false));
            v.push(key(VK_BACK, true));
        }
        send(&v);
        sleep(15);
    }
}

/// Efface seulement l'abréviation tapée (mot de passe refusé hors d'un champ masqué).
pub fn erase_only(backspaces: usize) {
    release_modifiers();
    erase(backspaces);
}

/// Point d'entrée : efface `backspaces` caractères puis insère `text`.
pub fn insert(owner: HWND, text: &str, backspaces: usize, paste_threshold: usize, paste_delay_ms: u32) {
    release_modifiers();
    erase(backspaces);
    let text = normalize(text);
    if text.is_empty() {
        return;
    }
    let count = text.chars().count();
    if paste_threshold > 0 && count > paste_threshold && paste(owner, &text, paste_delay_ms) {
        return;
    }
    type_text(&text);
}

fn type_text(text: &str) {
    let mut v = Vec::with_capacity(text.len() * 2);
    for ch in text.chars() {
        match ch {
            '\n' => {
                v.push(key(VK_RETURN, false));
                v.push(key(VK_RETURN, true));
            }
            '\t' => {
                v.push(key(VK_TAB, false));
                v.push(key(VK_TAB, true));
            }
            c => {
                let mut units = [0u16; 2];
                for &u in c.encode_utf16(&mut units).iter() {
                    v.push(unicode(u, false));
                    v.push(unicode(u, true));
                }
            }
        }
    }
    send(&v);
}

// ---------------------------------------------------------------- Presse-papiers

fn open_clipboard(owner: HWND) -> bool {
    for _ in 0..25 {
        if unsafe { OpenClipboard(owner) } != 0 {
            return true;
        }
        sleep(20);
    }
    false
}

/// Formats qui ne sont pas des blocs mémoire HGLOBAL : on ne peut pas les copier tels quels.
fn copyable_format(fmt: u32) -> bool {
    !matches!(fmt, 2 | 3 | 9 | 14 | 0x80 | 0x82 | 0x83 | 0x8E) && !(0x200..=0x3FF).contains(&fmt)
}

struct SavedClipboard(Vec<(u32, Vec<u8>)>);

fn save_clipboard() -> SavedClipboard {
    let mut saved = Vec::new();
    let mut total: usize = 0;
    unsafe {
        let mut fmt = EnumClipboardFormats(0);
        while fmt != 0 {
            if copyable_format(fmt) {
                let h = GetClipboardData(fmt);
                if !h.is_null() {
                    let size = GlobalSize(h);
                    if size > 0 && total + size < 64 * 1024 * 1024 {
                        let p = GlobalLock(h) as *const u8;
                        if !p.is_null() {
                            saved.push((fmt, std::slice::from_raw_parts(p, size).to_vec()));
                            total += size;
                            GlobalUnlock(h);
                        }
                    }
                }
            }
            fmt = EnumClipboardFormats(fmt);
        }
    }
    SavedClipboard(saved)
}

unsafe fn set_bytes(fmt: u32, bytes: &[u8]) {
    let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1));
    if h.is_null() {
        return;
    }
    let p = GlobalLock(h) as *mut u8;
    if p.is_null() {
        GlobalFree(h);
        return;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
    GlobalUnlock(h);
    if SetClipboardData(fmt, h).is_null() {
        GlobalFree(h);
    }
}

fn restore_clipboard(owner: HWND, saved: &SavedClipboard) {
    if !open_clipboard(owner) {
        return;
    }
    unsafe {
        EmptyClipboard();
        for (fmt, data) in &saved.0 {
            set_bytes(*fmt, data);
        }
        CloseClipboard();
    }
}

fn utf16_bytes(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(|u| u.to_le_bytes())
        .collect()
}

/// Colle le texte via Ctrl+V. Renvoie false si le presse-papiers est indisponible.
fn paste(owner: HWND, text: &str, delay_ms: u32) -> bool {
    if !open_clipboard(owner) {
        return false;
    }
    let saved = save_clipboard();
    unsafe {
        EmptyClipboard();
        set_bytes(CF_UNICODETEXT, &utf16_bytes(&text.replace('\n', "\r\n")));
        // Exclut ce contenu temporaire de l'historique du presse-papiers (Win+V) et du cloud
        let f1 = wide("ExcludeClipboardContentFromMonitorProcessing");
        set_bytes(RegisterClipboardFormatW(f1.as_ptr()), &[0]);
        let f2 = wide("CanIncludeInClipboardHistory");
        set_bytes(RegisterClipboardFormatW(f2.as_ptr()), &0u32.to_le_bytes());
        CloseClipboard();
    }
    send(&[key(VK_CONTROL, false), key(VK_V, false), key(VK_V, true), key(VK_CONTROL, true)]);
    pump_wait(delay_ms as u64);
    restore_clipboard(owner, &saved);
    true
}

// ---------------------------------------------------------------- Collage enrichi (texte + image)

fn register(name: &str) -> u32 {
    let w = wide(name);
    unsafe { RegisterClipboardFormatW(w.as_ptr()) }
}

/// L'application au premier plan est-elle un éditeur web (navigateur, Teams, Outlook nouvelle version) ?
/// Ceux-ci n'acceptent pas les images « file:/// » dans le HTML collé, mais acceptent les « data: ».
fn foreground_is_web_editor() -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        if pid == 0 {
            return false;
        }
        let h = OpenProcess(0x1000 /* PROCESS_QUERY_LIMITED_INFORMATION */, 0, pid);
        if h.is_null() {
            return false;
        }
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
        CloseHandle(h);
        if !ok {
            return false;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        let exe = path.rsplit(['\\', '/']).next().unwrap_or("").to_string();
        is_web_editor(&exe)
    }
}

pub fn is_web_editor(exe: &str) -> bool {
    matches!(
        exe,
        "chrome.exe" | "msedge.exe" | "firefox.exe" | "brave.exe" | "opera.exe" | "vivaldi.exe"
            | "ms-teams.exe" | "teams.exe" | "msedgewebview2.exe" | "olk.exe" | "thunderbird.exe"
    )
}

fn temp_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("FrappeExpress")
}

/// Copie temporaire de l'image (référencée par le HTML collé dans Word / Outlook classique).
fn temp_image_file(img: &ImageData) -> Option<std::path::PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    img.png.hash(&mut h);
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("image-{:016x}.png", h.finish()));
    if !path.exists() {
        std::fs::write(&path, &img.png).ok()?;
    }
    Some(path)
}

/// Supprime les copies temporaires d'images (à la fermeture de l'application).
pub fn cleanup_temp() {
    let _ = std::fs::remove_dir_all(temp_dir());
}

/// Efface `backspaces` caractères puis colle texte + image en un seul geste.
/// Une application qui n'accepte pas les images ne reçoit que le texte brut.
/// Collage enrichi en un seul geste : texte mis en forme et/ou image.
/// Formats déposés, du plus riche au plus simple : RTF, HTML, PNG, DIB, texte brut.
pub fn insert_rich(
    owner: HWND,
    spans: &[Span],
    img: Option<&ImageData>,
    image_first: bool,
    font: &Font,
    backspaces: usize,
    delay_ms: u32,
) {
    release_modifiers();
    erase(backspaces);
    let spans: Vec<Span> = spans.iter().map(|s| Span { texte: normalize(&s.texte), ..s.clone() }).collect();
    let text = rich::plain_text(&spans);
    let src = img.map(|img| {
        if foreground_is_web_editor() {
            picture::data_uri(img)
        } else {
            match temp_image_file(img) {
                Some(p) => picture::file_url(&p),
                None => picture::data_uri(img),
            }
        }
    });
    let rtf = rich::build_rtf(&spans, img, image_first, font);
    let html = picture::build_cf_html(&rich::build_html_fragment(
        &spans,
        img.zip(src.as_deref()),
        image_first,
        font,
    ));
    let dib = img.and_then(picture::on_white).map(|rgb| picture::to_dib24(&rgb));
    if !open_clipboard(owner) {
        type_text(&text); // presse-papiers indisponible : au moins le texte
        return;
    }
    let saved = save_clipboard();
    unsafe {
        EmptyClipboard();
        // Du plus riche au plus simple : chaque application prend ce qu'elle sait lire
        let mut rtf_bytes = rtf.into_bytes();
        rtf_bytes.push(0);
        set_bytes(register("Rich Text Format"), &rtf_bytes);
        let mut html_bytes = html;
        html_bytes.push(0);
        set_bytes(register("HTML Format"), &html_bytes);
        if let Some(img) = img {
            set_bytes(register("PNG"), &img.png);
        }
        if let Some(d) = &dib {
            set_bytes(8 /* CF_DIB */, d);
        }
        if !text.is_empty() {
            set_bytes(CF_UNICODETEXT, &utf16_bytes(&text.replace('\n', "\r\n")));
        }
        set_bytes(register("ExcludeClipboardContentFromMonitorProcessing"), &[0]);
        set_bytes(register("CanIncludeInClipboardHistory"), &0u32.to_le_bytes());
        CloseClipboard();
    }
    send(&[key(VK_CONTROL, false), key(VK_V, false), key(VK_V, true), key(VK_CONTROL, true)]);
    // Les images et la mise en forme demandent plus de temps à l'application réceptrice
    pump_wait(delay_ms.max(if img.is_some() { 900 } else { 600 }) as u64);
    #[cfg(not(feature = "test-keep-clipboard"))]
    restore_clipboard(owner, &saved);
    #[cfg(feature = "test-keep-clipboard")]
    drop(saved);
}

/// Copie ordinaire (Ctrl+C) d'un texte mis en forme : RTF, HTML et texte brut.
/// Utilisée par l'éditeur à page sombre, dont l'affichage ne doit pas modifier les couleurs copiées.
pub fn copy_rich(owner: HWND, spans: &[Span], font: &Font) -> bool {
    let text = rich::plain_text(spans);
    let mut rtf = rich::build_rtf(spans, None, false, font).into_bytes();
    rtf.push(0);
    let mut html = picture::build_cf_html(&rich::build_html_fragment(spans, None, false, font));
    html.push(0);
    if !open_clipboard(owner) {
        return false;
    }
    unsafe {
        EmptyClipboard();
        set_bytes(register("Rich Text Format"), &rtf);
        set_bytes(register("HTML Format"), &html);
        set_bytes(CF_UNICODETEXT, &utf16_bytes(&text.replace('\n', "\r\n")));
        CloseClipboard();
    }
    true
}

/// Lit une image dans le presse-papiers (capture d'écran, image copiée, ou fichier image copié
/// dans l'Explorateur). None : aucune image disponible.
pub fn clipboard_image(max_width: u32) -> Option<Result<ImageData, String>> {
    if !open_clipboard(std::ptr::null_mut()) {
        return Some(Err("presse-papiers indisponible".into()));
    }
    let read = |fmt: u32| -> Option<Vec<u8>> {
        unsafe {
            let h = GetClipboardData(fmt);
            if h.is_null() {
                return None;
            }
            let size = GlobalSize(h);
            let p = GlobalLock(h) as *const u8;
            if p.is_null() {
                return None;
            }
            let v = if size > 0 { Some(std::slice::from_raw_parts(p, size).to_vec()) } else { None };
            GlobalUnlock(h);
            v
        }
    };
    let mut source: Option<Vec<u8>> = read(register("PNG"));
    if source.is_none() {
        source = read(17 /* CF_DIBV5 */).or_else(|| read(8 /* CF_DIB */)).and_then(|d| picture::bmp_from_dib(&d));
    }
    if source.is_none() {
        // Fichier copié dans l'Explorateur (CF_HDROP)
        unsafe {
            let h = GetClipboardData(15 /* CF_HDROP */);
            if !h.is_null() {
                let mut buf = [0u16; 1024];
                let n = windows_sys::Win32::UI::Shell::DragQueryFileW(h as _, 0, buf.as_mut_ptr(), buf.len() as u32);
                if n > 0 {
                    let path = String::from_utf16_lossy(&buf[..n as usize]);
                    source = std::fs::read(path).ok();
                }
            }
        }
    }
    unsafe {
        CloseClipboard();
    }
    source.map(|bytes| picture::from_bytes(&bytes, max_width))
}

/// Texte actuel du presse-papiers (pour la variable {presse-papiers}).
pub fn clipboard_text() -> Option<String> {
    if !open_clipboard(std::ptr::null_mut()) {
        return None;
    }
    let mut result = None;
    unsafe {
        let h = GetClipboardData(CF_UNICODETEXT);
        if !h.is_null() {
            let p = GlobalLock(h) as *const u16;
            if !p.is_null() {
                let max = GlobalSize(h) / 2;
                let slice = std::slice::from_raw_parts(p, max);
                result = Some(crate::util::from_wide(slice).replace("\r\n", "\n"));
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
    }
    result
}

/// Contenu brut d'un format nommé du presse-papiers (ex. « HTML Format », « Rich Text Format »).
pub fn clipboard_named(name: &str) -> Option<Vec<u8>> {
    let fmt = register(name);
    if unsafe { windows_sys::Win32::System::DataExchange::IsClipboardFormatAvailable(fmt) } == 0 {
        return None;
    }
    if !open_clipboard(std::ptr::null_mut()) {
        return None;
    }
    let mut result = None;
    unsafe {
        let h = GetClipboardData(fmt);
        if !h.is_null() {
            let p = GlobalLock(h) as *const u8;
            if !p.is_null() {
                let mut v = std::slice::from_raw_parts(p, GlobalSize(h)).to_vec();
                if let Some(z) = v.iter().position(|&b| b == 0) {
                    v.truncate(z);
                }
                result = Some(v);
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
    }
    result
}

/// Le presse-papiers contient-il ce format nommé ?
pub fn clipboard_has(name: &str) -> bool {
    unsafe { windows_sys::Win32::System::DataExchange::IsClipboardFormatAvailable(register(name)) != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editeurs_web() {
        assert!(is_web_editor("msedge.exe"));
        assert!(is_web_editor("olk.exe"));
        assert!(!is_web_editor("outlook.exe"));
        assert!(!is_web_editor("winword.exe"));
    }

    #[test]
    fn normalisation() {
        assert_eq!(normalize("a\r\nb\rc\n"), "a\nb\nc\n");
    }

    #[test]
    fn formats_copiables() {
        assert!(copyable_format(13));
        assert!(copyable_format(8)); // CF_DIB
        assert!(!copyable_format(2)); // CF_BITMAP
        assert!(!copyable_format(0x250));
        assert!(copyable_format(0xC0A0)); // format enregistré
    }

    #[test]
    fn utf16() {
        assert_eq!(utf16_bytes("é"), vec![0xE9, 0x00, 0x00, 0x00]);
    }
}
