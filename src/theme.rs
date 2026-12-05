// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Thème clair / sombre de l'interface (version 2.0).
//!
//! - Réglage : « Comme Windows » (suit Paramètres Windows › Personnalisation › Couleurs),
//!   « Clair » ou « Sombre » ; changement appliqué immédiatement, y compris quand Windows change.
//! - Mode sombre natif là où Windows le propose (barre de titre, menus contextuels, barres de
//!   défilement, listes, listes déroulantes, infobulles) ; dessin propre à Frappe Express pour le
//!   reste (fond des fenêtres, cadres, boutons, cases à cocher, barre de menus, barre d'état).
//! - Le mode sombre s'appuie sur des fonctions apparues avec Windows 10 1809 (build 17763) :
//!   sur une version plus ancienne (ex. Windows 10 Entreprise 2016 LTSB), l'interface reste claire.

use std::cell::{Cell, RefCell};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreatePen, CreateSolidBrush,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetWindowDC, InvalidateRect,
    LineTo, MoveToEx, RedrawWindow, ReleaseDC, RoundRect, SelectObject, SetBkMode, SetBrushOrgEx,
    SetStretchBltMode, SetTextColor, StretchBlt, HBITMAP, HBRUSH, HDC, HFONT, PAINTSTRUCT,
    DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME,
    RDW_INVALIDATE, RDW_UPDATENOW, SRCCOPY,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::Controls::SetWindowTheme;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{IsWindowEnabled, TrackMouseEvent, TRACKMOUSEEVENT};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::util::{sc, wide};

// ---------------------------------------------------------------- Palettes (COLORREF = 0x00BBGGRR)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    /// Fond des fenêtres
    pub bg: u32,
    /// Fond des zones de saisie et des listes
    pub surface: u32,
    pub text: u32,
    pub muted: u32,
    pub border: u32,
    pub banner: u32,
    pub banner_sub: u32,
    /// Texte d'accent (libellés de mode, titres de l'aide)
    pub accent: u32,
    /// Case cochée, élément actif
    pub check: u32,
    pub secret: u32,
    pub row_alt: u32,
    pub status_bg: u32,
    pub btn: u32,
    pub btn_hot: u32,
    pub btn_down: u32,
    pub btn_border: u32,
    pub disabled_bg: u32,
    pub tip_bg: u32,
    pub warn_bg: u32,
    pub key_bg: u32,
    pub key_border: u32,
    pub sel_bg: u32,
    pub rule: u32,
    pub marks: u32,
    pub menu_bar: u32,
    pub menu_hot: u32,
}

pub const LIGHT: Palette = Palette {
    dark: false,
    bg: 0x00FFFFFF,
    surface: 0x00FFFFFF,
    text: 0x00202020,
    muted: 0x00707070,
    border: 0x00D0C8C0,
    banner: 0x00422F1C,     // RGB(28, 47, 66) : bleu marine du logo
    banner_sub: 0x00A3C2D9, // RGB(217, 194, 163) : beige-or du logo, éclairci
    accent: 0x009E5A00,
    check: 0x00D77800, // RGB(0, 120, 215)
    secret: 0x002F2FC6,
    row_alt: 0x00FAF0E3, // RGB(227, 240, 250)
    status_bg: 0x00F3F3F3,
    btn: 0x00E1E1E1,
    btn_hot: 0x00FBF1E5,
    btn_down: 0x00F7E4CC,
    btn_border: 0x00ADADAD,
    disabled_bg: 0x00D0D0D0,
    tip_bg: 0x00F9F1E8,
    warn_bg: 0x00E2F3FD,
    key_bg: 0x00F7F7F7,
    key_border: 0x00B0B0B0,
    sel_bg: 0x00F3E3CC,
    rule: 0x00E8D8C4,
    marks: 0x00C08040,
    menu_bar: 0x00FFFFFF,
    menu_hot: 0x00F3E3CC,
};

pub const DARK: Palette = Palette {
    dark: true,
    bg: 0x00202020,
    surface: 0x002B2B2B,
    text: 0x00E8E8E8,
    muted: 0x009C9C9C,
    border: 0x00505050,
    banner: 0x00332416,     // RGB(22, 36, 51) : bleu marine du logo, assombri
    banner_sub: 0x0094B2C8, // RGB(200, 178, 148)
    accent: 0x00F2B460,     // RGB(96, 180, 242)
    check: 0x00F2B460,
    secret: 0x006E6EF0, // RGB(240, 110, 110)
    row_alt: 0x00313131,
    status_bg: 0x002B2B2B,
    btn: 0x00333333,
    btn_hot: 0x003F3F3F,
    btn_down: 0x004A4A4A,
    btn_border: 0x00555555,
    disabled_bg: 0x00404040,
    tip_bg: 0x00403224, // RGB(36, 50, 64)
    warn_bg: 0x001E3241, // RGB(65, 50, 30)
    key_bg: 0x00333333,
    key_border: 0x00606060,
    sel_bg: 0x00523A1E, // RGB(30, 58, 82)
    rule: 0x00504030,
    marks: 0x00E0A060,
    menu_bar: 0x00202020,
    menu_hot: 0x00404040,
};

/// Couleur « automatique » du texte d'un éditeur à page sombre (gris clair repérable,
/// reconverti en « automatique » à l'enregistrement).
pub const DARK_PAGE_AUTO: u32 = 0x00E6E5E4;

struct Brushes {
    bg: HBRUSH,
    surface: HBRUSH,
}

thread_local! {
    static PAL: Cell<Palette> = const { Cell::new(LIGHT) };
    static BRUSHES: RefCell<Option<Brushes>> = const { RefCell::new(None) };
    static HOT: Cell<isize> = const { Cell::new(0) };
    static LOGOS: RefCell<Vec<(u32, HBITMAP, i32, i32)>> = const { RefCell::new(Vec::new()) };
}

pub fn pal() -> Palette {
    PAL.with(|p| p.get())
}

pub fn is_dark() -> bool {
    pal().dark
}

pub fn brush_bg() -> HBRUSH {
    ensure_brushes();
    BRUSHES.with(|b| b.borrow().as_ref().map(|b| b.bg).unwrap_or(null_mut()))
}

pub fn brush_surface() -> HBRUSH {
    ensure_brushes();
    BRUSHES.with(|b| b.borrow().as_ref().map(|b| b.surface).unwrap_or(null_mut()))
}

fn ensure_brushes() {
    BRUSHES.with(|b| {
        if b.borrow().is_none() {
            let p = pal();
            *b.borrow_mut() = Some(unsafe {
                Brushes { bg: CreateSolidBrush(p.bg), surface: CreateSolidBrush(p.surface)}
            });
        }
    });
}

fn set_palette(p: Palette) {
    PAL.with(|c| c.set(p));
    BRUSHES.with(|b| {
        if let Some(old) = b.borrow_mut().take() {
            unsafe {
                DeleteObject(old.bg as _);
                DeleteObject(old.surface as _);
            }
        }
    });
    ensure_brushes();
}

// ---------------------------------------------------------------- Version de Windows et réglage système
/// Numéro de build de Windows (RtlGetVersion : non affecté par la compatibilité).
pub fn build() -> u32 {
    thread_local! { static B: Cell<u32> = const { Cell::new(0) }; }
    let cached = B.with(|b| b.get());
    if cached != 0 {
        return cached;
    }
    #[repr(C)]
    struct OsVersionInfoW {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd: [u16; 128],
    }
    let mut v: OsVersionInfoW = unsafe { std::mem::zeroed() };
    v.size = std::mem::size_of::<OsVersionInfoW>() as u32;
    let n = unsafe {
        let ntdll = GetModuleHandleW(wide("ntdll.dll").as_ptr());
        match GetProcAddress(ntdll, c"RtlGetVersion".as_ptr() as *const u8) {
            Some(f) => {
                let f: unsafe extern "system" fn(*mut OsVersionInfoW) -> i32 = std::mem::transmute(f);
                if f(&mut v) == 0 { v.build } else { 1 }
            }
            None => 1,
        }
    };
    B.with(|b| b.set(n.max(1)));
    n.max(1)
}

/// Le mode sombre des contrôles Windows est disponible (Windows 10 1809 et suivants).
pub fn dark_supported() -> bool {
    build() >= 17763
}

/// Windows est réglé en mode sombre pour les applications.
pub fn windows_prefers_dark() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let name = wide("AppsUseLightTheme");
    let mut value: u32 = 1;
    let mut size: u32 = 4;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut value as *mut u32 as *mut _, &mut size)
    };
    r == 0 && value == 0
}

/// Réglage (0 = comme Windows, 1 = clair, 2 = sombre) -> thème sombre effectif.
pub fn resolve(setting: u8) -> bool {
    dark_from(setting, dark_supported(), windows_prefers_dark())
}

/// Règle de décision (testable).
pub fn dark_from(setting: u8, supported: bool, windows_dark: bool) -> bool {
    supported
        && match setting {
            1 => false,
            2 => true,
            _ => windows_dark,
        }
}

// ---------------------------------------------------------------- Fonctions non documentées de uxtheme
fn uxtheme_ordinal(ord: u16) -> Option<usize> {
    thread_local! { static UX: Cell<isize> = const { Cell::new(0) }; }
    unsafe {
        let mut m = UX.with(|u| u.get());
        if m == 0 {
            m = LoadLibraryW(wide("uxtheme.dll").as_ptr()) as isize;
            UX.with(|u| u.set(m));
        }
        if m == 0 {
            return None;
        }
        GetProcAddress(m as _, ord as usize as *const u8).map(|f| f as usize)
    }
}

/// Mode de l'application (menus contextuels, barres de défilement) : sombre ou clair.
fn set_app_mode(dark: bool) {
    if !dark_supported() {
        return;
    }
    unsafe {
        if let Some(f) = uxtheme_ordinal(135) {
            // 1809 : AllowDarkModeForApp(BOOL) ; 1903+ : SetPreferredAppMode(2 = sombre forcé, 3 = clair forcé)
            let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            f(if build() >= 18362 { if dark { 2 } else { 3 } } else { dark as i32 });
        }
        if let Some(f) = uxtheme_ordinal(104) {
            let f: unsafe extern "system" fn() = std::mem::transmute(f); // RefreshImmersiveColorPolicyState
            f();
        }
        if let Some(f) = uxtheme_ordinal(136) {
            let f: unsafe extern "system" fn() = std::mem::transmute(f); // FlushMenuThemes
            f();
        }
    }
}

fn allow_dark_for_window(hwnd: HWND, dark: bool) {
    if !dark_supported() {
        return;
    }
    unsafe {
        if let Some(f) = uxtheme_ordinal(133) {
            let f: unsafe extern "system" fn(HWND, i32) -> i32 = std::mem::transmute(f); // AllowDarkModeForWindow
            f(hwnd, dark as i32);
        }
    }
}

/// Barre de titre sombre ou claire (DWM).
fn set_title_bar(hwnd: HWND, dark: bool) {
    if !dark_supported() {
        return;
    }
    let attr = if build() >= 18985 { 20 } else { 19 }; // DWMWA_USE_IMMERSIVE_DARK_MODE
    let v: i32 = dark as i32;
    unsafe {
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(hwnd, attr, &v as *const i32 as *const _, 4);
    }
}

// ---------------------------------------------------------------- Application du thème
/// Change de palette et de mode d'application. Renvoie true si le thème a changé.
pub fn set_dark(dark: bool) -> bool {
    let dark = dark && dark_supported();
    let changed = is_dark() != dark;
    set_palette(if dark { DARK } else { LIGHT });
    set_app_mode(dark);
    LOGOS.with(|l| {
        for (_, b, _, _) in l.borrow_mut().drain(..) {
            unsafe { DeleteObject(b as _) };
        }
    });
    changed
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize]).to_ascii_lowercase()
}

/// Applique le thème courant à une fenêtre de premier niveau et à tous ses contrôles.
pub fn apply_to_window(top: HWND) {
    if top.is_null() {
        return;
    }
    let dark = is_dark();
    allow_dark_for_window(top, dark);
    set_title_bar(top, dark);
    unsafe extern "system" fn each(child: HWND, _: LPARAM) -> i32 {
        style_control(child);
        1
    }
    unsafe {
        EnumChildWindows(top, Some(each), 0);
        SetWindowPos(top, null_mut(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        DrawMenuBar(top);
        RedrawWindow(top, std::ptr::null(), null_mut(), RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_ALLCHILDREN | RDW_UPDATENOW);
    }
}

/// Thème d'un contrôle selon sa classe (appelé à la création et à chaque changement de thème).
pub fn style_control(hwnd: HWND) {
    let dark = is_dark();
    let class = class_of(hwnd);
    let theme: Option<&str> = match class.as_str() {
        "button" => {
            install_button(hwnd);
            if dark { Some("DarkMode_Explorer") } else { None }
        }
        "syslistview32" => {
            let header = unsafe { SendMessageW(hwnd, 0x1000 + 31 /* LVM_GETHEADER */, 0, 0) } as HWND;
            if !header.is_null() {
                allow_dark_for_window(header, dark);
                set_theme(header, if dark { Some("DarkMode_ItemsView") } else { None });
            }
            // Texte des en-têtes : le thème sombre du contrôle d'en-tête garde un texte noir sur
            // certaines versions de Windows ; il est recoloré par le dessin personnalisé (2.2.5).
            unsafe {
                SetWindowSubclass(hwnd, Some(listview_proc), 0x4646, 0);
            }
            let p = pal();
            unsafe {
                SendMessageW(hwnd, 0x1000 + 1 /* LVM_SETBKCOLOR */, 0, p.surface as isize);
                SendMessageW(hwnd, 0x1000 + 38 /* LVM_SETTEXTBKCOLOR */, 0, p.surface as isize);
                SendMessageW(hwnd, 0x1000 + 36 /* LVM_SETTEXTCOLOR */, 0, p.text as isize);
            }
            Some(if dark { "DarkMode_Explorer" } else { "Explorer" })
        }
        "edit" | "combobox" => if dark { Some("DarkMode_CFD") } else { None },
        c if c.starts_with("richedit") || c == "listbox" || c == "frappeexpresshelpview" => {
            if dark { Some("DarkMode_Explorer") } else { None }
        }
        "tooltips_class32" => if dark { Some("DarkMode_Explorer") } else { None },
        _ => return,
    };
    allow_dark_for_window(hwnd, dark);
    set_theme(hwnd, theme);
    unsafe {
        SendMessageW(hwnd, WM_THEMECHANGED, 0, 0);
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }
}

fn set_theme(hwnd: HWND, name: Option<&str>) {
    unsafe {
        match name {
            Some(n) => {
                let w = wide(n);
                SetWindowTheme(hwnd, w.as_ptr(), std::ptr::null());
            }
            None => {
                SetWindowTheme(hwnd, std::ptr::null(), std::ptr::null());
            }
        }
    }
}

// ---------------------------------------------------------------- Dessin commun
pub unsafe fn fill(hdc: HDC, r: &RECT, color: u32) {
    let b = CreateSolidBrush(color);
    FillRect(hdc, r, b);
    DeleteObject(b as _);
}

pub unsafe fn hline(hdc: HDC, x0: i32, x1: i32, y: i32, color: u32) {
    let pen = CreatePen(0, 1, color);
    let old = SelectObject(hdc, pen as _);
    MoveToEx(hdc, x0, y, null_mut());
    LineTo(hdc, x1, y);
    SelectObject(hdc, old);
    DeleteObject(pen as _);
}

pub unsafe fn text(hdc: HDC, font: HFONT, color: u32, s: &str, r: &RECT, flags: u32) {
    let old = SelectObject(hdc, font as _);
    SetBkMode(hdc, 1);
    SetTextColor(hdc, color);
    let mut w = wide(s);
    let mut rc = *r;
    DrawTextW(hdc, w.as_mut_ptr(), -1, &mut rc, flags | 0x0800 /* DT_NOPREFIX */);
    SelectObject(hdc, old);
}

/// Cadre de regroupement (remplace les « group box » Windows, mal adaptés au mode sombre et
/// au redimensionnement) : bordure arrondie fine et titre en gras.
pub unsafe fn card(hdc: HDC, r: &RECT, title: &str, font: HFONT) {
    let p = pal();
    let top = r.top + sc(9);
    let pen = CreatePen(0, 1, p.border);
    let op = SelectObject(hdc, pen as _);
    let ob = SelectObject(hdc, windows_sys::Win32::Graphics::Gdi::GetStockObject(5 /* NULL_BRUSH */));
    RoundRect(hdc, r.left, top, r.right, r.bottom, sc(8), sc(8));
    SelectObject(hdc, ob);
    SelectObject(hdc, op);
    DeleteObject(pen as _);
    if !title.is_empty() {
        let of = SelectObject(hdc, font as _);
        let mut w = wide(title);
        let mut m = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        DrawTextW(hdc, w.as_mut_ptr(), -1, &mut m, DT_SINGLELINE | 0x0400 /* DT_CALCRECT */ | 0x0800);
        SelectObject(hdc, of);
        let tr = RECT { left: r.left + sc(10), top: r.top, right: r.left + sc(18) + m.right, bottom: r.top + sc(19) };
        fill(hdc, &tr, p.bg);
        let tt = RECT { left: tr.left + sc(4), ..tr };
        text(hdc, font, p.text, title, &tt, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
    }
}

/// Emblème de Frappe Express (PNG intégré), composé sur la couleur de fond indiquée.
pub unsafe fn draw_logo(hdc: HDC, x: i32, y: i32, size: i32, bg: u32) {
    static LOGO_PNG: &[u8] = include_bytes!("../res/logo_embleme.png");
    let found = LOGOS.with(|l| l.borrow().iter().find(|e| e.0 == bg).map(|e| (e.1, e.2, e.3)));
    let entry = match found {
        Some(e) => Some(e),
        None => {
            // GDI+ compose l'image transparente sur la couleur de fond (ARGB)
            let argb = 0xFF00_0000 | ((bg & 0xFF) << 16) | (bg & 0xFF00) | ((bg >> 16) & 0xFF);
            let d = crate::help::decode_png_on(LOGO_PNG, argb);
            if let Some((b, w, hh)) = d {
                LOGOS.with(|l| l.borrow_mut().push((bg, b, w, hh)));
            }
            d
        }
    };
    if let Some((bmp, w, hh)) = entry {
        let mdc = CreateCompatibleDC(hdc);
        let old = SelectObject(mdc, bmp as _);
        SetStretchBltMode(hdc, 4); // HALFTONE
        SetBrushOrgEx(hdc, 0, 0, null_mut());
        StretchBlt(hdc, x, y, size, size, mdc, 0, 0, w, hh, SRCCOPY);
        SelectObject(mdc, old);
        DeleteDC(mdc);
    }
}

/// Peinture en double tampon d'une fenêtre : `f(hdc, client)` dessine tout le fond.
pub unsafe fn buffered_paint(hwnd: HWND, f: impl FnOnce(HDC, &RECT)) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);
    let mdc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, rc.right.max(1), rc.bottom.max(1));
    let old = SelectObject(mdc, bmp as _);
    f(mdc, &rc);
    BitBlt(hdc, 0, 0, rc.right, rc.bottom, mdc, 0, 0, SRCCOPY);
    SelectObject(mdc, old);
    DeleteObject(bmp as _);
    DeleteDC(mdc);
    EndPaint(hwnd, &ps);
}

// ---------------------------------------------------------------- Boutons et cases à cocher (sombre)
/// Liste : recolore le texte des en-têtes de colonnes selon le thème (NM_CUSTOMDRAW de l'en-tête,
/// reçu par la liste qui en est la fenêtre parente).
unsafe extern "system" fn listview_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, id: usize, _: usize) -> LRESULT {
    if msg == WM_NCDESTROY {
        RemoveWindowSubclass(hwnd, Some(listview_proc), id);
        return DefSubclassProc(hwnd, msg, wp, lp);
    }
    if msg == WM_NOTIFY && lp != 0 {
        let hdr = &*(lp as *const windows_sys::Win32::UI::Controls::NMHDR);
        let header = SendMessageW(hwnd, 0x1000 + 31 /* LVM_GETHEADER */, 0, 0) as HWND;
        if hdr.hwndFrom == header && hdr.code == 0u32.wrapping_sub(12) /* NM_CUSTOMDRAW */ {
            let cd = &*(lp as *const windows_sys::Win32::UI::Controls::NMCUSTOMDRAW);
            return match cd.dwDrawStage {
                0x0001 /* CDDS_PREPAINT */ => 0x20, /* CDRF_NOTIFYITEMDRAW */
                0x0001_0001 /* CDDS_ITEMPREPAINT */ => {
                    let p = pal();
                    if p.dark {
                        // 2.2.5 : en sombre, Windows peut redessiner le texte des en-têtes en noir
                        // (notamment avec les flèches de tri) : dessin complet par Frappe Express.
                        paint_dark_header_item(header, cd);
                        return 0x04; /* CDRF_SKIPDEFAULT */
                    }
                    SetTextColor(cd.hdc, p.text);
                    0 /* CDRF_DODEFAULT */
                }
                _ => 0,
            };
        }
    }
    DefSubclassProc(hwnd, msg, wp, lp)
}

/// En-tête de colonne en thème sombre : fond, séparateur, libellé clair et flèche de tri.
unsafe fn paint_dark_header_item(header: HWND, cd: &windows_sys::Win32::UI::Controls::NMCUSTOMDRAW) {
    use windows_sys::Win32::UI::Controls::HDITEMW;
    let p = pal();
    let hdc = cd.hdc;
    let rc = cd.rc;
    let hot = cd.uItemState & 0x0040 /* CDIS_HOT */ != 0;
    let pressed = cd.uItemState & 0x0001 /* CDIS_SELECTED */ != 0;
    fill(hdc, &rc, if pressed { p.btn_down } else if hot { p.btn_hot } else { p.surface });
    // Séparateur vertical et filet bas
    let sep = RECT { left: rc.right - 1, top: rc.top + 3, right: rc.right, bottom: rc.bottom - 3 };
    fill(hdc, &sep, p.border);
    hline(hdc, rc.left, rc.right, rc.bottom - 1, p.border);
    // Libellé et format de la colonne
    let mut buf = [0u16; 128];
    let mut item: HDITEMW = std::mem::zeroed();
    item.mask = 0x0002 /* HDI_TEXT */ | 0x0004 /* HDI_FORMAT */;
    item.pszText = buf.as_mut_ptr();
    item.cchTextMax = buf.len() as i32;
    SendMessageW(header, 0x1200 + 11 /* HDM_GETITEMW */, cd.dwItemSpec, &mut item as *mut _ as isize);
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let label = String::from_utf16_lossy(&buf[..len]);
    let font = SendMessageW(header, WM_GETFONT, 0, 0) as HFONT;
    let pad = 6;
    let right_aligned = item.fmt & 0x0001 /* HDF_RIGHT */ != 0;
    let tr = RECT { left: rc.left + pad, top: rc.top, right: rc.right - pad, bottom: rc.bottom };
    let align = if right_aligned { DT_RIGHT } else { DT_LEFT };
    text(hdc, font, p.text, &label, &tr, align | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    // Flèche de tri, en haut au centre comme dans l'Explorateur
    let up = item.fmt & 0x0400 /* HDF_SORTUP */ != 0;
    let down = item.fmt & 0x0200 /* HDF_SORTDOWN */ != 0;
    if up || down {
        let cx = (rc.left + rc.right) / 2;
        let k = (crate::util::sc(4)).max(3);
        let top = rc.top + 1;
        for i in 0..k {
            // Triangle plein, rangée par rangée (pointe en haut pour A-Z, en bas pour Z-A)
            let half = if up { i } else { k - 1 - i };
            let row = RECT { left: cx - half, top: top + i, right: cx + half + 1, bottom: top + i + 1 };
            fill(hdc, &row, p.muted);
        }
    }
}

fn install_button(hwnd: HWND) {
    unsafe {
        SetWindowSubclass(hwnd, Some(button_proc), 0x4645, 0);
    }
}

unsafe extern "system" fn button_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, id: usize, _: usize) -> LRESULT {
    if msg == WM_NCDESTROY {
        RemoveWindowSubclass(hwnd, Some(button_proc), id);
        return DefSubclassProc(hwnd, msg, wp, lp);
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let kind = style & 0x0F;
    // Boutons dessinés par l'application (Enregistrer, Supprimer…) et cadres : comportement standard
    if !is_dark() || kind == 0x0B || kind == 0x07 {
        return DefSubclassProc(hwnd, msg, wp, lp);
    }
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            buffered_paint(hwnd, |hdc, rc| paint_button(hwnd, hdc, rc, style));
            0
        }
        WM_PRINTCLIENT => {
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            paint_button(hwnd, wp as HDC, &rc, style);
            0
        }
        WM_MOUSEMOVE => {
            if HOT.with(|h| h.get()) != hwnd as isize {
                HOT.with(|h| h.set(hwnd as isize));
                let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: 0x2 /* TME_LEAVE */, hwndTrack: hwnd, dwHoverTime: 0 };
                TrackMouseEvent(&mut tme);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            DefSubclassProc(hwnd, msg, wp, lp)
        }
        0x02A3 /* WM_MOUSELEAVE */ => {
            if HOT.with(|h| h.get()) == hwnd as isize {
                HOT.with(|h| h.set(0));
            }
            InvalidateRect(hwnd, std::ptr::null(), 0);
            DefSubclassProc(hwnd, msg, wp, lp)
        }
        // Messages après lesquels le contrôle se redessine lui-même (thème standard) :
        // on repeint aussitôt par-dessus.
        BM_SETCHECK | BM_SETSTATE | BM_CLICK | WM_ENABLE | WM_SETTEXT | WM_SETFOCUS | WM_KILLFOCUS
        | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_KEYDOWN | WM_KEYUP | WM_CAPTURECHANGED
        | WM_UPDATEUISTATE | WM_SETFONT => {
            let r = DefSubclassProc(hwnd, msg, wp, lp);
            if IsWindowVisible(hwnd) != 0 {
                RedrawWindow(hwnd, std::ptr::null(), null_mut(), RDW_INVALIDATE | RDW_UPDATENOW);
            }
            r
        }
        _ => DefSubclassProc(hwnd, msg, wp, lp),
    }
}

unsafe fn paint_button(hwnd: HWND, hdc: HDC, rc: &RECT, style: u32) {
    let p = pal();
    let kind = style & 0x0F;
    let pushlike = style & 0x1000 != 0;
    let state = SendMessageW(hwnd, BM_GETSTATE, 0, 0) as u32;
    let checked = state & 0x3 != 0; // BST_CHECKED | BST_INDETERMINATE
    let pushed = state & 0x4 != 0; // BST_PUSHED
    let focus = state & 0x8 != 0; // BST_FOCUS
    let enabled = IsWindowEnabled(hwnd) != 0;
    let hot = HOT.with(|h| h.get()) == hwnd as isize;
    let ui = SendMessageW(hwnd, WM_QUERYUISTATE, 0, 0) as u32;
    let hide_focus = ui & 0x1 != 0; // UISF_HIDEFOCUS
    let hide_accel = ui & 0x2 != 0; // UISF_HIDEACCEL
    let font = SendMessageW(hwnd, WM_GETFONT, 0, 0) as HFONT;
    let label = crate::util::get_text(hwnd);
    let mut flags = DT_SINGLELINE | DT_VCENTER;
    if hide_accel {
        flags |= 0x0010_0000; // DT_HIDEPREFIX
    }
    fill(hdc, rc, p.bg);
    let is_check = matches!(kind, 2 | 3 | 5 | 6 | 4 | 9) && !pushlike;
    if is_check {
        let radio = matches!(kind, 4 | 9);
        let bs = sc(14);
        let top = rc.top + (rc.bottom - rc.top - bs) / 2;
        let bx = RECT { left: rc.left + sc(1), top, right: rc.left + sc(1) + bs, bottom: top + bs };
        let (fillc, edge) = if checked && enabled { (p.check, p.check) } else { (p.surface, if hot && enabled { p.text } else { p.muted }) };
        let br = CreateSolidBrush(fillc);
        let pen = CreatePen(0, 1, edge);
        let ob = SelectObject(hdc, br as _);
        let op = SelectObject(hdc, pen as _);
        let rad = if radio { bs } else { sc(4) };
        RoundRect(hdc, bx.left, bx.top, bx.right, bx.bottom, rad, rad);
        SelectObject(hdc, ob);
        SelectObject(hdc, op);
        DeleteObject(br as _);
        DeleteObject(pen as _);
        if checked {
            let mark = if enabled { p.bg } else { p.muted };
            if radio {
                let d = RECT { left: bx.left + sc(4), top: bx.top + sc(4), right: bx.right - sc(4), bottom: bx.bottom - sc(4) };
                let b2 = CreateSolidBrush(mark);
                let ob = SelectObject(hdc, b2 as _);
                let pn = CreatePen(0, 1, mark);
                let op = SelectObject(hdc, pn as _);
                windows_sys::Win32::Graphics::Gdi::Ellipse(hdc, d.left, d.top, d.right, d.bottom);
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                DeleteObject(b2 as _);
                DeleteObject(pn as _);
            } else {
                let pen = CreatePen(0, sc(2).max(2), mark);
                let op = SelectObject(hdc, pen as _);
                MoveToEx(hdc, bx.left + sc(3), bx.top + sc(7), null_mut());
                LineTo(hdc, bx.left + sc(6), bx.top + sc(10));
                LineTo(hdc, bx.left + sc(11), bx.top + sc(4));
                SelectObject(hdc, op);
                DeleteObject(pen as _);
            }
        }
        let tr = RECT { left: bx.right + sc(6), top: rc.top, right: rc.right, bottom: rc.bottom };
        let old = SelectObject(hdc, font as _);
        SetBkMode(hdc, 1);
        SetTextColor(hdc, if enabled { p.text } else { p.muted });
        let mut w = wide(&label);
        let mut r2 = tr;
        DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r2, flags | DT_LEFT);
        if focus && !hide_focus {
            let mut m = tr;
            DrawTextW(hdc, w.as_mut_ptr(), -1, &mut m, flags | DT_LEFT | 0x0400 /* DT_CALCRECT */);
            let h = m.bottom - m.top;
            let fr = RECT { left: tr.left - sc(2), top: rc.top + (rc.bottom - rc.top - h) / 2 - sc(1), right: m.right + sc(2), bottom: rc.top + (rc.bottom - rc.top + h) / 2 + sc(1) };
            SetTextColor(hdc, p.text);
            windows_sys::Win32::Graphics::Gdi::DrawFocusRect(hdc, &fr);
        }
        SelectObject(hdc, old);
        return;
    }
    // Bouton poussoir (ou case « bouton » de la barre de mise en forme)
    let active = pushed || (pushlike && checked);
    let bg = if !enabled { p.bg } else if active { p.btn_down } else if hot { p.btn_hot } else { p.btn };
    let edge = if pushlike && checked && enabled { p.check } else { p.btn_border };
    let br = CreateSolidBrush(bg);
    let pen = CreatePen(0, 1, edge);
    let ob = SelectObject(hdc, br as _);
    let op = SelectObject(hdc, pen as _);
    RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, sc(6), sc(6));
    SelectObject(hdc, ob);
    SelectObject(hdc, op);
    DeleteObject(br as _);
    DeleteObject(pen as _);
    let old = SelectObject(hdc, font as _);
    SetBkMode(hdc, 1);
    SetTextColor(hdc, if enabled { p.text } else { p.muted });
    let mut w = wide(&label);
    let mut r = *rc;
    if pushed {
        r.top += 1;
        r.left += 1;
    }
    DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, flags | DT_CENTER);
    SelectObject(hdc, old);
    if focus && !hide_focus {
        let fr = RECT { left: rc.left + sc(3), top: rc.top + sc(3), right: rc.right - sc(3), bottom: rc.bottom - sc(3) };
        SetTextColor(hdc, p.text);
        windows_sys::Win32::Graphics::Gdi::DrawFocusRect(hdc, &fr);
    }
}

// ---------------------------------------------------------------- Barre de menus (sombre)
// Messages non documentés envoyés pour dessiner la barre de menus (« UAH ») : seul moyen de
// l'assombrir. Structures publiées par la communauté (win32-darkmode) et stables depuis Windows 10.
const WM_UAHDRAWMENU: u32 = 0x0091;
const WM_UAHDRAWMENUITEM: u32 = 0x0092;

#[repr(C)]
struct UahMenu {
    hmenu: HMENU,
    hdc: HDC,
    flags: u32,
}

#[repr(C)]
struct UahDrawMenuItem {
    dis: windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT,
    um: UahMenu,
    position: i32,
}

/// À appeler en tête de la procédure d'une fenêtre ayant une barre de menus.
/// Renvoie Some(résultat) si le message a été traité.
pub unsafe fn menubar_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, font: HFONT) -> Option<LRESULT> {
    if !is_dark() {
        return None;
    }
    let p = pal();
    match msg {
        WM_UAHDRAWMENU => {
            let um = &*(lp as *const UahMenu);
            let mut mbi: MENUBARINFO = std::mem::zeroed();
            mbi.cbSize = std::mem::size_of::<MENUBARINFO>() as u32;
            GetMenuBarInfo(hwnd, OBJID_MENU, 0, &mut mbi);
            let mut wr: RECT = std::mem::zeroed();
            GetWindowRect(hwnd, &mut wr);
            let mut r = mbi.rcBar;
            r.left -= wr.left;
            r.right -= wr.left;
            r.top -= wr.top;
            r.bottom -= wr.top;
            r.right = wr.right - wr.left; // jusqu'au bord droit de la fenêtre
            fill(um.hdc, &r, p.menu_bar);
            Some(1)
        }
        WM_UAHDRAWMENUITEM => {
            let item = &*(lp as *const UahDrawMenuItem);
            let mut buf = [0u16; 128];
            let n = GetMenuStringW(item.um.hmenu, item.position as u32, buf.as_mut_ptr(), buf.len() as i32, MF_BYPOSITION);
            let label = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
            let st = item.dis.itemState;
            let hot = st & (0x0040 /* ODS_HOTLIGHT */ | 0x0001 /* ODS_SELECTED */) != 0;
            let disabled = st & (0x0002 /* ODS_GRAYED */ | 0x0004 /* ODS_DISABLED */) != 0;
            let inactive = st & 0x0080 /* ODS_INACTIVE */ != 0;
            let rc = item.dis.rcItem;
            fill(item.um.hdc, &rc, if hot { p.menu_hot } else { p.menu_bar });
            let mut flags = DT_CENTER | DT_SINGLELINE | DT_VCENTER;
            if st & 0x0100 /* ODS_NOACCEL */ != 0 {
                flags |= 0x0010_0000;
            }
            let old = SelectObject(item.um.hdc, font as _);
            SetBkMode(item.um.hdc, 1);
            SetTextColor(item.um.hdc, if disabled || inactive { p.muted } else { p.text });
            let mut w = wide(&label);
            let mut r = rc;
            DrawTextW(item.um.hdc, w.as_mut_ptr(), -1, &mut r, flags);
            SelectObject(item.um.hdc, old);
            Some(0)
        }
        WM_NCPAINT | WM_NCACTIVATE => {
            let r = DefWindowProcW(hwnd, msg, wp, lp);
            // Ligne claire que Windows dessine sous la barre de menus : recouverte
            let mut cr: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut cr);
            let mut pts = [windows_sys::Win32::Foundation::POINT { x: cr.left, y: cr.top }, windows_sys::Win32::Foundation::POINT { x: cr.right, y: cr.bottom }];
            windows_sys::Win32::Graphics::Gdi::MapWindowPoints(hwnd, null_mut(), pts.as_mut_ptr(), 2);
            let mut wr: RECT = std::mem::zeroed();
            GetWindowRect(hwnd, &mut wr);
            let line = RECT { left: pts[0].x - wr.left, top: pts[0].y - wr.top - 1, right: pts[1].x - wr.left, bottom: pts[0].y - wr.top };
            let hdc = GetWindowDC(hwnd);
            fill(hdc, &line, p.menu_bar);
            ReleaseDC(hwnd, hdc);
            Some(r)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structures_barre_de_menus() {
        // Disposition attendue par Windows (UAHDRAWMENUITEM) en 64 bits
        assert_eq!(std::mem::size_of::<windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT>(), 64);
        assert_eq!(std::mem::offset_of!(UahDrawMenuItem, um), 64);
        assert_eq!(std::mem::offset_of!(UahDrawMenuItem, position), 88);
    }

    #[test]
    fn choix_du_theme() {
        assert!(!dark_from(0, true, false));
        assert!(dark_from(0, true, true));
        assert!(!dark_from(1, true, true));
        assert!(dark_from(2, true, false));
        // Windows trop ancien (ex. 2016 LTSB) : toujours clair
        assert!(!dark_from(2, false, true));
        assert!(!dark_from(0, false, true));
    }

    #[test]
    fn palettes_contrastees() {
        fn lum(c: u32) -> f64 {
            let (r, g, b) = ((c & 0xFF) as f64, ((c >> 8) & 0xFF) as f64, ((c >> 16) & 0xFF) as f64);
            0.2126 * r + 0.7152 * g + 0.0722 * b
        }
        for p in [LIGHT, DARK] {
            assert!((lum(p.text) - lum(p.bg)).abs() > 150.0);
            assert!((lum(p.text) - lum(p.surface)).abs() > 150.0);
            assert!((lum(p.muted) - lum(p.bg)).abs() > 60.0);
        }
    }
}
