// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Interface Win32 native : fenêtre de gestion (redimensionnable), fenêtre Paramètres,
//! mini-fenêtre de choix, icône de notification. Thème clair / sombre : voir theme.rs.

use std::cell::{Cell, RefCell};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, FillRect,
    GetMonitorInfoW, InvalidateRect, MonitorFromPoint, MonitorFromRect, MonitorFromWindow, RoundRect,
    SelectObject, SetBkColor, SetBkMode, SetTextColor, HDC, HFONT, MONITORINFO, DT_CENTER,
    DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTONULL,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_OVERWRITEPROMPT,
    OFN_PATHMUSTEXIST,
};
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, INITCOMMONCONTROLSEX, LVCOLUMNW, LVITEMW, NMHDR, NMLISTVIEW,
    NMLVCUSTOMDRAW, DRAWITEMSTRUCT,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, GetKeyNameTextW, GetKeyState, MapVirtualKeyW, RegisterHotKey, SetFocus,
    UnregisterHotKey,
};
use windows_sys::Win32::UI::Shell::{
    DefSubclassProc, SetWindowSubclass, Shell_NotifyIconW, NOTIFYICONDATAW, NIF_ICON, NIF_INFO,
    NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::config::{self, Config, Placement, Snippet, MAX_ABBR_LEN, MAX_PREFIX_LEN, MOD_ALT, MOD_CONTROL, MOD_SHIFT};
use crate::fieldcheck;
use crate::help;
use crate::hook;
use crate::insert;
use crate::picture::{self, ImageData};
use crate::theme::{self, pal};
use crate::util::{self, get_text, sc, set_text, wide, APP_NAME, APP_VERSION, BUILD_DATE};

// ---------------------------------------------------------------- Identifiants
const IDC_SEARCH: u16 = 101;
const IDC_LIST: u16 = 102;
const IDC_ABBR: u16 = 103;
const IDC_LABEL: u16 = 104;
const IDC_TEXT: u16 = 105;
const IDC_NEW: u16 = 106;
const IDC_SAVE: u16 = 107;
const IDC_DELETE: u16 = 108;
const IDC_SECRET: u16 = 109;
const IDC_PREFIX: u16 = 110;
const IDC_HOTKEY: u16 = 111;
const IDC_SEUIL: u16 = 112;
const IDC_AUTOSTART: u16 = 113;
const IDC_ACTIVE: u16 = 114;
const IDC_APPLY: u16 = 115;
const IDC_HOTKEY_WIN: u16 = 117;
const IDC_PW1: u16 = 118;
const IDC_PW2: u16 = 119;
const IDC_THUMB: u16 = 120;
const IDC_IMG_FILE: u16 = 121;
const IDC_IMG_PASTE: u16 = 122;
const IDC_IMG_DEL: u16 = 123;
const IDC_IMG_POS: u16 = 124;
const IDC_IMG_WIDTH: u16 = 125;
const IDC_FMT_BOLD: u16 = 130;
const IDC_FMT_ITALIC: u16 = 131;
const IDC_FMT_UNDER: u16 = 132;
const IDC_FMT_STRIKE: u16 = 133;
const IDC_FMT_SIZE: u16 = 134;
const IDC_FMT_COLOR: u16 = 135;
const IDC_FMT_HIGH: u16 = 136;
const IDC_FMT_CLEAR: u16 = 137;
const IDC_FONT: u16 = 138;
const IDC_ENTER: u16 = 139;
const IDC_FMT_MARKS: u16 = 140;
const IDC_FMT_PAGE: u16 = 141;
const IDC_TXT_FONT: u16 = 142;
const IDC_TXT_FONT_RESET: u16 = 143;
const IDC_ANYWHERE: u16 = 144;
const IDC_DUP: u16 = 145;
const IDC_SETTINGS_BTN: u16 = 146;
const IDC_NEW_SECRET: u16 = 147;
const IDC_P_EDIT: u16 = 150;
const IDC_P_LIST: u16 = 151;
const IDC_HK_CLEAR_WIN: u16 = 152;
const IDC_HK_CLEAR: u16 = 153;
const IDC_THEME: u16 = 154;
const IDC_SET_OK: u16 = 155;
const IDC_SET_CANCEL: u16 = 156;
const IDC_HIDE_ABBR: u16 = 157;

const IDM_IMPORT: u16 = 201;
const IDM_EXPORT: u16 = 202;
const IDM_OPENDIR: u16 = 203;
const IDM_QUIT: u16 = 204;
const IDM_HELP: u16 = 205;
const IDM_ABOUT: u16 = 206;
const IDM_SHOW: u16 = 207;
const IDM_TOGGLE: u16 = 208;
const IDM_PICKER: u16 = 209;
const IDM_AUTOSTART: u16 = 210;
const IDM_REHOOK: u16 = 211;
const IDM_RESET_ONE: u16 = 212;
const IDM_RESET_ALL: u16 = 213;
const IDM_SETTINGS: u16 = 214;
const IDM_THEME_AUTO: u16 = 215;
const IDM_THEME_LIGHT: u16 = 216;
const IDM_THEME_DARK: u16 = 217;
const IDM_PAGE_DARK: u16 = 218;
const IDM_DIAG_FIELD: u16 = 219;
const IDM_LIVE_FIELD: u16 = 220;

const WM_APP_TRAY: u32 = 0x8000 + 1;
pub const WM_APP_SHOW: u32 = 0x8000 + 2;
pub const WM_APP_QUIT: u32 = 0x8000 + 3;
pub const WM_APP_HELP: u32 = 0x8000 + 4;
const HOTKEY_PICKER: i32 = 1;
const HOTKEY_WINDOW: i32 = 2;
const TIMER_HOOKCHECK: usize = 1;
const TIMER_WATCHDOG: usize = 2;
const TIMER_STATS: usize = 3;
const TIMER_DIAG: usize = 4;
/// Délai laissé pour cliquer dans le champ à diagnostiquer.
const DIAG_DELAY_S: u32 = 5;
#[cfg(feature = "test-unhook")]
const TIMER_TEST_UNHOOK: usize = 99;
const WM_INPUT_: u32 = 0x00FF;
const WM_POWERBROADCAST_: u32 = 0x0218;

thread_local! {
    static WATCH: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
    /// Barre d'état : (message, résumé)
    static STATUS: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) };
    /// Cadres de regroupement de la fenêtre principale (coordonnées écran de la zone cliente)
    static MAIN_CARDS: RefCell<Vec<(RECT, &'static str)>> = const { RefCell::new(Vec::new()) };
    /// Infobulles (fenêtres indépendantes : thème appliqué à part)
    static TIPS: RefCell<Vec<isize>> = const { RefCell::new(Vec::new()) };
    /// Valeurs des champs « raccourci » : (fenêtre, (modificateurs, touche))
    static HOTKEYS: RefCell<Vec<(isize, (u32, u32))>> = const { RefCell::new(Vec::new()) };
}
static RAW_KEYS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub const MAIN_CLASS: &str = "FrappeExpressMain";
const POPUP_CLASS: &str = "FrappeExpressPopup";
const SETTINGS_CLASS: &str = "FrappeExpressSettings";
const LIVE_CLASS: &str = "FrappeExpressLive";
const TILE_CLASS: &str = "FrappeExpressPrefixTile";
/// Nouveau résultat d'analyse en direct disponible.
const WM_APP_LIVE: u32 = 0x8000 + 5;
static LIVE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LIVE_GEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LIVE_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static LIVE_REPORT: std::sync::Mutex<Option<fieldcheck::Report>> = std::sync::Mutex::new(None);
/// Intervalle entre deux analyses du champ actif.
const LIVE_PERIOD_MS: u64 = 600;

/// Masque affiché à la place d'un mot de passe (jamais sa longueur réelle).
pub const MASK: &str = "••••••••";

// Couleurs fixes (identiques dans les deux thèmes ; le reste : theme::pal())
pub const WHITE: u32 = 0x00FFFFFF;
const GREEN: u32 = 0x00327D2E; // RGB(46, 125, 50)
const GREEN_DARK: u32 = 0x00205E1B;
const ORANGE: u32 = 0x00227EE6; // RGB(230, 126, 34)
const ORANGE_DARK: u32 = 0x001062C4;
const TAN_BTN: u32 = 0x005A84AC; // RGB(172, 132, 90) : beige-or du logo
const TAN_BTN_DARK: u32 = 0x00406487; // RGB(135, 100, 64)
const VIOLET: u32 = 0x009A3D6A; // RGB(106, 61, 154) : création d'un mot de passe
const VIOLET_DARK: u32 = 0x00782C52;

// ListView / contrôles communs
const LVM_FIRST: u32 = 0x1000;
const LVM_DELETEALLITEMS: u32 = LVM_FIRST + 9;
const LVM_GETNEXTITEM: u32 = LVM_FIRST + 12;
const LVM_GETITEMRECT: u32 = LVM_FIRST + 14;
const LVM_ENSUREVISIBLE: u32 = LVM_FIRST + 19;
const LVM_SCROLL: u32 = LVM_FIRST + 20;
const LVM_SETCOLUMNWIDTH: u32 = LVM_FIRST + 30;
const LVM_GETTOPINDEX: u32 = LVM_FIRST + 39;
const LVM_SETITEMSTATE: u32 = LVM_FIRST + 43;
const LVM_GETITEMSTATE: u32 = LVM_FIRST + 44;
const LVM_SETEXTENDEDLISTVIEWSTYLE: u32 = LVM_FIRST + 54;
const LVM_INSERTITEMW: u32 = LVM_FIRST + 77;
const LVM_SETITEMTEXTW: u32 = LVM_FIRST + 116;
const LVM_INSERTCOLUMNW: u32 = LVM_FIRST + 97;
const LVN_ITEMCHANGED: u32 = 0u32.wrapping_sub(101);
const NM_DBLCLK: u32 = 0u32.wrapping_sub(3);
const NM_CUSTOMDRAW: u32 = 0u32.wrapping_sub(12);
const NM_RCLICK: u32 = 0u32.wrapping_sub(5);
const LVN_COLUMNCLICK: u32 = 0u32.wrapping_sub(108);
const LVIS_SELECTED: u32 = 2;
const LVIS_FOCUSED: u32 = 1;
const LVNI_SELECTED: usize = 2;
const LVIF_TEXT: u32 = 1;
const LVCF_FMT: u32 = 1;
const LVCF_WIDTH: u32 = 2;
const LVCF_TEXT: u32 = 4;
const LVCFMT_RIGHT: i32 = 1;
const CDDS_PREPAINT: u32 = 1;
const CDDS_ITEMPREPAINT: u32 = 0x10001;
const CDRF_NEWFONT: isize = 2;
const CDRF_NOTIFYITEMDRAW: isize = 0x20;
const EM_SETCUEBANNER: u32 = 0x1501;
const EM_SETLIMITTEXT_: u32 = 0x00C5;
const EM_SETREADONLY_: u32 = 0x00CF;
const EM_SETPASSWORDCHAR_: u32 = 0x00CC;
const EM_SETBKGNDCOLOR_: u32 = 0x0443;
const BST_CHECKED_: usize = 1;
const ODS_SELECTED_: u32 = 0x0001;
const ODS_DISABLED_: u32 = 0x0004;
const ODS_FOCUS_: u32 = 0x0010;
const ODS_NOFOCUSRECT_: u32 = 0x0200;
const ODS_NOACCEL_: u32 = 0x0100;
const TTM_ADDTOOLW: u32 = 0x0400 + 50;
const TTM_SETMAXTIPWIDTH: u32 = 0x0400 + 24;

// ---------------------------------------------------------------- Mise en page (pixels à 96 ppp)
const BANNER: i32 = 60;
const STATUS_H: i32 = 24;
/// Hauteur minimale du cadre « Détail du texte » (zone de texte de 120 px).
const DETAIL_H: i32 = 472;
const LEFT_MIN: i32 = 380;
const RIGHT_MIN: i32 = 535;
/// Zone cliente minimale et par défaut de la fenêtre principale.
const MIN_CW: i32 = 30 + LEFT_MIN + RIGHT_MIN;
const MIN_CH: i32 = BANNER + 8 + DETAIL_H + 8 + STATUS_H;
const DEF_CW: i32 = 1000;
const DEF_CH: i32 = MIN_CH + 70;
const SET_CW: i32 = 640;
const SET_CH: i32 = 584;
const SET_BANNER: i32 = 44;

// ---------------------------------------------------------------- État global (thread UI)
#[derive(Clone, Copy)]
struct Handles {
    main: HWND,
    search: HWND,
    list: HWND,
    mode_lbl: HWND,
    abbr_lbl: HWND,
    abbr: HWND,
    label_lbl: HWND,
    label: HWND,
    font_lbl: HWND,
    txt_font: HWND,
    txt_font_reset: HWND,
    text_lbl: HWND,
    text: HWND,
    fmt_bold: HWND,
    fmt_italic: HWND,
    fmt_under: HWND,
    fmt_strike: HWND,
    fmt_size: HWND,
    fmt_color: HWND,
    fmt_high: HWND,
    fmt_clear: HWND,
    fmt_marks: HWND,
    fmt_page: HWND,
    chk_secret: HWND,
    chk_enter: HWND,
    chk_anywhere: HWND,
    chk_hide_abbr: HWND,
    pw_lbl1: HWND,
    pw_lbl2: HWND,
    pw1: HWND,
    pw2: HWND,
    secret_dots: HWND,
    secret_info: HWND,
    trig_lbl: HWND,
    hint_lbl: HWND,
    img_lbl: HWND,
    thumb: HWND,
    b_img_file: HWND,
    b_img_paste: HWND,
    b_img_del: HWND,
    img_pos_lbl: HWND,
    img_pos: HWND,
    img_w_lbl: HWND,
    img_w: HWND,
    img_px_lbl: HWND,
    b_new: HWND,
    b_new_secret: HWND,
    b_save: HWND,
    b_dup: HWND,
    b_delete: HWND,
    b_settings: HWND,
    // Fenêtre Paramètres
    settings: HWND,
    prefix: HWND,
    hotkey: HWND,
    hotkey_win: HWND,
    seuil: HWND,
    theme: HWND,
    font_btn: HWND,
    chk_active: HWND,
    chk_auto: HWND,
    note_lbl: HWND,
    font_note: HWND,
    // Mini-fenêtre
    popup: HWND,
    p_edit: HWND,
    p_list: HWND,
    p_preview: HWND,
    p_hint: HWND,
    menu_view: HMENU,
    menu_tools: HMENU,
    font: HFONT,
    font_bold: HFONT,
    font_title: HFONT,
    /// Police des pastilles du préfixe (2.2.5)
    font_tile: HFONT,
    tile_abbr: HWND,
    tile_set: HWND,
    p_name: HWND,
    p_example: HWND,
    font_text: HFONT,
    taskbar_msg: u32,
}

impl Handles {
    const fn empty() -> Self {
        let n = null_mut();
        Handles {
            main: n, search: n, list: n, mode_lbl: n, abbr_lbl: n, abbr: n, label_lbl: n, label: n, font_lbl: n,
            txt_font: n, txt_font_reset: n, text_lbl: n, text: n, fmt_bold: n, fmt_italic: n, fmt_under: n,
            fmt_strike: n, fmt_size: n, fmt_color: n, fmt_high: n, fmt_clear: n, fmt_marks: n, fmt_page: n,
            chk_secret: n, chk_enter: n, chk_anywhere: n, chk_hide_abbr: n, pw_lbl1: n, pw_lbl2: n, pw1: n, pw2: n,
            secret_dots: n, secret_info: n, trig_lbl: n, hint_lbl: n, img_lbl: n, thumb: n, b_img_file: n,
            b_img_paste: n, b_img_del: n, img_pos_lbl: n, img_pos: n, img_w_lbl: n, img_w: n, img_px_lbl: n,
            b_new: n, b_new_secret: n, b_save: n, b_dup: n, b_delete: n, b_settings: n, settings: n, prefix: n, hotkey: n,
            hotkey_win: n, seuil: n, theme: n, font_btn: n, chk_active: n, chk_auto: n, note_lbl: n,
            font_note: n, popup: n, p_edit: n, p_list: n, p_preview: n, p_hint: n, menu_view: n, menu_tools: n, font: n,
            font_bold: n, font_title: n, font_tile: n, tile_abbr: n, tile_set: n, p_name: n, p_example: n, font_text: n, taskbar_msg: 0,
        }
    }
}

/// Mode d'affichage de la zone « texte » de l'éditeur.
#[derive(Clone, Copy, PartialEq)]
enum TextMode {
    /// Texte normal (zone multiligne)
    Normal,
    /// Mot de passe en cours de saisie (deux champs masqués)
    NewSecret,
    /// Mot de passe enregistré : non consultable, non modifiable
    SavedSecret,
}

struct State {
    cfg: Config,
    /// Ligne de la liste -> index dans cfg.textes
    visible: Vec<usize>,
    /// Texte en cours d'édition (None = nouveau)
    current: Option<usize>,
    dirty: bool,
    loading: bool,
    refreshing: bool,
    mode: TextMode,
    /// Image de l'élément en cours d'édition
    cur_image: Option<ImageData>,
    /// Police propre de l'élément en cours d'édition (None : police du collage enrichi)
    cur_font: Option<crate::rich::Font>,
    /// Vignette prête à dessiner (DIB 24 bits)
    thumb_dib: Option<Vec<u8>>,
    popup_items: Vec<usize>,
    popup_target: isize,
    balloon_done: bool,
    picker_ok: bool,
    /// Compteurs d'usage modifiés, à enregistrer
    stats_dirty: bool,
    window_ok: bool,
    /// Abréviations transmises au crochet, par génération (les deux dernières)
    trig_snap: Vec<(u16, Vec<String>)>,
    /// Fenêtre principale déjà affichée une fois (restauration de l'état « agrandie »)
    shown_once: bool,
}

thread_local! {
    static H: Cell<Handles> = const { Cell::new(Handles::empty()) };
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn h() -> Handles {
    H.with(|c| c.get())
}

fn set_h(f: impl FnOnce(&mut Handles)) {
    let mut hs = h();
    f(&mut hs);
    H.with(|c| c.set(hs));
}

/// Accès à l'état. RÈGLE : aucun appel Win32 susceptible d'envoyer un message dans la closure.
fn st<R>(f: impl FnOnce(&mut State) -> R) -> R {
    ST.with(|s| f(s.borrow_mut().as_mut().expect("état non initialisé")))
}

/// Lecture non bloquante de l'état (utilisable pendant la peinture).
fn try_st<R>(f: impl FnOnce(&State) -> R) -> Option<R> {
    ST.with(|s| s.try_borrow().ok().and_then(|b| b.as_ref().map(f)))
}

fn send(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe { SendMessageW(hwnd, msg, w, l) }
}

fn loword(v: usize) -> u16 {
    (v & 0xFFFF) as u16
}
fn hiword(v: usize) -> u16 {
    ((v >> 16) & 0xFFFF) as u16
}

/// Pixels écran -> pixels à 96 ppp.
fn unsc(v: i32) -> i32 {
    (v as i64 * 96 / util::dpi().max(96) as i64) as i32
}

// ---------------------------------------------------------------- Création de contrôles
#[allow(clippy::too_many_arguments)]
fn ctl(parent: HWND, class: &str, text: &str, style: u32, ex: u32, x: i32, y: i32, w: i32, hgt: i32, id: u16, font: HFONT) -> HWND {
    let c = wide(class);
    let t = wide(text);
    unsafe {
        let hwnd = CreateWindowExW(
            ex,
            c.as_ptr(),
            t.as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            sc(x),
            sc(y),
            sc(w),
            sc(hgt),
            parent,
            id as usize as HMENU,
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
        hwnd
    }
}

/// Déplace un contrôle (coordonnées à 96 ppp).
fn place(hwnd: HWND, x: i32, y: i32, w: i32, hgt: i32) {
    unsafe {
        MoveWindow(hwnd, sc(x), sc(y), sc(w.max(1)), sc(hgt.max(1)), 0);
    }
}

pub fn make_font(pt: i32, weight: i32, face: &str) -> HFONT {
    let f = wide(face);
    let height = -((pt as i64 * util::dpi() as i64 + 36) / 72) as i32;
    unsafe { CreateFontW(height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, f.as_ptr()) }
}

fn is_checked(hwnd: HWND) -> bool {
    send(hwnd, BM_GETCHECK, 0, 0) as usize == BST_CHECKED_
}
fn set_checked(hwnd: HWND, on: bool) {
    send(hwnd, BM_SETCHECK, if on { 1 } else { 0 }, 0);
}
fn enable(hwnd: HWND, on: bool) {
    unsafe {
        EnableWindow(hwnd, if on { 1 } else { 0 });
    }
}
fn show(hwnd: HWND, on: bool) {
    unsafe {
        ShowWindow(hwnd, if on { SW_SHOW } else { SW_HIDE });
    }
}

/// Infobulle d'un contrôle (texte copié par Windows).
fn add_tip(tip: HWND, parent: HWND, ctl: HWND, text: &str) {
    if tip.is_null() || ctl.is_null() {
        return;
    }
    let mut w = wide(text);
    let mut ti: windows_sys::Win32::UI::Controls::TTTOOLINFOW = unsafe { std::mem::zeroed() };
    ti.cbSize = std::mem::size_of::<windows_sys::Win32::UI::Controls::TTTOOLINFOW>() as u32;
    ti.uFlags = 0x0001 | 0x0010; // TTF_IDISHWND | TTF_SUBCLASS
    ti.hwnd = parent;
    ti.uId = ctl as usize;
    ti.lpszText = w.as_mut_ptr();
    send(tip, TTM_ADDTOOLW, 0, &ti as *const _ as isize);
}

fn create_tooltip(parent: HWND) -> HWND {
    unsafe {
        let tip = CreateWindowExW(
            WS_EX_TOPMOST,
            wide("tooltips_class32").as_ptr(),
            std::ptr::null(),
            WS_POPUP | 0x01 /* TTS_ALWAYSTIP */ | 0x02, /* TTS_NOPREFIX */
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            parent,
            null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        send(tip, TTM_SETMAXTIPWIDTH, 0, sc(360) as isize);
        TIPS.with(|t| t.borrow_mut().push(tip as isize));
        theme::style_control(tip);
        tip
    }
}

// ---------------------------------------------------------------- Raccourcis clavier globaux
fn key_name(vk: u32) -> String {
    match vk {
        0 => "aucun".into(),
        0x20 => "Espace".into(),
        0x0D => "Entrée".into(),
        0x2D => "Inser".into(),
        0x2E => "Suppr".into(),
        0x24 => "Origine".into(),
        0x23 => "Fin".into(),
        0x21 => "Page préc.".into(),
        0x22 => "Page suiv.".into(),
        0x25 => "Gauche".into(),
        0x26 => "Haut".into(),
        0x27 => "Droite".into(),
        0x28 => "Bas".into(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).map(|c| c.to_string()).unwrap_or_default(),
        _ => unsafe {
            let scan = MapVirtualKeyW(vk, 0);
            let mut buf = [0u16; 64];
            let n = GetKeyNameTextW((scan << 16) as i32, buf.as_mut_ptr(), 64);
            if n > 0 { String::from_utf16_lossy(&buf[..n as usize]) } else { format!("Touche {}", vk) }
        },
    }
}

pub fn format_hotkey(mods: u32, vk: u32) -> String {
    if vk == 0 {
        return "aucun".into();
    }
    let mut s = String::new();
    if mods & MOD_CONTROL != 0 { s.push_str("Ctrl+"); }
    if mods & MOD_ALT != 0 { s.push_str("Alt+"); }
    if mods & MOD_SHIFT != 0 { s.push_str("Maj+"); }
    s.push_str(&key_name(vk));
    s
}

/// (Ré)enregistre un raccourci global. Renvoie false s'il est déjà pris par une autre application.
fn register_hotkey(id: i32, mods: u32, vk: u32) -> bool {
    let main = h().main;
    unsafe {
        UnregisterHotKey(main, id);
        if vk == 0 {
            return true;
        }
        RegisterHotKey(main, id, mods | 0x4000 /* MOD_NOREPEAT */, vk) != 0
    }
}

// ---------------------------------------------------------------- Champs « raccourci » (saisie d'une combinaison)
// Remplacent le contrôle Windows « msctls_hotkey32 », qui ne suit pas le thème sombre :
// zone en lecture seule ; la combinaison tapée y est inscrite ; Retour arrière ou Suppr la vide.
fn hotkey_value(hwnd: HWND) -> (u32, u32) {
    HOTKEYS.with(|v| v.borrow().iter().find(|e| e.0 == hwnd as isize).map(|e| e.1).unwrap_or((0, 0)))
}

fn set_hotkey_ctl(hwnd: HWND, mods: u32, vk: u32) {
    HOTKEYS.with(|v| {
        let mut v = v.borrow_mut();
        match v.iter_mut().find(|e| e.0 == hwnd as isize) {
            Some(e) => e.1 = (mods, vk),
            None => v.push((hwnd as isize, (mods, vk))),
        }
    });
    let label = if vk == 0 { String::new() } else { format_hotkey(mods, vk).replace('+', " + ") };
    set_text(hwnd, &label);
}

fn get_hotkey_ctl(hwnd: HWND) -> (u32, u32) {
    hotkey_value(hwnd)
}

fn current_mods() -> u32 {
    let mut m = 0;
    unsafe {
        if GetKeyState(0x11) < 0 { m |= MOD_CONTROL; }
        if GetKeyState(0x12) < 0 { m |= MOD_ALT; }
        if GetKeyState(0x10) < 0 { m |= MOD_SHIFT; }
    }
    m
}

fn is_modifier_key(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0xA0..=0xA5 | 0x5B | 0x5C | 0x14 | 0x90 | 0x91)
}

unsafe extern "system" fn hotkey_field_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, _: usize) -> LRESULT {
    match msg {
        WM_GETDLGCODE => {
            // Tab / Entrée / Échap restent à la fenêtre (navigation, OK, Annuler) ; le reste au champ
            if lp != 0 {
                let m = &*(lp as *const MSG);
                let k = m.wParam as u32;
                let plain = GetKeyState(0x11) >= 0 && GetKeyState(0x12) >= 0;
                if (m.message == WM_KEYDOWN || m.message == WM_CHAR) && plain && matches!(k, 0x09 | 0x0D | 0x1B) {
                    return DefSubclassProc(hwnd, msg, wp, lp);
                }
            }
            0x0004 | 0x0080 // DLGC_WANTALLKEYS | DLGC_WANTCHARS
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = wp as u32;
            let mods = current_mods();
            if is_modifier_key(vk) {
                let mut t = String::new();
                if mods & MOD_CONTROL != 0 { t.push_str("Ctrl + "); }
                if mods & MOD_ALT != 0 { t.push_str("Alt + "); }
                if mods & MOD_SHIFT != 0 { t.push_str("Maj + "); }
                set_text(hwnd, &t);
            } else if mods == 0 && (vk == 0x08 || vk == 0x2E) {
                set_hotkey_ctl(hwnd, 0, 0);
            } else {
                set_hotkey_ctl(hwnd, mods, vk);
            }
            0
        }
        WM_KEYUP | WM_SYSKEYUP => {
            if current_mods() == 0 {
                let (m, v) = hotkey_value(hwnd);
                set_hotkey_ctl(hwnd, m, v); // combinaison incomplète abandonnée : valeur précédente
            }
            0
        }
        WM_CHAR | WM_SYSCHAR | WM_DEADCHAR | WM_SYSDEADCHAR => 0,
        WM_CONTEXTMENU | WM_PASTE | WM_CUT | WM_CLEAR => 0,
        _ => DefSubclassProc(hwnd, msg, wp, lp),
    }
}

fn hotkey_field(parent: HWND, x: i32, y: i32, w: i32, id: u16, font: HFONT) -> HWND {
    let e = ctl(parent, "EDIT", "", WS_TABSTOP | WS_BORDER | ES_READONLY as u32 | ES_AUTOHSCROLL as u32, 0, x, y, w, 24, id, font);
    send(e, EM_SETCUEBANNER, 1, wide("Aucun — cliquez ici puis tapez la combinaison").as_ptr() as isize);
    unsafe {
        SetWindowSubclass(e, Some(hotkey_field_proc), 0x484B, 0);
    }
    e
}

// ---------------------------------------------------------------- Thème
/// Applique le réglage de thème (au démarrage, sur demande, ou quand Windows change de mode).
fn apply_theme_setting() {
    let setting = st(|s| s.cfg.theme);
    theme::set_dark(theme::resolve(setting));
    let hs = h();
    for w in [hs.main, hs.settings, hs.popup, LIVE_HWND.load(std::sync::atomic::Ordering::Relaxed) as HWND] {
        theme::apply_to_window(w);
    }
    help::apply_theme();
    TIPS.with(|t| {
        for &tip in t.borrow().iter() {
            theme::style_control(tip as HWND);
        }
    });
    apply_editor_page();
    update_view_menu();
    layout_main();
    unsafe {
        InvalidateRect(hs.thumb, std::ptr::null(), 1);
    }
}

/// Zone de texte de l'éditeur à page sombre ?
fn page_dark() -> bool {
    theme::is_dark() && try_st(|s| s.cfg.page_sombre).unwrap_or(false)
}

thread_local! {
    /// Page de l'éditeur actuellement sombre (pour relire correctement les couleurs automatiques)
    static PAGE_DARK_NOW: Cell<bool> = const { Cell::new(false) };
}

/// Couleur de fond de l'éditeur selon le thème et le réglage « Zone de texte sombre ».
fn apply_editor_page() {
    let hs = h();
    if hs.text.is_null() {
        return;
    }
    let want = page_dark();
    let was = PAGE_DARK_NOW.with(|c| c.get());
    let normal = st(|s| s.mode == TextMode::Normal);
    // Relecture avec l'ancienne page, rechargement avec la nouvelle : la couleur « automatique »
    // devient claire sur page sombre et redevient noire sur page claire.
    let spans = if normal && was != want { Some(editor_get_spans()) } else { None };
    PAGE_DARK_NOW.with(|c| c.set(want));
    let bg = if want { pal().surface } else { WHITE };
    send(hs.text, EM_SETBKGNDCOLOR_, 0, bg as isize);
    if let Some(sp) = spans {
        let dirty = st(|s| std::mem::replace(&mut s.loading, true));
        editor_set_spans(&sp);
        st(|s| s.loading = dirty);
    }
    set_checked(hs.fmt_page, want);
    unsafe {
        InvalidateRect(hs.text, std::ptr::null(), 1);
    }
}

fn set_theme_setting(v: u8) {
    let r = st(|s| {
        s.cfg.theme = v;
        config::save(&s.cfg)
    });
    if let Err(e) = r {
        util::log_line(&format!("Enregistrement du thème impossible : {}", e));
    }
    send(h().theme, CB_SETCURSEL, v as usize, 0);
    apply_theme_setting();
    update_status(match v {
        1 => "Thème clair.",
        2 if !theme::dark_supported() => "Thème sombre indisponible sur cette version de Windows (Windows 10 1809 ou plus récent requis).",
        2 => "Thème sombre.",
        _ => "Thème identique à celui de Windows.",
    });
}

fn toggle_page_dark(value: Option<bool>) {
    let on = value.unwrap_or_else(|| !st(|s| s.cfg.page_sombre));
    let r = st(|s| {
        s.cfg.page_sombre = on;
        config::save(&s.cfg)
    });
    if let Err(e) = r {
        util::log_line(&format!("Enregistrement du réglage de page impossible : {}", e));
    }
    apply_editor_page();
    update_view_menu();
    unsafe {
        SetFocus(h().text);
    }
}

fn update_view_menu() {
    let hs = h();
    if hs.menu_view.is_null() {
        return;
    }
    let (t, page) = st(|s| (s.cfg.theme, s.cfg.page_sombre));
    unsafe {
        CheckMenuRadioItem(hs.menu_view, IDM_THEME_AUTO as u32, IDM_THEME_DARK as u32, (IDM_THEME_AUTO + t as u16) as u32, MF_BYCOMMAND);
        CheckMenuItem(hs.menu_view, IDM_PAGE_DARK as u32, if page { MF_CHECKED } else { MF_UNCHECKED });
        EnableMenuItem(hs.menu_view, IDM_PAGE_DARK as u32, if theme::is_dark() { MF_ENABLED } else { MF_GRAYED });
        let dis = if theme::dark_supported() { MF_ENABLED } else { MF_GRAYED };
        EnableMenuItem(hs.menu_view, IDM_THEME_DARK as u32, dis);
    }
}

// ---------------------------------------------------------------- Lancement
pub fn run(start_hidden: bool, open_help_at_start: bool) -> i32 {
    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: 0x1 | 0x4 | 0x8 | 0x4000, // LISTVIEW | BAR (infobulles) | TAB | STANDARD
        };
        InitCommonControlsEx(&icc);
    }
    let first_run = !config::config_path().exists() && !util::data_dir().join("config.json").exists();
    let (cfg, warning) = config::load();
    theme::set_dark(theme::resolve(cfg.theme));

    let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };
    let mut hs = Handles::empty();
    hs.font = make_font(9, 400, "Segoe UI");
    hs.font_bold = make_font(9, 700, "Segoe UI");
    hs.font_title = make_font(15, 600, "Segoe UI Semibold");
    hs.font_tile = make_font(16, 700, "Consolas");
    hs.font_text = make_font(10, 400, "Segoe UI");
    hs.taskbar_msg = unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) };
    let placement = cfg.fenetre;

    ST.with(|s| {
        *s.borrow_mut() = Some(State {
            cfg,
            visible: Vec::new(),
            current: None,
            dirty: false,
            loading: false,
            refreshing: false,
            mode: TextMode::Normal,
            cur_image: None,
            cur_font: None,
            thumb_dib: None,
            popup_items: Vec::new(),
            popup_target: 0,
            balloon_done: false,
            picker_ok: false,
            stats_dirty: false,
            window_ok: false,
            trig_snap: Vec::new(),
            shown_once: false,
        })
    });

    unsafe {
        let icon = LoadIconW(hinst, 1 as _);
        let cursor = LoadCursorW(null_mut(), IDC_ARROW);
        let cls = wide(MAIN_CLASS);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(main_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: icon,
            hCursor: cursor,
            hbrBackground: null_mut(), // fond peint selon le thème
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: icon,
        };
        RegisterClassExW(&wc);
        let pcls = wide(POPUP_CLASS);
        let wc2 = WNDCLASSEXW { style: 0x0002_0000 /* CS_DROPSHADOW */, lpfnWndProc: Some(popup_proc), lpszClassName: pcls.as_ptr(), ..wc };
        RegisterClassExW(&wc2);
        let scls = wide(SETTINGS_CLASS);
        let wc3 = WNDCLASSEXW { lpfnWndProc: Some(settings_proc), lpszClassName: scls.as_ptr(), ..wc };
        RegisterClassExW(&wc3);
        let lcls = wide(LIVE_CLASS);
        let wc4 = WNDCLASSEXW { lpfnWndProc: Some(live_proc), lpszClassName: lcls.as_ptr(), ..wc };
        RegisterClassExW(&wc4);
        let tcls = wide(TILE_CLASS);
        let wc5 = WNDCLASSEXW { lpfnWndProc: Some(tile_proc), lpszClassName: tcls.as_ptr(), hIcon: null_mut(), hIconSm: null_mut(), ..wc };
        RegisterClassExW(&wc5);
        help::register_classes(hinst, icon);

        // Menu principal
        let menu = CreateMenu();
        let m_file = CreatePopupMenu();
        let m_view = CreatePopupMenu();
        let m_tools = CreatePopupMenu();
        let m_help = CreatePopupMenu();
        let add = |m: HMENU, id: u16, t: &str| {
            let w = wide(t);
            AppendMenuW(m, MF_STRING, id as usize, w.as_ptr());
        };
        add(m_file, IDC_NEW, "&Nouveau texte\tCtrl+N");
        add(m_file, IDC_NEW_SECRET, "Nouvelle &valeur secrète\tCtrl+Maj+N");
        AppendMenuW(m_file, MF_SEPARATOR, 0, std::ptr::null());
        add(m_file, IDM_IMPORT, "&Importer des textes…");
        add(m_file, IDM_EXPORT, "&Exporter les textes…");
        AppendMenuW(m_file, MF_SEPARATOR, 0, std::ptr::null());
        add(m_file, IDM_RESET_ALL, "Remettre à &zéro tous les compteurs d'usage…");
        AppendMenuW(m_file, MF_SEPARATOR, 0, std::ptr::null());
        add(m_file, IDM_OPENDIR, "Ouvrir le &dossier de configuration");
        AppendMenuW(m_file, MF_SEPARATOR, 0, std::ptr::null());
        add(m_file, IDM_QUIT, "&Quitter Frappe Express");
        add(m_view, IDM_THEME_AUTO, "Thème &comme Windows");
        add(m_view, IDM_THEME_LIGHT, "Thème c&lair");
        add(m_view, IDM_THEME_DARK, "Thème &sombre");
        AppendMenuW(m_view, MF_SEPARATOR, 0, std::ptr::null());
        add(m_view, IDM_PAGE_DARK, "&Zone de texte sombre (thème sombre)");
        add(m_tools, IDM_SETTINGS, "&Paramètres…\tCtrl+P");
        AppendMenuW(m_tools, MF_SEPARATOR, 0, std::ptr::null());
        add(m_tools, IDM_LIVE_FIELD, "&Analyse en direct du champ actif (valeurs secrètes)");
        add(m_tools, IDM_DIAG_FIELD, "&Diagnostiquer le champ actif (détaillé, dans 5 s)…");
        add(m_tools, IDM_REHOOK, "&Réactiver la détection clavier");
        add(m_help, IDM_HELP, "&Aide de Frappe Express\tF1");
        AppendMenuW(m_help, MF_SEPARATOR, 0, std::ptr::null());
        add(m_help, IDM_ABOUT, "À &propos de Frappe Express");
        AppendMenuW(menu, MF_POPUP, m_file as usize, wide("&Fichier").as_ptr());
        AppendMenuW(menu, MF_POPUP, m_view as usize, wide("&Affichage").as_ptr());
        AppendMenuW(menu, MF_POPUP, m_tools as usize, wide("&Outils").as_ptr());
        AppendMenuW(menu, MF_POPUP, m_help as usize, wide("A&ide").as_ptr());
        hs.menu_view = m_view;
        hs.menu_tools = m_tools;

        // Fenêtre principale : redimensionnable, taille calculée depuis la zone cliente
        let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
        let mut rc = RECT { left: 0, top: 0, right: sc(DEF_CW), bottom: sc(DEF_CH) };
        AdjustWindowRectEx(&mut rc, style, 1, WS_EX_CONTROLPARENT);
        let (ww, wh) = (rc.right - rc.left, rc.bottom - rc.top);
        let title = wide(&format!("{} — version {}", APP_NAME, APP_VERSION));
        let main = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            cls.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            ww,
            wh,
            null_mut(),
            menu,
            hinst,
            std::ptr::null(),
        );
        hs.main = main;
        H.with(|c| c.set(hs));
        build_main_controls(main);
        restore_placement(placement);

        // Fenêtre Paramètres (créée masquée, affichée à la demande)
        let sstyle = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN;
        let mut src = RECT { left: 0, top: 0, right: sc(SET_CW), bottom: sc(SET_CH) };
        AdjustWindowRectEx(&mut src, sstyle, 0, WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME);
        let settings = CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_DLGMODALFRAME,
            scls.as_ptr(),
            wide("Paramètres de Frappe Express").as_ptr(),
            sstyle,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            src.right - src.left,
            src.bottom - src.top,
            main,
            null_mut(),
            hinst,
            std::ptr::null(),
        );
        set_h(|hs| hs.settings = settings);
        build_settings_controls(settings);

        // Mini-fenêtre
        let popup = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            pcls.as_ptr(),
            wide("Frappe Express — choisir un texte").as_ptr(),
            WS_POPUP | WS_BORDER,
            0,
            0,
            sc(480),
            sc(352),
            null_mut(),
            null_mut(),
            hinst,
            std::ptr::null(),
        );
        set_h(|hs| hs.popup = popup);
        build_popup_controls(popup);
    }
    for w in [h().main, h().settings, h().popup] {
        theme::apply_to_window(w);
    }
    apply_editor_page();
    update_view_menu();
    fieldcheck::warm_up();

    // Moteur
    let (active, pm, pv, wm, wv) = st(|s| {
        (
            s.cfg.expansion_active,
            s.cfg.raccourci_modificateurs,
            s.cfg.raccourci_touche,
            s.cfg.raccourci_fenetre_modificateurs,
            s.cfg.raccourci_fenetre_touche,
        )
    });
    sync_engine();
    hook::ENABLED.store(active, std::sync::atomic::Ordering::Relaxed);
    hook::TARGET_HWND.store(h().main as isize, std::sync::atomic::Ordering::Relaxed);
    hook::start();
    let ok_p = register_hotkey(HOTKEY_PICKER, pm, pv);
    let ok_w = register_hotkey(HOTKEY_WINDOW, wm, wv);
    st(|s| {
        s.picker_ok = ok_p;
        s.window_ok = ok_w;
    });

    // Si le démarrage automatique est actif, on met à jour le chemin (exe déplacé/réinstallé)
    if util::autostart_user() {
        util::set_autostart_user(true);
    }

    load_settings_into_ui();
    refresh_list(None);
    update_sort_header();
    update_editor_tile();
    load_editor(None);
    tray_add();
    update_status("Prêt.");
    unsafe {
        SetTimer(h().main, TIMER_HOOKCHECK, 1500, None);
        // Chien de garde : entrée brute clavier reçue même fenêtre masquée (RIDEV_INPUTSINK)
        let rid = windows_sys::Win32::UI::Input::RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06, // clavier
            dwFlags: 0x0000_0100, // RIDEV_INPUTSINK
            hwndTarget: h().main,
        };
        if windows_sys::Win32::UI::Input::RegisterRawInputDevices(&rid, 1, std::mem::size_of::<windows_sys::Win32::UI::Input::RAWINPUTDEVICE>() as u32) == 0 {
            util::log_line("Avertissement : entrée brute indisponible, chien de garde du crochet inactif.");
        }
        SetTimer(h().main, TIMER_WATCHDOG, 1000, None);
        #[cfg(feature = "test-unhook")]
        SetTimer(h().main, TIMER_TEST_UNHOOK, 8000, None);
    }

    let mut busy = Vec::new();
    if !ok_p {
        busy.push(format_hotkey(pm, pv));
    }
    if !ok_w {
        busy.push(format_hotkey(wm, wv));
    }
    if !busy.is_empty() {
        tray_balloon(
            "Raccourci indisponible",
            &format!("{} déjà utilisé par une autre application. Choisissez-en un autre dans les paramètres.", busy.join(" et ")),
            true,
        );
    }
    if !start_hidden || first_run {
        show_main();
    }
    if let Some(w) = warning {
        util::warn(h().main, &w);
    }
    if first_run {
        util::info(
            h().main,
            &format!(
                "Bienvenue dans Frappe Express {} !\n\n\
                 • Tapez une abréviation précédée de « ; » (ex. ;bjr) dans n'importe quelle application : elle est remplacée par son texte.\n\
                 • {} : affiche ou masque cette fenêtre.\n\
                 • {} : ouvre la liste de vos textes pour en choisir un.\n\n\
                 L'application reste active dans la zone de notification (près de l'horloge). Touche F1 : aide illustrée.",
                APP_VERSION,
                format_hotkey(wm, wv),
                format_hotkey(pm, pv)
            ),
        );
    }
    if open_help_at_start {
        open_help();
    }

    message_loop()
}

/// Position et taille mémorisées (si elles tiennent toujours sur un écran), sinon centrée.
fn restore_placement(p: Option<Placement>) {
    let main = h().main;
    unsafe {
        let mut min = RECT { left: 0, top: 0, right: sc(MIN_CW), bottom: sc(MIN_CH) };
        AdjustWindowRectEx(&mut min, WS_OVERLAPPEDWINDOW, 1, WS_EX_CONTROLPARENT);
        if let Some(p) = p {
            let r = RECT { left: p.x, top: p.y, right: p.x + p.largeur, bottom: p.y + p.hauteur };
            let ok = p.largeur >= min.right - min.left && p.hauteur >= min.bottom - min.top && !MonitorFromRect(&r, MONITOR_DEFAULTTONULL).is_null();
            if ok {
                let mut wp: WINDOWPLACEMENT = std::mem::zeroed();
                wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
                wp.showCmd = SW_HIDE as u32;
                wp.rcNormalPosition = r;
                SetWindowPlacement(main, &wp);
                return;
            }
        }
        // Par défaut : centrée sur l'écran principal, réduite si l'écran est trop petit
        let mut wr: RECT = std::mem::zeroed();
        GetWindowRect(main, &mut wr);
        let mon = MonitorFromWindow(main, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let wa = mi.rcWork;
        let w = (wr.right - wr.left).min(wa.right - wa.left);
        let hh = (wr.bottom - wr.top).min(wa.bottom - wa.top);
        let x = wa.left + (wa.right - wa.left - w) / 2;
        let y = wa.top + (wa.bottom - wa.top - hh) / 2;
        SetWindowPos(main, null_mut(), x, y, w, hh, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// Mémorise la position de la fenêtre principale (enregistrée si elle a changé).
fn remember_placement() {
    let main = h().main;
    unsafe {
        let mut wp: WINDOWPLACEMENT = std::mem::zeroed();
        wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        if GetWindowPlacement(main, &mut wp) == 0 {
            return;
        }
        let r = wp.rcNormalPosition;
        let p = Placement {
            x: r.left,
            y: r.top,
            largeur: r.right - r.left,
            hauteur: r.bottom - r.top,
            agrandie: IsZoomed(main) != 0,
        };
        if p.largeur <= 0 || p.hauteur <= 0 {
            return;
        }
        let res = st(|s| {
            if s.cfg.fenetre == Some(p) {
                return None;
            }
            s.cfg.fenetre = Some(p);
            Some(config::save(&s.cfg))
        });
        if let Some(Err(e)) = res {
            util::log_line(&format!("Enregistrement de la position de la fenêtre impossible : {}", e));
        }
    }
}

fn message_loop() -> i32 {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if pretranslate(&msg) {
                continue;
            }
            let hs = h();
            if IsDialogMessageW(hs.main, &msg) != 0 {
                continue;
            }
            if !hs.settings.is_null() && IsDialogMessageW(hs.settings, &msg) != 0 {
                continue;
            }
            if help::is_dialog_message(&msg) {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        msg.wParam as i32
    }
}

/// État de Ctrl au moment où le message a été généré (et non à l'instant présent).
fn ctrl_down() -> bool {
    unsafe { GetKeyState(0x11) < 0 }
}

/// Raccourcis clavier propres à l'application. Renvoie true si le message est consommé.
fn pretranslate(msg: &MSG) -> bool {
    let hs = h();
    // Champs « raccourci » : les touches (Alt+lettre comprise) vont au champ, pas aux boutons de la
    // fenêtre ; seuls Tab, Entrée et Échap sans modificateur gardent leur rôle habituel.
    if (msg.hwnd == hs.hotkey || msg.hwnd == hs.hotkey_win)
        && matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP | WM_CHAR | WM_SYSCHAR)
    {
        let k = msg.wParam as u32;
        let plain = current_mods() == 0;
        let nav = plain && matches!(k, 0x09 | 0x0D | 0x1B) && matches!(msg.message, WM_KEYDOWN | WM_KEYUP | WM_CHAR);
        if !nav {
            unsafe {
                DispatchMessageW(msg);
            }
            return true;
        }
    }
    if msg.message != WM_KEYDOWN {
        return false;
    }
    let vk = msg.wParam as u32;
    if msg.hwnd == hs.p_edit || msg.hwnd == hs.p_list {
        match vk {
            0x0D => { popup_insert(); return true; }
            0x1B => { popup_cancel(); return true; }
            0x26 | 0x28 | 0x21 | 0x22 if msg.hwnd == hs.p_edit => {
                popup_move(match vk { 0x26 => -1, 0x28 => 1, 0x21 => -8, _ => 8 });
                return true;
            }
            _ => return false,
        }
    }
    let root = unsafe { GetAncestor(msg.hwnd, GA_ROOT) };
    // AltGr (= Ctrl+Alt) reste libre : indispensable pour @ # { } € sur clavier français.
    let alt = unsafe { GetKeyState(0x12) < 0 };
    let shift = unsafe { GetKeyState(0x10) < 0 };
    let ctrl = ctrl_down() && !alt;
    if root == hs.settings {
        if vk == 0x70 {
            open_help();
            return true;
        }
        return false;
    }
    if root != hs.main {
        return false;
    }
    // Éditeur enrichi : raccourcis de mise en forme, collage en texte brut,
    // raccourcis RichEdit non pris en charge neutralisés (alignement, interligne, exposant…).
    if msg.hwnd == hs.text {
        if ctrl {
            match vk {
                0x56 if shift => { editor_paste_plain(); return true; } // Ctrl+Maj+V : texte brut
                0x56 => { editor_paste_rich(); return true; } // Ctrl+V : avec mise en forme
                0x38 if shift => { toggle_marks(None); return true; } // Ctrl+Maj+8 : marques ¶
                0x47 | 0x42 => { toggle_effect(CFM_BOLD_); return true; } // Ctrl+G / Ctrl+B
                0x49 => { toggle_effect(CFM_ITALIC_); return true; } // Ctrl+I
                0x55 => { toggle_effect(CFM_UNDERLINE_); return true; } // Ctrl+U
                0x41 if shift => return true, // Ctrl+Maj+A (majuscules RichEdit) : non pris en charge
                0x43 if !shift => { editor_copy(false); return true; } // Ctrl+C
                0x58 if !shift => { editor_copy(true); return true; } // Ctrl+X
                0x41 | 0x43 | 0x58 | 0x5A | 0x59 | 0x53 | 0x4E | 0x46 | 0x50 | 0x44 => {} // A C X Z Y S N F P D
                0x30..=0x39 | 0x41..=0x5A | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2 => return true,
                _ => {}
            }
        } else if shift && !alt && vk == 0x2D {
            editor_paste_rich(); // Maj+Inser
            return true;
        } else if shift && !alt && vk == 0x2E {
            editor_copy(true); // Maj+Suppr : couper
            return true;
        } else if ctrl_down() && !alt && vk == 0x2D {
            editor_copy(false); // Ctrl+Inser : copier
            return true;
        }
    }
    match vk {
        0x70 => { open_help(); true } // F1
        0x53 if ctrl => { save_snippet(); true } // Ctrl+S
        0x4E if ctrl && shift => { new_secret_snippet(); true } // Ctrl+Maj+N
        0x4E if ctrl => { new_snippet(); true } // Ctrl+N
        0x44 if ctrl && !shift => { duplicate_snippet(); true } // Ctrl+D
        0x50 if ctrl => { open_settings(); true } // Ctrl+P
        0x46 if ctrl => { unsafe { SetFocus(hs.search); } send(hs.search, 0x00B1 /* EM_SETSEL */, 0, -1); true } // Ctrl+F
        0x2E if msg.hwnd == hs.list => { delete_snippet(); true } // Suppr dans la liste
        0x28 if msg.hwnd == hs.search => { focus_list_first(); true } // ↓ depuis la recherche
        0x1B if msg.hwnd == hs.search && !get_text(hs.search).is_empty() => {
            set_text(hs.search, ""); // Échap : efface d'abord la recherche
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------- Construction de la fenêtre principale
fn build_main_controls(p: HWND) {
    let f = h().font;
    let fb = h().font_bold;
    let ft = h().font_text;
    let es = ES_AUTOHSCROLL as u32 | WS_TABSTOP | WS_BORDER;
    let st_ = 0u32; // SS_LEFT
    let bs = WS_TABSTOP | BS_PUSHBUTTON as u32;
    let od = WS_TABSTOP | 0x000B; // BS_OWNERDRAW
    let pl = 0x0002 /* BS_CHECKBOX */ | 0x1000 /* BS_PUSHLIKE */;
    // Les positions définitives sont calculées par layout_main() ; ici : création dans l'ordre de tabulation.
    let mut hs = h();

    // --- Liste des textes
    hs.search = ctl(p, "EDIT", "", es | WS_GROUP, 0, 0, 0, 10, 24, IDC_SEARCH, f);
    send(hs.search, EM_SETCUEBANNER, 1, wide("Rechercher (Ctrl+F)…").as_ptr() as isize);
    hs.list = ctl(p, "SysListView32", "", WS_TABSTOP | WS_BORDER | 0x0001 /*REPORT*/ | 0x0004 /*SINGLESEL*/ | 0x0008 /*SHOWSELALWAYS*/, 0, 0, 0, 10, 10, IDC_LIST, f);
    send(hs.list, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, (0x20 | 0x10000 | 0x4000) as isize); // FULLROWSELECT | DOUBLEBUFFER | LABELTIP
    add_column(hs.list, 0, "N°", sc(36), true);
    add_column(hs.list, 1, "Abréviation", sc(96), false);
    add_column(hs.list, 2, "Libellé", sc(160), false);
    add_column(hs.list, 3, "Usages", sc(74), true);
    hs.b_new = ctl(p, "BUTTON", "&Nouveau texte", bs, 0, 0, 0, 170, 30, IDC_NEW, f);
    hs.b_new_secret = ctl(p, "BUTTON", "Nouvelle &valeur secrète", od, 0, 0, 0, 170, 30, IDC_NEW_SECRET, h().font_bold);

    // --- Détail
    hs.mode_lbl = ctl(p, "STATIC", "Nouveau texte", st_ | 0x0080, 0, 0, 0, 10, 20, 0, fb);
    hs.abbr_lbl = ctl(p, "STATIC", "Abréviation :", st_, 0, 0, 0, 90, 20, 0, f);
    hs.tile_abbr = ctl(p, TILE_CLASS, "", 0, 0, 0, 0, 32, 32, 0, f);
    hs.abbr = ctl(p, "EDIT", "", es | WS_GROUP, 0, 0, 0, 130, 24, IDC_ABBR, f);
    send(hs.abbr, EM_SETLIMITTEXT_, MAX_ABBR_LEN, 0);
    send(hs.abbr, EM_SETCUEBANNER, 1, wide("ex. bjr").as_ptr() as isize);
    hs.trig_lbl = ctl(p, "STATIC", "", st_ | 0x0080, 0, 0, 0, 10, 20, 0, f);
    hs.label_lbl = ctl(p, "STATIC", "Libellé :", st_, 0, 0, 0, 90, 20, 0, f);
    hs.label = ctl(p, "EDIT", "", es, 0, 0, 0, 10, 24, IDC_LABEL, f);
    send(hs.label, EM_SETCUEBANNER, 1, wide("Description affichée dans les listes (facultatif)").as_ptr() as isize);
    hs.font_lbl = ctl(p, "STATIC", "Police :", st_, 0, 0, 0, 90, 20, 0, f);
    hs.txt_font = ctl(p, "BUTTON", "Calibri, 11 pt", bs, 0, 0, 0, 230, 26, IDC_TXT_FONT, f);
    hs.txt_font_reset = ctl(p, "BUTTON", "Par défaut", bs, 0, 0, 0, 100, 26, IDC_TXT_FONT_RESET, f);
    hs.text_lbl = ctl(p, "STATIC", "Texte à insérer :", st_, 0, 0, 0, 115, 20, 0, f);
    hs.chk_enter = ctl(p, "BUTTON", "Entrée à la fin", WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0, 0, 0, 145, 22, IDC_ENTER, f);
    hs.chk_secret = ctl(p, "BUTTON", "Valeur secrète (masquée)", WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0, 0, 0, 200, 22, IDC_SECRET, f);
    // Barre de mise en forme
    hs.fmt_bold = ctl(p, "BUTTON", "G", pl, 0, 0, 0, 28, 26, IDC_FMT_BOLD, make_font_ex(10, 700, false, false, false));
    hs.fmt_italic = ctl(p, "BUTTON", "I", pl, 0, 0, 0, 28, 26, IDC_FMT_ITALIC, make_font_ex(10, 400, true, false, false));
    hs.fmt_under = ctl(p, "BUTTON", "S", pl, 0, 0, 0, 28, 26, IDC_FMT_UNDER, make_font_ex(10, 400, false, true, false));
    hs.fmt_strike = ctl(p, "BUTTON", "ab", pl, 0, 0, 0, 28, 26, IDC_FMT_STRIKE, make_font_ex(10, 400, false, false, true));
    hs.fmt_size = ctl(p, "COMBOBOX", "", WS_VSCROLL | 0x0003 /* CBS_DROPDOWNLIST */, 0, 0, 0, 50, 300, IDC_FMT_SIZE, f);
    for sz in crate::rich::SIZES {
        let w = wide(&sz.to_string());
        send(hs.fmt_size, CB_ADDSTRING, 0, w.as_ptr() as isize);
    }
    hs.fmt_color = ctl(p, "BUTTON", "Couleur", bs & !WS_TABSTOP, 0, 0, 0, 64, 26, IDC_FMT_COLOR, f);
    hs.fmt_high = ctl(p, "BUTTON", "Surlignage", bs & !WS_TABSTOP, 0, 0, 0, 76, 26, IDC_FMT_HIGH, f);
    hs.fmt_marks = ctl(p, "BUTTON", "¶", pl, 0, 0, 0, 28, 26, IDC_FMT_MARKS, make_font_ex(10, 400, false, false, false));
    hs.fmt_page = ctl(p, "BUTTON", "◐", pl, 0, 0, 0, 28, 26, IDC_FMT_PAGE, make_font(10, 400, "Segoe UI Symbol"));
    hs.fmt_clear = ctl(p, "BUTTON", "Sans mise en forme", bs & !WS_TABSTOP, 0, 0, 0, 117, 26, IDC_FMT_CLEAR, f);
    // Éditeur enrichi (RichEdit 4.1 : Msftedit.dll)
    unsafe {
        windows_sys::Win32::System::LibraryLoader::LoadLibraryW(wide("Msftedit.dll").as_ptr());
    }
    hs.text = ctl(
        p,
        "RICHEDIT50W",
        "",
        WS_TABSTOP | WS_BORDER | WS_VSCROLL | ES_MULTILINE as u32 | ES_WANTRETURN as u32 | ES_AUTOVSCROLL as u32 | 0x0008 /* ES_NOOLEDRAGDROP */,
        0,
        0,
        0,
        10,
        10,
        IDC_TEXT,
        ft,
    );
    if hs.text.is_null() {
        util::log_line("Erreur : contrôle RichEdit (Msftedit.dll) indisponible.");
    }
    send(hs.text, EM_EXLIMITTEXT_, 0, 100_000);
    send(hs.text, EM_SETEVENTMASK_, 0, (ENM_CHANGE_ | ENM_SELCHANGE_ | ENM_SCROLL_) as isize);
    install_marks_overlay(hs.text);
    // Zone « mot de passe » (masquée par défaut)
    hs.pw_lbl1 = ctl(p, "STATIC", "Valeur secrète :", st_, 0, 0, 0, 100, 20, 0, f);
    hs.pw1 = ctl(p, "EDIT", "", es | ES_PASSWORD as u32, 0, 0, 0, 260, 24, IDC_PW1, ft);
    hs.pw_lbl2 = ctl(p, "STATIC", "Confirmation :", st_, 0, 0, 0, 100, 20, 0, f);
    hs.pw2 = ctl(p, "EDIT", "", es | ES_PASSWORD as u32, 0, 0, 0, 260, 24, IDC_PW2, ft);
    for pw in [hs.pw1, hs.pw2] {
        send(pw, EM_SETPASSWORDCHAR_, 0x25CF, 0);
        send(pw, EM_SETLIMITTEXT_, 256, 0);
    }
    hs.secret_dots = ctl(p, "STATIC", MASK, st_ | 0x0080, 0, 0, 0, 300, 34, 0, h().font_title);
    hs.chk_anywhere = ctl(
        p,
        "BUTTON",
        "Utilisable aussi hors d'un champ mot de passe (console, bureau à distance…)",
        WS_TABSTOP | BS_AUTOCHECKBOX as u32,
        0,
        0,
        0,
        470,
        22,
        IDC_ANYWHERE,
        f,
    );
    hs.chk_hide_abbr = ctl(
        p,
        "BUTTON",
        "Masquer aussi l'abréviation (secret parfait : seul le libellé restera affiché)",
        WS_TABSTOP | BS_AUTOCHECKBOX as u32,
        0,
        0,
        0,
        470,
        22,
        IDC_HIDE_ABBR,
        f,
    );
    hs.secret_info = ctl(p, "STATIC", "", st_ | 0x0080, 0, 0, 0, 455, 100, 0, f);
    // Zone « Image »
    hs.img_lbl = ctl(p, "STATIC", "Image (facultative) :", st_ | 0x0080, 0, 0, 0, 300, 18, 0, f);
    hs.thumb = ctl(p, "STATIC", "", 0x000D /* SS_OWNERDRAW */ | WS_BORDER, 0, 0, 0, 150, 52, IDC_THUMB, f);
    hs.b_img_file = ctl(p, "BUTTON", "Choisir…", bs, 0, 0, 0, 92, 26, IDC_IMG_FILE, f);
    hs.b_img_paste = ctl(p, "BUTTON", "Coller l'image", bs, 0, 0, 0, 112, 26, IDC_IMG_PASTE, f);
    hs.b_img_del = ctl(p, "BUTTON", "Retirer", bs, 0, 0, 0, 97, 26, IDC_IMG_DEL, f);
    hs.img_pos_lbl = ctl(p, "STATIC", "Position :", st_, 0, 0, 0, 56, 18, 0, f);
    hs.img_pos = ctl(p, "COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | 0x0003 /* CBS_DROPDOWNLIST */, 0, 0, 0, 112, 200, IDC_IMG_POS, f);
    for item in ["Après le texte", "Avant le texte"] {
        let w = wide(item);
        send(hs.img_pos, CB_ADDSTRING, 0, w.as_ptr() as isize);
    }
    send(hs.img_pos, CB_SETCURSEL, 0, 0);
    hs.img_w_lbl = ctl(p, "STATIC", "Largeur max :", st_, 0, 0, 0, 76, 18, 0, f);
    hs.img_w = ctl(p, "EDIT", "400", es | ES_NUMBER as u32, 0, 0, 0, 40, 22, IDC_IMG_WIDTH, f);
    send(hs.img_w, EM_SETLIMITTEXT_, 4, 0);
    hs.img_px_lbl = ctl(p, "STATIC", "px", st_, 0, 0, 0, 18, 18, 0, f);
    hs.hint_lbl = ctl(p, "STATIC", "Variables :  {date}   {heure}   {utilisateur}   {presse-papiers}", st_ | 0x0080, 0, 0, 0, 473, 20, 0, f);
    hs.b_save = ctl(p, "BUTTON", "&Enregistrer", od, 0, 0, 0, 120, 30, IDC_SAVE, h().font_bold);
    hs.b_dup = ctl(p, "BUTTON", "&Dupliquer", bs, 0, 0, 0, 110, 30, IDC_DUP, f);
    hs.b_delete = ctl(p, "BUTTON", "&Supprimer", od, 0, 0, 0, 120, 30, IDC_DELETE, h().font_bold);
    hs.b_settings = ctl(p, "BUTTON", "Paramètres…", od, 0, 0, 0, 130, 30, IDC_SETTINGS_BTN, f);
    H.with(|c| c.set(hs));

    // Infobulles
    let tip = create_tooltip(p);
    for (c, t) in [
        (hs.fmt_bold, "Gras (Ctrl+G)"),
        (hs.fmt_italic, "Italique (Ctrl+I)"),
        (hs.fmt_under, "Souligné (Ctrl+U)"),
        (hs.fmt_strike, "Barré"),
        (hs.fmt_size, "Taille du texte sélectionné"),
        (hs.fmt_color, "Couleur du texte sélectionné"),
        (hs.fmt_high, "Couleur de surlignage (fond du texte)"),
        (hs.fmt_marks, "Afficher ou masquer les marques de mise en page ¶ · → (Ctrl+Maj+8)"),
        (hs.fmt_page, "Zone de texte sombre ou claire (thème sombre). Page claire : couleurs vues telles qu'elles seront insérées."),
        (hs.fmt_clear, "Retirer toute mise en forme de la sélection, ou de tout le texte si rien n'est sélectionné"),
        (hs.txt_font, "Police et taille de base de ce texte"),
        (hs.txt_font_reset, "Revenir à la police du collage enrichi (réglage général)"),
        (hs.chk_enter, "Appuyer sur Entrée juste après l'insertion (valider un formulaire, une connexion…)"),
        (hs.chk_hide_abbr, "L'abréviation ne sera plus jamais affichée, ni dans la liste, ni dans les messages : vous devrez la retenir. Donnez un libellé pour retrouver la valeur."),
        (hs.chk_anywhere, "Par défaut, une valeur secrète n'est insérée que dans un champ « mot de passe » (masqué) : elle ne peut pas apparaître en clair à l'écran"),
        (hs.b_dup, "Créer un nouveau texte à partir de celui-ci (Ctrl+D)"),
        (hs.b_new, "Créer un nouveau texte (Ctrl+N)"),
        (hs.b_new_secret, "Créer une valeur secrète (mot de passe, code PIN, clé…) : saisie masquée, jamais réaffichée, insérée seulement dans un champ « mot de passe » de l'application (Ctrl+Maj+N)"),
        (hs.b_settings, "Préfixe, raccourcis, thème, police, démarrage (Ctrl+P)"),
        (hs.b_img_file, "Choisir une image (PNG, JPG, BMP, GIF)"),
        (hs.b_img_paste, "Coller l'image du presse-papiers (capture Win+Maj+S…)"),
    ] {
        add_tip(tip, p, c, t);
    }
    layout_main();
}

fn add_column(list: HWND, i: i32, title: &str, width: i32, right: bool) {
    let mut t = wide(title);
    let mut col: LVCOLUMNW = unsafe { std::mem::zeroed() };
    col.mask = LVCF_WIDTH | LVCF_TEXT | LVCF_FMT;
    col.fmt = if right { LVCFMT_RIGHT } else { 0 };
    col.cx = width;
    col.pszText = t.as_mut_ptr();
    send(list, LVM_INSERTCOLUMNW, i as usize, &col as *const _ as isize);
}

/// Largeurs des deux cadres pour une largeur de zone cliente (pixels à 96 ppp).
fn split_widths(cw: i32) -> (i32, i32) {
    let avail = (cw - 30).max(LEFT_MIN + RIGHT_MIN);
    let mut lw = (avail * 42 / 100).max(LEFT_MIN);
    let mut rw = avail - lw;
    if rw < RIGHT_MIN {
        rw = RIGHT_MIN;
        lw = (avail - rw).max(LEFT_MIN);
    }
    (lw, rw)
}

/// Place tous les contrôles de la fenêtre principale selon sa taille.
// ---------------------------------------------------------------- pastille du préfixe (2.2.5)
/// Largeur (pixels logiques, espacement compris) de la pastille pour un préfixe de n caractères.
fn tile_width(n: usize) -> i32 {
    36 + 13 * (n.clamp(1, config::MAX_PREFIX_LEN) as i32 - 1)
}

/// Nom en toutes lettres d'un préfixe (« point-virgule », « 2 × barre oblique »…), pour lever
/// toute confusion entre caractères voisins à l'écran.
pub fn prefix_name(p: &str) -> String {
    fn one(c: char) -> String {
        match c {
            ';' => "point-virgule".into(),
            ',' => "virgule".into(),
            ':' => "deux-points".into(),
            '.' => "point".into(),
            '!' => "point d'exclamation".into(),
            '?' => "point d'interrogation".into(),
            '/' => "barre oblique".into(),
            '\\' => "barre oblique inverse".into(),
            '|' => "barre verticale".into(),
            '#' => "dièse".into(),
            '§' => "paragraphe".into(),
            '*' => "astérisque".into(),
            '+' => "plus".into(),
            '-' => "tiret".into(),
            '_' => "tiret bas".into(),
            '=' => "égal".into(),
            '@' => "arobase".into(),
            '&' => "esperluette".into(),
            '%' => "pour cent".into(),
            '$' => "dollar".into(),
            '€' => "euro".into(),
            '£' => "livre".into(),
            '~' => "tilde".into(),
            '^' => "accent circonflexe".into(),
            '`' => "accent grave".into(),
            '\'' => "apostrophe".into(),
            '"' => "guillemet".into(),
            '<' => "inférieur".into(),
            '>' => "supérieur".into(),
            '(' | ')' => "parenthèse".into(),
            '[' | ']' => "crochet".into(),
            '{' | '}' => "accolade".into(),
            '°' => "degré".into(),
            c if c.is_ascii_digit() => format!("chiffre {}", c),
            c if c.is_alphabetic() => format!("lettre « {} »", c),
            c => format!("caractère « {} »", c),
        }
    }
    let chars: Vec<char> = p.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    if chars.iter().all(|&c| c == chars[0]) && chars.len() > 1 {
        return format!("{} × {}", chars.len(), one(chars[0]));
    }
    chars.into_iter().map(one).collect::<Vec<_>>().join(" + ")
}

/// Pastille des Paramètres : suit la saisie du préfixe, avec son nom et un exemple.
fn update_prefix_preview() {
    let hs = h();
    if hs.tile_set.is_null() {
        return;
    }
    let p = get_text(hs.prefix).trim().to_string();
    set_text(hs.tile_set, &p);
    let tw = tile_width(p.chars().count());
    let y = SET_BANNER + 10;
    place(hs.tile_set, 300, y + 19, tw + 2, 36);
    place(hs.p_name, 300 + tw + 12, y + 20, SET_CW - 24 - (300 + tw + 12), 18);
    place(hs.p_example, 300 + tw + 12, y + 37, SET_CW - 24 - (300 + tw + 12), 18);
    if p.is_empty() {
        set_text(hs.p_name, "Préfixe obligatoire");
        set_text(hs.p_example, "1 à 5 caractères, sans espace");
    } else if p.chars().any(|c| c.is_whitespace()) {
        set_text(hs.p_name, "Espace interdit");
        set_text(hs.p_example, "1 à 5 caractères, sans espace");
    } else {
        set_text(hs.p_name, &prefix_name(&p));
        set_text(hs.p_example, &format!("Exemple : vous tapez  {}bjr", p));
    }
    unsafe {
        InvalidateRect(hs.settings, std::ptr::null(), 1);
    }
}

/// Pastille de l'éditeur : préfixe appliqué (s'adapte à sa longueur).
fn update_editor_tile() {
    let hs = h();
    if hs.tile_abbr.is_null() {
        return;
    }
    let p = st(|s| s.cfg.prefixe.clone());
    set_text(hs.tile_abbr, &p);
    layout_main();
    unsafe {
        InvalidateRect(hs.main, std::ptr::null(), 1);
    }
}

/// Dessin d'une pastille : cadre arrondi couleur d'accent, préfixe en grand et en gras.
unsafe extern "system" fn tile_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            theme::buffered_paint(hwnd, |hdc, rc| {
                let p = pal();
                theme::fill(hdc, rc, p.bg);
                let fill = mix(p.accent, if p.dark { p.surface } else { p.bg }, if p.dark { 30 } else { 12 });
                let br = CreateSolidBrush(fill);
                let pen = CreatePen(0 /* PS_SOLID */, sc(1).max(1), p.accent);
                let ob = SelectObject(hdc, br as _);
                let op = SelectObject(hdc, pen as _);
                let r = sc(10);
                RoundRect(hdc, rc.left, rc.top, rc.right - 1, rc.bottom - 1, r, r);
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                DeleteObject(br as _);
                DeleteObject(pen as _);
                let mut buf = [0u16; 16];
                let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
                let t = String::from_utf16_lossy(&buf[..n]);
                let tr = RECT { left: rc.left, top: rc.top, right: rc.right, bottom: rc.bottom - sc(1) };
                theme::text(hdc, h().font_tile, p.accent, &t, &tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            });
            0
        }
        WM_ERASEBKGND => 1,
        WM_SETTEXT => {
            let r = DefWindowProcW(hwnd, msg, wp, lp);
            InvalidateRect(hwnd, std::ptr::null(), 0);
            r
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// Mélange de deux couleurs COLORREF : `pct` % de `a`, le reste de `b`.
fn mix(a: u32, b: u32, pct: u32) -> u32 {
    let ch = |c: u32, sh: u32| (c >> sh) & 0xFF;
    let m = |sh: u32| (ch(a, sh) * pct + ch(b, sh) * (100 - pct)) / 100;
    m(0) | (m(8) << 8) | (m(16) << 16)
}

fn layout_main() {
    let hs = h();
    if hs.main.is_null() || hs.list.is_null() {
        return;
    }
    let mut rc: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(hs.main, &mut rc) };
    let cw = unsc(rc.right).max(MIN_CW);
    let chh = unsc(rc.bottom).max(MIN_CH);
    let (lw, rw) = split_widths(cw);
    let y0 = BANNER + 8;
    let card_h = chh - y0 - 8 - STATUS_H;
    let extra = (card_h - DETAIL_H).max(0);

    place(hs.b_settings, cw - 14 - 130, (BANNER - 30) / 2, 130, 30);

    // Gauche
    place(hs.search, 22, y0 + 24, lw - 24, 24);
    place(hs.list, 22, y0 + 56, lw - 24, card_h - 68 - 40);
    let bw = (lw - 24 - 8) / 2;
    place(hs.b_new, 22, y0 + card_h - 42, bw, 30);
    place(hs.b_new_secret, 22 + bw + 8, y0 + card_h - 42, lw - 24 - bw - 8, 30);
    let list_w = lw - 24;
    let lib = (list_w - 36 - 96 - 74 - 24).max(80);
    send(hs.list, LVM_SETCOLUMNWIDTH, 2, sc(lib) as isize);

    // Droite (x : origine du contenu, ancien x = 452 pour un cadre en 450)
    let gx = 20 + lw;
    let x = gx + 2;
    let right = gx + rw - 13; // bord droit des contrôles
    place(hs.mode_lbl, x + 12, y0 + 24, right - (x + 12), 20);
    place(hs.abbr_lbl, x + 12, y0 + 56, 90, 20);
    // Pastille du préfixe collée devant l'abréviation (2.2.5) : se lit comme ce qu'on tape
    let tw = tile_width(try_st(|s| s.cfg.prefixe.chars().count()).unwrap_or(1));
    place(hs.tile_abbr, x + 105, y0 + 49, tw - 4, 32);
    place(hs.abbr, x + 105 + tw, y0 + 53, 130, 24);
    place(hs.trig_lbl, x + 245 + tw, y0 + 56, right - (x + 245 + tw), 20);
    place(hs.label_lbl, x + 12, y0 + 88, 90, 20);
    place(hs.label, x + 105, y0 + 85, right - (x + 105), 24);
    place(hs.font_lbl, x + 12, y0 + 120, 90, 20);
    place(hs.txt_font, x + 105, y0 + 116, 230, 26);
    place(hs.txt_font_reset, x + 341, y0 + 116, 100, 26);
    place(hs.text_lbl, x + 12, y0 + 152, 115, 20);
    place(hs.chk_enter, x + 130, y0 + 149, 145, 22);
    place(hs.chk_secret, x + 285, y0 + 149, 210, 22);
    let ty = y0 + 172;
    place(hs.fmt_bold, x + 12, ty, 28, 26);
    place(hs.fmt_italic, x + 42, ty, 28, 26);
    place(hs.fmt_under, x + 72, ty, 28, 26);
    place(hs.fmt_strike, x + 102, ty, 28, 26);
    place(hs.fmt_size, x + 134, ty + 1, 50, 300);
    place(hs.fmt_color, x + 188, ty, 64, 26);
    place(hs.fmt_high, x + 256, ty, 76, 26);
    place(hs.fmt_marks, x + 336, ty, 28, 26);
    let dark = theme::is_dark();
    let normal = try_st(|s| s.mode == TextMode::Normal).unwrap_or(true);
    show(hs.fmt_page, dark && normal);
    place(hs.fmt_page, x + 368, ty, 28, 26);
    place(hs.fmt_clear, if dark { x + 400 } else { x + 368 }, ty, 117, 26);
    place(hs.text, x + 12, y0 + 202, right - (x + 12), 120 + extra);
    place(hs.pw_lbl1, x + 12, y0 + 188, 100, 20);
    place(hs.pw1, x + 115, y0 + 185, 260, 24);
    place(hs.pw_lbl2, x + 12, y0 + 222, 100, 20);
    place(hs.pw2, x + 115, y0 + 219, 260, 24);
    place(hs.secret_dots, x + 12, y0 + 182, 300, 34);
    place(hs.chk_hide_abbr, x + 12, y0 + 254, right - (x + 12), 22);
    place(hs.chk_anywhere, x + 12, y0 + 280, right - (x + 12), 22);
    place(hs.secret_info, x + 12, y0 + 312, right - (x + 12), 74 + extra);
    let yb = y0 + extra; // zone sous l'éditeur, décalée de l'agrandissement
    place(hs.img_lbl, x + 12, yb + 327, 300, 18);
    place(hs.thumb, x + 12, yb + 346, 150, 52);
    place(hs.b_img_file, x + 172, yb + 345, 92, 26);
    place(hs.b_img_paste, x + 270, yb + 345, 112, 26);
    place(hs.b_img_del, x + 388, yb + 345, 97, 26);
    place(hs.img_pos_lbl, x + 172, yb + 379, 56, 18);
    place(hs.img_pos, x + 228, yb + 375, 112, 200);
    place(hs.img_w_lbl, x + 348, yb + 379, 76, 18);
    place(hs.img_w, x + 424, yb + 376, 40, 22);
    place(hs.img_px_lbl, x + 468, yb + 379, 18, 18);
    place(hs.hint_lbl, x + 12, yb + 404, right - (x + 12), 20);
    place(hs.b_save, x + 12, yb + 430, 120, 30);
    place(hs.b_dup, x + 140, yb + 430, 110, 30);
    place(hs.b_delete, right - 120, yb + 430, 120, 30);

    let cards = vec![
        (RECT { left: 10, top: y0, right: 10 + lw, bottom: y0 + card_h }, "Mes textes"),
        (RECT { left: gx, top: y0, right: gx + rw, bottom: y0 + card_h }, "Détail du texte"),
    ];
    MAIN_CARDS.with(|c| *c.borrow_mut() = cards);
    unsafe {
        windows_sys::Win32::Graphics::Gdi::RedrawWindow(hs.main, std::ptr::null(), null_mut(), 0x0001 | 0x0004 | 0x0080 | 0x0100 /* INVALIDATE | ERASE | ALLCHILDREN | UPDATENOW */);
    }
}

fn build_popup_controls(p: HWND) {
    let mut hs = h();
    let f = hs.font;
    hs.p_edit = ctl(p, "EDIT", "", ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP, 0, 12, 46, 456, 26, IDC_P_EDIT, hs.font_text);
    send(hs.p_edit, EM_SETCUEBANNER, 1, wide("Tapez pour filtrer…").as_ptr() as isize);
    hs.p_list = ctl(
        p,
        "LISTBOX",
        "",
        WS_BORDER | WS_VSCROLL | WS_TABSTOP | LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32 | LBS_USETABSTOPS as u32,
        0,
        12,
        78,
        456,
        168,
        IDC_P_LIST,
        hs.font_text,
    );
    let tabs: [i32; 1] = [72];
    send(hs.p_list, LB_SETTABSTOPS, 1, tabs.as_ptr() as isize);
    hs.p_preview = ctl(p, "STATIC", "", 0x2000 /* SS_EDITCONTROL */ | 0x0080 /* SS_NOPREFIX */, 0, 14, 252, 452, 66, 0, f);
    hs.p_hint = ctl(p, "STATIC", "Entrée : insérer    Échap : fermer    ↑ ↓ : choisir", 0x0080, 0, 14, 326, 452, 18, 0, f);
    H.with(|c| c.set(hs));
}

// ---------------------------------------------------------------- Fenêtre Paramètres
fn build_settings_controls(p: HWND) {
    let mut hs = h();
    let f = hs.font;
    let es = ES_AUTOHSCROLL as u32 | WS_TABSTOP | WS_BORDER;
    let bs = WS_TABSTOP | BS_PUSHBUTTON as u32;
    let y = SET_BANNER + 10;
    // Abréviations et insertion
    ctl(p, "STATIC", "Préfixe des abréviations :", 0, 0, 24, y + 28, 200, 20, 0, f);
    hs.prefix = ctl(p, "EDIT", "", es | WS_GROUP, 0, 230, y + 25, 60, 24, IDC_PREFIX, f);
    send(hs.prefix, EM_SETLIMITTEXT_, MAX_PREFIX_LEN, 0);
    hs.tile_set = ctl(p, TILE_CLASS, "", 0, 0, 300, y + 19, 38, 36, 0, f);
    hs.p_name = ctl(p, "STATIC", "", 0x0080, 0, 348, y + 20, 270, 18, 0, h().font_bold);
    hs.p_example = ctl(p, "STATIC", "", 0x0080, 0, 348, y + 37, 270, 18, 0, f);
    ctl(p, "STATIC", "Coller au-delà de", 0, 0, 24, y + 62, 200, 20, 0, f);
    hs.seuil = ctl(p, "EDIT", "", es | ES_NUMBER as u32, 0, 230, y + 59, 60, 24, IDC_SEUIL, f);
    send(hs.seuil, EM_SETLIMITTEXT_, 6, 0);
    ctl(p, "STATIC", "caractères (0 = toujours frapper le texte)", 0x0080, 0, 298, y + 62, 320, 20, 0, f);
    hs.chk_active = ctl(p, "BUTTON", "Expansion automatique des abréviations", WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0, 24, y + 92, 400, 22, IDC_ACTIVE, f);
    // Raccourcis
    let y2 = y + 138;
    ctl(p, "STATIC", "Afficher Frappe Express :", 0, 0, 24, y2 + 28, 200, 20, 0, f);
    hs.hotkey_win = hotkey_field(p, 230, y2 + 25, 220, IDC_HOTKEY_WIN, f);
    let c1 = ctl(p, "BUTTON", "Effacer", bs, 0, 458, y2 + 24, 80, 26, IDC_HK_CLEAR_WIN, f);
    ctl(p, "STATIC", "Choisir un texte (mini-fenêtre) :", 0, 0, 24, y2 + 62, 200, 20, 0, f);
    hs.hotkey = hotkey_field(p, 230, y2 + 59, 220, IDC_HOTKEY, f);
    let c2 = ctl(p, "BUTTON", "Effacer", bs, 0, 458, y2 + 58, 80, 26, IDC_HK_CLEAR, f);
    // Apparence
    let y3 = y2 + 110;
    ctl(p, "STATIC", "Thème :", 0, 0, 24, y3 + 28, 200, 20, 0, f);
    hs.theme = ctl(p, "COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | 0x0003 /* CBS_DROPDOWNLIST */, 0, 230, y3 + 24, 220, 200, IDC_THEME, f);
    for item in ["Comme Windows", "Clair", "Sombre"] {
        let w = wide(item);
        send(hs.theme, CB_ADDSTRING, 0, w.as_ptr() as isize);
    }
    ctl(p, "STATIC", "Police du collage enrichi :", 0, 0, 24, y3 + 62, 200, 20, 0, f);
    hs.font_btn = ctl(p, "BUTTON", "Calibri, 11 pt", bs, 0, 230, y3 + 58, 220, 26, IDC_FONT, f);
    hs.font_note = ctl(
        p,
        "STATIC",
        "Police par défaut des textes mis en forme ou accompagnés d'une image. Chaque texte peut avoir sa propre police.",
        0x0080,
        0,
        24,
        y3 + 90,
        594,
        36,
        0,
        f,
    );
    // Démarrage
    let y4 = y3 + 138;
    hs.chk_auto = ctl(p, "BUTTON", "Démarrer avec Windows (résident dans la zone de notification)", WS_TABSTOP | BS_AUTOCHECKBOX as u32, 0, 24, y4 + 26, 590, 22, IDC_AUTOSTART, f);
    hs.note_lbl = ctl(p, "STATIC", "", 0x0080, 0, 14, y4 + 66, 612, 36, 0, f);
    ctl(p, "BUTTON", "OK", bs | BS_DEFPUSHBUTTON as u32, 0, SET_CW - 318, SET_CH - 44, 96, 30, IDC_SET_OK, f);
    ctl(p, "BUTTON", "Annuler", bs, 0, SET_CW - 216, SET_CH - 44, 96, 30, IDC_SET_CANCEL, f);
    ctl(p, "BUTTON", "A&ppliquer", bs, 0, SET_CW - 114, SET_CH - 44, 100, 30, IDC_APPLY, f);
    H.with(|c| c.set(hs));
    let tip = create_tooltip(p);
    add_tip(tip, p, c1, "Désactiver ce raccourci");
    add_tip(tip, p, c2, "Désactiver ce raccourci");
    add_tip(tip, p, hs.hotkey_win, "Cliquez puis tapez la combinaison (avec Ctrl ou Alt). Retour arrière : effacer.");
    add_tip(tip, p, hs.hotkey, "Cliquez puis tapez la combinaison (avec Ctrl ou Alt). Retour arrière : effacer.");
    add_tip(tip, p, hs.theme, "Appliqué immédiatement. « Comme Windows » suit le mode clair/sombre de Windows.");
}

/// Cadres de la fenêtre Paramètres (coordonnées à 96 ppp).
fn settings_cards() -> [(RECT, &'static str); 4] {
    let y = SET_BANNER + 10;
    [
        (RECT { left: 10, top: y, right: SET_CW - 10, bottom: y + 128 }, "Abréviations et insertion"),
        (RECT { left: 10, top: y + 138, right: SET_CW - 10, bottom: y + 238 }, "Raccourcis clavier"),
        (RECT { left: 10, top: y + 248, right: SET_CW - 10, bottom: y + 376 }, "Apparence"),
        (RECT { left: 10, top: y + 386, right: SET_CW - 10, bottom: y + 444 }, "Démarrage"),
    ]
}

fn open_settings() {
    let hs = h();
    load_settings_into_ui();
    unsafe {
        // Centrée sur la fenêtre principale si elle est visible, sinon sur l'écran
        let mut wr: RECT = std::mem::zeroed();
        GetWindowRect(hs.settings, &mut wr);
        let (w, hh) = (wr.right - wr.left, wr.bottom - wr.top);
        let reference = if IsWindowVisible(hs.main) != 0 && IsIconic(hs.main) == 0 { hs.main } else { null_mut() };
        let mut area: RECT = std::mem::zeroed();
        let mon = if reference.is_null() {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTONEAREST)
        } else {
            GetWindowRect(reference, &mut area);
            MonitorFromWindow(reference, MONITOR_DEFAULTTONEAREST)
        };
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        if reference.is_null() {
            area = mi.rcWork;
        }
        let wa = mi.rcWork;
        let x = (area.left + (area.right - area.left - w) / 2).clamp(wa.left, (wa.right - w).max(wa.left));
        let y = (area.top + (area.bottom - area.top - hh) / 2).clamp(wa.top, (wa.bottom - hh).max(wa.top));
        SetWindowPos(hs.settings, HWND_TOP, x, y, 0, 0, SWP_NOSIZE | SWP_SHOWWINDOW);
        SetForegroundWindow(hs.settings);
        SetFocus(hs.prefix);
    }
}

fn close_settings() {
    unsafe {
        ShowWindow(h().settings, SW_HIDE);
    }
}

unsafe extern "system" fn settings_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let hs = h();
            theme::buffered_paint(hwnd, |hdc, rc| {
                theme::fill(hdc, rc, pal().bg);
                paint_banner(hdc, rc.right, SET_BANNER, (hs.font_title, hs.font_bold, hs.font), "Paramètres", "", "", 0);
                for (r, t) in settings_cards() {
                    let r = RECT { left: sc(r.left), top: sc(r.top), right: sc(r.right), bottom: sc(r.bottom) };
                    theme::card(hdc, &r, t, hs.font_bold);
                }
            });
            0
        }
        WM_ERASEBKGND => {
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            theme::fill(wp as HDC, &rc, pal().bg);
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN | WM_CTLCOLORLISTBOX => ctl_color(wp as HDC, lp as HWND, msg),
        WM_COMMAND => {
            let id = loword(wp);
            let code = hiword(wp);
            match id {
                1 | IDC_SET_OK => {
                    if apply_settings() {
                        close_settings();
                    }
                }
                2 | IDC_SET_CANCEL => {
                    load_settings_into_ui(); // abandonne les saisies non appliquées
                    close_settings();
                }
                IDC_HK_CLEAR_WIN => {
                    set_hotkey_ctl(h().hotkey_win, 0, 0);
                    SetFocus(h().hotkey_win);
                }
                IDC_HK_CLEAR => {
                    set_hotkey_ctl(h().hotkey, 0, 0);
                    SetFocus(h().hotkey);
                }
                IDC_PREFIX if code == EN_CHANGE as u16 => update_prefix_preview(),
                IDC_THEME if code == 1 /* CBN_SELCHANGE */ => {
                    let v = send(h().theme, CB_GETCURSEL, 0, 0).clamp(0, 2) as u8;
                    set_theme_setting(v);
                }
                _ => on_command(id, code),
            }
            0
        }
        WM_CLOSE => {
            load_settings_into_ui();
            close_settings();
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ---------------------------------------------------------------- Peinture et couleurs
/// Bandeau en haut d'une fenêtre : logo, titre, sous-titre, texte à droite.
/// `right_pad` : place réservée à droite (bouton), en pixels à 96 ppp.
#[allow(clippy::too_many_arguments)]
pub unsafe fn paint_banner(hdc: HDC, width: i32, height: i32, fonts: (HFONT, HFONT, HFONT), title: &str, subtitle: &str, right: &str, right_pad: i32) {
    let (f_title, f_bold, f_normal) = fonts;
    let p = pal();
    let band = RECT { left: 0, top: 0, right: width, bottom: sc(height) };
    theme::fill(hdc, &band, p.banner);
    // Logo
    let logo = (height - 14).clamp(22, 46);
    let ly = (height - logo) / 2;
    theme::draw_logo(hdc, sc(12), sc(ly), sc(logo), p.banner);
    let tx = 12 + logo + 10;
    SetBkMode(hdc, 1);
    SetTextColor(hdc, WHITE);
    let old = SelectObject(hdc, f_title as _);
    let mut w = wide(title);
    let rr = width - sc(14 + right_pad);
    if subtitle.is_empty() {
        let mut r = RECT { left: sc(tx), top: 0, right: rr, bottom: sc(height) };
        if height < 50 {
            SelectObject(hdc, f_bold as _);
        }
        DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
    } else {
        let mut r = RECT { left: sc(tx), top: sc(6), right: rr, bottom: sc(34) };
        DrawTextW(hdc, w.as_mut_ptr(), -1, &mut r, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
        SelectObject(hdc, f_normal as _);
        SetTextColor(hdc, p.banner_sub);
        let mut w2 = wide(subtitle);
        let mut r2 = RECT { left: sc(tx), top: sc(34), right: rr, bottom: sc(54) };
        DrawTextW(hdc, w2.as_mut_ptr(), -1, &mut r2, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }
    SelectObject(hdc, f_normal as _);
    SetTextColor(hdc, p.banner_sub);
    let mut w3 = wide(right);
    let mut r3 = RECT { left: sc(tx), top: 0, right: rr, bottom: sc(height) };
    DrawTextW(hdc, w3.as_mut_ptr(), -1, &mut r3, DT_RIGHT | DT_SINGLELINE | DT_VCENTER);
    SelectObject(hdc, old);
}

/// Fond, bandeau, cadres et barre d'état de la fenêtre principale.
unsafe fn paint_main(hdc: HDC, rc: &RECT) {
    let hs = h();
    let p = pal();
    theme::fill(hdc, rc, p.bg);
    paint_banner(
        hdc,
        rc.right,
        BANNER,
        (hs.font_title, hs.font_bold, hs.font),
        "Frappe Express",
        "Insérez vos textes au curseur, dans toutes les applications",
        &format!("version {}", APP_VERSION),
        130 + 14,
    );
    MAIN_CARDS.with(|c| {
        for (r, t) in c.borrow().iter() {
            let r = RECT { left: sc(r.left), top: sc(r.top), right: sc(r.right), bottom: sc(r.bottom) };
            theme::card(hdc, &r, t, hs.font_bold);
        }
    });
    // Barre d'état
    let top = rc.bottom - sc(STATUS_H);
    let bar = RECT { left: 0, top, right: rc.right, bottom: rc.bottom };
    theme::fill(hdc, &bar, p.status_bg);
    theme::hline(hdc, 0, rc.right, top, p.border);
    let (left, right) = STATUS.with(|s| s.borrow().clone());
    let split = rc.right * 55 / 100;
    let lr = RECT { left: sc(10), top, right: split - sc(10), bottom: rc.bottom };
    theme::text(hdc, hs.font, p.text, &left, &lr, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    let rr = RECT { left: split, top, right: rc.right - sc(10), bottom: rc.bottom };
    theme::text(hdc, hs.font, p.muted, &right, &rr, DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
}

/// Couleurs des contrôles (libellés, champs, listes) selon le thème.
unsafe fn ctl_color(hdc: HDC, ctl: HWND, msg: u32) -> LRESULT {
    let hs = h();
    let p = pal();
    // Champs de saisie, listes et champs « raccourci » (lecture seule) : couleur de surface
    let surface = msg == WM_CTLCOLOREDIT || msg == WM_CTLCOLORLISTBOX || ctl == hs.hotkey || ctl == hs.hotkey_win;
    if surface {
        SetBkColor(hdc, p.surface);
        SetTextColor(hdc, p.text);
        return theme::brush_surface() as LRESULT;
    }
    SetBkColor(hdc, p.bg);
    SetTextColor(hdc, p.text);
    if ctl == hs.trig_lbl || ctl == hs.p_example || ctl == hs.hint_lbl || ctl == hs.note_lbl || ctl == hs.font_note || ctl == hs.p_preview || ctl == hs.p_hint || ctl == hs.secret_info {
        SetTextColor(hdc, p.muted);
    } else if ctl == hs.mode_lbl {
        let secret = try_st(|s| s.mode != TextMode::Normal).unwrap_or(false);
        SetTextColor(hdc, if secret { p.secret } else { p.accent });
    } else if ctl == hs.secret_dots {
        SetTextColor(hdc, p.secret);
    }
    theme::brush_bg() as LRESULT
}

/// Boutons colorés : Enregistrer (vert), Supprimer (orange), Nouvelle valeur secrète (violet), Paramètres (bandeau).
unsafe fn draw_button(dis: &DRAWITEMSTRUCT) {
    let hs = h();
    let p = pal();
    let hdc = dis.hDC;
    let rc = dis.rcItem;
    let state = dis.itemState;
    let disabled = state & ODS_DISABLED_ != 0;
    let pressed = state & ODS_SELECTED_ != 0;
    let on_banner = dis.CtlID == IDC_SETTINGS_BTN as u32;
    let (normal, dark) = match dis.CtlID as u16 {
        IDC_SAVE => (GREEN, GREEN_DARK),
        IDC_NEW_SECRET => (VIOLET, VIOLET_DARK),
        IDC_SETTINGS_BTN if p.dark => (TAN_BTN_DARK, 0x00304A64),
        IDC_SETTINGS_BTN => (TAN_BTN, TAN_BTN_DARK),
        _ => (ORANGE, ORANGE_DARK),
    };
    let bg = if disabled { p.disabled_bg } else if pressed { dark } else { normal };
    theme::fill(hdc, &rc, if on_banner { p.banner } else { p.bg });
    let br = CreateSolidBrush(bg);
    let pen = CreatePen(0, 1, if on_banner { 0x008CB4D2 } else { bg });
    let ob = SelectObject(hdc, br as _);
    let op = SelectObject(hdc, pen as _);
    RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, sc(8), sc(8));
    SelectObject(hdc, ob);
    SelectObject(hdc, op);
    DeleteObject(br as _);
    DeleteObject(pen as _);
    // libellé
    SetBkMode(hdc, 1);
    SetTextColor(hdc, if disabled { if p.dark { 0x00909090 } else { 0x00F4F4F4 } } else { WHITE });
    let of = SelectObject(hdc, if on_banner { hs.font } else { hs.font_bold } as _);
    let mut t = wide(&get_text(dis.hwndItem));
    let mut r = rc;
    if pressed {
        r.top += 1;
        r.left += 1;
    }
    let mut fmt = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
    if state & ODS_NOACCEL_ != 0 {
        fmt |= 0x0010_0000; // DT_HIDEPREFIX
    }
    DrawTextW(hdc, t.as_mut_ptr(), -1, &mut r, fmt);
    SelectObject(hdc, of);
    if state & ODS_FOCUS_ != 0 && state & ODS_NOFOCUSRECT_ == 0 {
        let fr = RECT { left: rc.left + sc(3), top: rc.top + sc(3), right: rc.right - sc(3), bottom: rc.bottom - sc(3) };
        SetTextColor(hdc, WHITE);
        windows_sys::Win32::Graphics::Gdi::DrawFocusRect(hdc, &fr);
    }
}

fn update_status_rect() {
    let hs = h();
    unsafe {
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hs.main, &mut rc);
        let r = RECT { left: 0, top: rc.bottom - sc(STATUS_H), right: rc.right, bottom: rc.bottom };
        InvalidateRect(hs.main, &r, 0);
    }
}

// ---------------------------------------------------------------- Procédure de la fenêtre principale
unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(r) = theme::menubar_proc(hwnd, msg, wp, lp, h().font) {
        return r;
    }
    match msg {
        WM_PAINT => {
            theme::buffered_paint(hwnd, |hdc, rc| paint_main(hdc, rc));
            0
        }
        WM_ERASEBKGND => {
            // Fond demandé par les contrôles transparents (cases à cocher) : peint ici
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            theme::fill(wp as HDC, &rc, pal().bg);
            1
        }
        WM_PRINTCLIENT => {
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            paint_main(wp as HDC, &rc);
            0
        }
        WM_SIZE => {
            if wp != 1 /* SIZE_MINIMIZED */ {
                layout_main();
            }
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lp as *mut MINMAXINFO);
            let mut r = RECT { left: 0, top: 0, right: sc(MIN_CW), bottom: sc(MIN_CH) };
            AdjustWindowRectEx(&mut r, WS_OVERLAPPEDWINDOW, 1, WS_EX_CONTROLPARENT);
            mmi.ptMinTrackSize.x = r.right - r.left;
            mmi.ptMinTrackSize.y = r.bottom - r.top;
            0
        }
        WM_EXITSIZEMOVE => {
            remember_placement();
            0
        }
        WM_SETTINGCHANGE => {
            // Mode clair/sombre de Windows modifié : suivi si le thème est « Comme Windows »
            if lp != 0 {
                let p = lp as *const u16;
                let mut n = 0;
                while n < 64 && *p.add(n) != 0 {
                    n += 1;
                }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                if s == "ImmersiveColorSet" && st(|s| s.cfg.theme) == 0 {
                    apply_theme_setting();
                }
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN | WM_CTLCOLORLISTBOX => ctl_color(wp as HDC, lp as HWND, msg),
        WM_DRAWITEM => {
            let dis = &*(lp as *const DRAWITEMSTRUCT);
            if dis.CtlID == IDC_SAVE as u32 || dis.CtlID == IDC_DELETE as u32 || dis.CtlID == IDC_SETTINGS_BTN as u32 || dis.CtlID == IDC_NEW_SECRET as u32 {
                draw_button(dis);
                return 1;
            }
            if dis.CtlID == IDC_THUMB as u32 {
                draw_thumbnail(dis);
                return 1;
            }
            0
        }
        WM_COMMAND => {
            on_command(loword(wp), hiword(wp));
            0
        }
        WM_NOTIFY => on_notify(lp),
        WM_CONTEXTMENU if wp as HWND == h().text => {
            editor_context_menu(lp);
            0
        }
        WM_HOTKEY => {
            // Saisie d'un raccourci déjà actif dans un champ « raccourci » : on l'inscrit au lieu de l'exécuter
            let hs = h();
            let focus = GetFocus();
            if (focus == hs.hotkey || focus == hs.hotkey_win) && GetForegroundWindow() == hs.settings {
                let mods = (lp as usize & 0xFFFF) as u32 & (MOD_ALT | MOD_CONTROL | MOD_SHIFT);
                let vk = ((lp as usize >> 16) & 0xFFFF) as u32;
                set_hotkey_ctl(focus, mods, vk);
                return 0;
            }
            match wp as i32 {
                HOTKEY_PICKER => show_popup(),
                HOTKEY_WINDOW => toggle_main(),
                _ => {}
            }
            0
        }
        hook::WM_APP_EXPAND => {
            let (bs, gen) = hook::unpack_expand(lp);
            on_expand(wp, bs, gen);
            0
        }
        WM_APP_TRAY => {
            match lp as u32 {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => show_main(),
                WM_RBUTTONUP | WM_CONTEXTMENU => tray_menu(),
                _ => {}
            }
            0
        }
        WM_APP_SHOW => {
            show_main();
            0
        }
        WM_APP_HELP => {
            open_help();
            0
        }
        WM_APP_QUIT => {
            quit_app(false);
            0
        }
        WM_INPUT_ => {
            count_raw_key(lp);
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_POWERBROADCAST_ => {
            // Sortie de veille : on réinstalle le crochet par précaution
            if wp == 0x12 || wp == 0x07 {
                hook::request_reinstall("sortie de veille");
            }
            1
        }
        WM_TIMER if wp == TIMER_STATS => {
            KillTimer(hwnd, TIMER_STATS);
            save_stats();
            0
        }
        WM_TIMER if wp == TIMER_DIAG => {
            KillTimer(hwnd, TIMER_DIAG);
            finish_field_diagnostic();
            0
        }
        WM_TIMER if wp == TIMER_WATCHDOG => {
            watchdog();
            0
        }
        #[cfg(feature = "test-unhook")]
        WM_TIMER if wp == TIMER_TEST_UNHOOK => {
            KillTimer(hwnd, TIMER_TEST_UNHOOK);
            hook::simulate_removal();
            util::log_line("TEST : crochet retiré volontairement.");
            0
        }
        WM_TIMER => {
            if wp == TIMER_HOOKCHECK {
                KillTimer(hwnd, TIMER_HOOKCHECK);
                if !hook::HOOK_OK.load(std::sync::atomic::Ordering::Relaxed) {
                    util::error(
                        hwnd,
                        "Le crochet clavier n'a pas pu être installé : l'expansion des abréviations ne fonctionnera pas.\n\
                         La mini-fenêtre reste utilisable. Consultez le journal dans le dossier de configuration.",
                    );
                }
            }
            0
        }
        WM_CLOSE => {
            hide_main();
            0
        }
        WM_QUERYENDSESSION => 1,
        WM_ENDSESSION => {
            if wp != 0 {
                remember_placement();
                save_stats();
                tray_delete();
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => {
            let tb = h().taskbar_msg;
            if tb != 0 && msg == tb {
                tray_add(); // l'Explorateur a redémarré : on recrée l'icône
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }
}

fn on_command(id: u16, code: u16) {
    let hs = h();
    match id {
        IDC_NEW => new_snippet(),
        IDC_NEW_SECRET => new_secret_snippet(),
        IDM_LIVE_FIELD => toggle_live_field(),
        IDC_SAVE => { save_snippet(); }
        IDC_DUP => duplicate_snippet(),
        IDC_DELETE => delete_snippet(),
        IDC_SETTINGS_BTN | IDM_SETTINGS => open_settings(),
        IDC_APPLY => { apply_settings(); }
        IDC_ACTIVE if code == 0 => toggle_active(Some(is_checked(hs.chk_active))),
        IDC_AUTOSTART if code == 0 => toggle_autostart(Some(is_checked(hs.chk_auto))),
        IDC_SECRET if code == 0 => on_secret_toggled(),
        IDC_ENTER | IDC_ANYWHERE if code == 0 => mark_dirty(),
        IDC_HIDE_ABBR if code == 0 => {
            apply_abbr_masking();
            mark_dirty();
        }
        IDC_IMG_FILE if code == 0 => image_from_file(),
        IDC_IMG_PASTE if code == 0 => image_from_clipboard(),
        IDC_IMG_DEL if code == 0 => {
            set_image(None);
            mark_dirty();
        }
        IDC_IMG_POS if code == 1 /* CBN_SELCHANGE */ => {
            update_editor_image();
            mark_dirty();
        }
        IDC_TEXT if code == EN_VSCROLL_ => {
            if EDIT_IMG.with(|c| c.get()).0 > 0 {
                unsafe { InvalidateRect(hs.text, std::ptr::null(), 0); }
            }
        }
        IDC_FMT_BOLD if code == 0 => toggle_effect(CFM_BOLD_),
        IDC_FMT_ITALIC if code == 0 => toggle_effect(CFM_ITALIC_),
        IDC_FMT_UNDER if code == 0 => toggle_effect(CFM_UNDERLINE_),
        IDC_FMT_STRIKE if code == 0 => toggle_effect(CFM_STRIKEOUT_),
        IDC_FMT_SIZE if code == 1 /* CBN_SELCHANGE */ => apply_size_from_combo(),
        IDC_FMT_SIZE if code == 8 /* CBN_CLOSEUP */ => unsafe { SetFocus(hs.text); },
        IDC_FMT_COLOR if code == 0 => color_menu(false),
        IDC_FMT_HIGH if code == 0 => color_menu(true),
        IDC_FMT_CLEAR if code == 0 => clear_format(),
        IDC_FMT_MARKS if code == 0 => toggle_marks(None),
        IDC_FMT_PAGE if code == 0 => toggle_page_dark(None),
        IDC_FONT if code == 0 => choose_paste_font(),
        IDC_TXT_FONT if code == 0 => choose_text_font(),
        IDC_TXT_FONT_RESET if code == 0 => set_text_font(None),
        IDC_SEARCH if code == EN_CHANGE as u16 => refresh_list(st(|s| s.current)),
        IDC_ABBR | IDC_LABEL | IDC_TEXT | IDC_PW1 | IDC_PW2 | IDC_IMG_WIDTH if code == EN_CHANGE as u16 => {
            if id == IDC_TEXT {
                refresh_marks();
                if EDIT_IMG.with(|c| c.get()).0 > 0 && !EDIT_IMG.with(|c| c.get()).2 {
                    unsafe { InvalidateRect(hs.text, std::ptr::null(), 0); } // l'image suit la fin du texte
                }
            }
            let changed = st(|s| {
                if s.loading { false } else { s.dirty = true; true }
            });
            if changed {
                update_mode_label();
            }
            if id == IDC_ABBR {
                update_trigger_label();
            }
        }
        1 => {
            // IDOK : Entrée dans un champ à une ligne
            let f = unsafe { GetFocus() };
            if f == hs.search { focus_list_first(); }
            else if f == hs.abbr || f == hs.label || f == hs.pw1 || f == hs.pw2 { save_snippet(); }
        }
        2 => hide_main(), // IDCANCEL : Échap
        IDM_IMPORT => import_snippets(),
        IDM_EXPORT => export_snippets(),
        IDM_OPENDIR => util::shell_open(&util::data_dir().to_string_lossy()),
        IDM_QUIT => quit_app(true),
        IDM_HELP => open_help(),
        IDM_ABOUT => about(),
        IDM_SHOW => show_main(),
        IDM_TOGGLE => toggle_active(None),
        IDM_AUTOSTART => toggle_autostart(None),
        IDM_RESET_ONE => reset_counter(false),
        IDM_RESET_ALL => reset_counter(true),
        IDM_PICKER => show_popup(),
        IDM_THEME_AUTO => set_theme_setting(0),
        IDM_THEME_LIGHT => set_theme_setting(1),
        IDM_THEME_DARK => set_theme_setting(2),
        IDM_PAGE_DARK => toggle_page_dark(None),
        IDM_DIAG_FIELD => start_field_diagnostic(),
        IDM_REHOOK => {
            hook::request_reinstall("demande de l'utilisateur");
            update_status("Détection clavier réactivée.");
            tray_balloon("Détection clavier réactivée", "Les abréviations sont de nouveau surveillées.", false);
        }
        _ => {}
    }
}

fn on_notify(lp: LPARAM) -> LRESULT {
    unsafe {
        let hdr = &*(lp as *const NMHDR);
        if hdr.hwndFrom == h().text && hdr.code == EN_SELCHANGE_ {
            update_format_bar();
            refresh_marks();
            return 0;
        }
        if hdr.idFrom != IDC_LIST as usize {
            return 0;
        }
        match hdr.code {
            LVN_ITEMCHANGED => {
                let nm = &*(lp as *const NMLISTVIEW);
                let became_selected = nm.uNewState & LVIS_SELECTED != 0 && nm.uOldState & LVIS_SELECTED == 0;
                if became_selected && !st(|s| s.refreshing) {
                    on_select_row(nm.iItem);
                }
                0
            }
            NM_RCLICK => {
                list_context_menu();
                0
            }
            LVN_COLUMNCLICK => {
                let nm = &*(lp as *const NMLISTVIEW);
                let r = st(|s| {
                    s.cfg.tri = next_sort(s.cfg.tri, nm.iSubItem);
                    config::save(&s.cfg)
                });
                if let Err(e) = r {
                    util::log_line(&format!("Enregistrement du tri impossible : {}", e));
                }
                update_sort_header();
                let cur = st(|s| s.current);
                refresh_list(cur);
                update_status(sort_label(st(|s| s.cfg.tri)));
                0
            }
            NM_DBLCLK => {
                let hs = h();
                if st(|s| s.mode == TextMode::Normal) {
                    SetFocus(hs.text);
                }
                0
            }
            NM_CUSTOMDRAW => {
                // Lignes alternées (couleurs du thème)
                let cd = &mut *(lp as *mut NMLVCUSTOMDRAW);
                match cd.nmcd.dwDrawStage {
                    CDDS_PREPAINT => CDRF_NOTIFYITEMDRAW,
                    CDDS_ITEMPREPAINT => {
                        let row = cd.nmcd.dwItemSpec;
                        let selected = send(h().list, LVM_GETITEMSTATE, row, LVIS_SELECTED as isize) as u32 & LVIS_SELECTED != 0;
                        if selected {
                            return 0; // CDRF_DODEFAULT : surlignage standard
                        }
                        let p = pal();
                        cd.clrTextBk = if row % 2 == 1 { p.row_alt } else { p.surface };
                        cd.clrText = p.text;
                        CDRF_NEWFONT
                    }
                    _ => 0,
                }
            }
            _ => 0,
        }
    }
}

// ---------------------------------------------------------------- Éditeur enrichi (RichEdit) et mise en forme
const EM_EXGETSEL_: u32 = 0x0434;
const EM_EXLIMITTEXT_: u32 = 0x0435;
const EM_EXSETSEL_: u32 = 0x0437;
const EM_GETCHARFORMAT_: u32 = 0x043A;
const EM_GETEVENTMASK_: u32 = 0x043B;
const EM_HIDESELECTION_: u32 = 0x043F;
const EM_SETCHARFORMAT_: u32 = 0x0444;
const EM_SETEVENTMASK_: u32 = 0x0445;
const EM_GETTEXTEX_: u32 = 0x045E;
const EM_GETTEXTLENGTHEX_: u32 = 0x045F;
const EM_GETSCROLLPOS_: u32 = 0x04DD;
const EM_SETSCROLLPOS_: u32 = 0x04DE;
const EM_REPLACESEL_: u32 = 0x00C2;
const EM_EMPTYUNDOBUFFER_: u32 = 0x00CD;
const EN_SELCHANGE_: u32 = 0x0702;
const ENM_CHANGE_: u32 = 0x0001;
const ENM_SELCHANGE_: u32 = 0x0008_0000;
const SCF_SELECTION_: usize = 0x0001;
const SCF_ALL_: usize = 0x0004;
const CFM_BOLD_: u32 = 0x1;
const CFM_ITALIC_: u32 = 0x2;
const CFM_UNDERLINE_: u32 = 0x4;
const CFM_STRIKEOUT_: u32 = 0x8;
const CFM_SIZE_: u32 = 0x8000_0000;
const CFM_COLOR_: u32 = 0x4000_0000;
const CFM_FACE_: u32 = 0x2000_0000;
const CFM_BACKCOLOR_: u32 = 0x0400_0000;
const CFE_AUTOCOLOR_: u32 = 0x4000_0000;
const CFE_AUTOBACKCOLOR_: u32 = 0x0400_0000;
const CFM_ALL_TEXT: u32 = CFM_BOLD_ | CFM_ITALIC_ | CFM_UNDERLINE_ | CFM_STRIKEOUT_ | CFM_SIZE_ | CFM_COLOR_ | CFM_BACKCOLOR_;

/// CHARFORMAT2W (116 octets).
#[repr(C)]
#[derive(Clone, Copy)]
struct CharFormat2 {
    cb_size: u32,
    mask: u32,
    effects: u32,
    y_height: i32,
    y_offset: i32,
    text_color: u32,
    char_set: u8,
    pitch_and_family: u8,
    face: [u16; 32],
    weight: u16,
    spacing: i16,
    back_color: u32,
    lcid: u32,
    reserved: u32,
    style: i16,
    kerning: u16,
    underline_type: u8,
    animation: u8,
    rev_author: u8,
    underline_color: u8,
}

impl CharFormat2 {
    fn new() -> Self {
        let mut c: CharFormat2 = unsafe { std::mem::zeroed() };
        c.cb_size = std::mem::size_of::<CharFormat2>() as u32;
        c
    }
}

#[repr(C)]
struct CharRange {
    min: i32,
    max: i32,
}

/// GETTEXTEX : alignée sur 4 octets (pshpack4).
#[repr(C, packed(4))]
struct GetTextEx {
    cb: u32,
    flags: u32,
    codepage: u32,
    default_char: *const u8,
    used_default: *mut i32,
}

#[repr(C)]
struct GetTextLengthEx {
    flags: u32,
    codepage: u32,
}

/// 0xRRGGBB <-> COLORREF (0x00BBGGRR) : même permutation dans les deux sens.
fn swap_rb(c: u32) -> u32 {
    ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF)
}

pub fn make_font_ex(pt: i32, weight: i32, italic: bool, underline: bool, strike: bool) -> HFONT {
    let f = wide("Segoe UI");
    let height = -((pt as i64 * util::dpi() as i64 + 36) / 72) as i32;
    unsafe { CreateFontW(height, 0, 0, 0, weight, italic as u32, underline as u32, strike as u32, 1, 0, 0, 5, 0, f.as_ptr()) }
}

fn re_get_sel(e: HWND) -> (i32, i32) {
    let mut r = CharRange { min: 0, max: 0 };
    send(e, EM_EXGETSEL_, 0, &mut r as *mut _ as isize);
    (r.min, r.max)
}

fn re_set_sel(e: HWND, a: i32, b: i32) {
    let r = CharRange { min: a, max: b };
    send(e, EM_EXSETSEL_, 0, &r as *const _ as isize);
}

fn re_get_fmt(e: HWND) -> CharFormat2 {
    let mut cf = CharFormat2::new();
    send(e, EM_GETCHARFORMAT_, SCF_SELECTION_, &mut cf as *mut _ as isize);
    cf
}

fn re_set_fmt(e: HWND, scope: usize, cf: &CharFormat2) {
    send(e, EM_SETCHARFORMAT_, scope, cf as *const _ as isize);
}

/// Texte de l'éditeur, une unité UTF-16 par position (paragraphes en '\r').
fn re_units(e: HWND) -> Vec<u16> {
    let gl = GetTextLengthEx { flags: 0x8 | 0x2 /* GTL_NUMCHARS | GTL_PRECISE */, codepage: 1200 };
    let n = send(e, EM_GETTEXTLENGTHEX_, &gl as *const _ as usize, 0).max(0) as usize;
    if n == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u16; n + 2];
    let gt = GetTextEx {
        cb: (buf.len() * 2) as u32,
        flags: 0, // GT_DEFAULT : pas de conversion en CRLF
        codepage: 1200,
        default_char: std::ptr::null(),
        used_default: std::ptr::null_mut(),
    };
    let got = send(e, EM_GETTEXTEX_, &gt as *const _ as usize, buf.as_mut_ptr() as isize).max(0) as usize;
    buf.truncate(got.min(n + 1));
    buf
}

/// Unité de texte RichEdit sans équivalent dans un texte brut (objets, marques de tableau, contrôles).
fn is_dropped_unit(c: u16) -> bool {
    matches!(c, 0xFFF9..=0xFFFC) || (c < 0x20 && !matches!(c, 0x07 | 0x09 | 0x0A | 0x0B | 0x0D))
}

/// Unités RichEdit -> texte : paragraphes et sauts de ligne en '\n', fin de cellule en tabulation,
/// objets (images collées…) et caractères de contrôle supprimés.
fn units_to_text(u: &[u16]) -> String {
    let mapped: Vec<u16> = u
        .iter()
        .filter(|&&c| !is_dropped_unit(c))
        .map(|&c| match c {
            0x0D | 0x0B => 0x0A,
            0x07 => 0x09,
            c => c,
        })
        .collect();
    String::from_utf16_lossy(&mapped)
}

/// Texte brut de l'éditeur (retours à la ligne en '\n').
fn editor_plain_text() -> String {
    units_to_text(&re_units(h().text))
}

/// Police de base de l'éditeur : celle du texte en cours, sinon la police du collage enrichi.
fn editor_font() -> crate::rich::Font {
    st(|s| s.cur_font.clone().map(|f| f.sanitized()).unwrap_or_else(|| s.cfg.paste_font()))
}

/// Couleur « automatique » de l'éditeur : noire (gérée par Windows) sur page claire ; gris clair
/// repérable sur page sombre (sinon le texte serait noir sur fond sombre).
fn auto_text(cf: &mut CharFormat2) {
    if PAGE_DARK_NOW.with(|c| c.get()) {
        cf.text_color = theme::DARK_PAGE_AUTO;
    } else {
        cf.effects |= CFE_AUTOCOLOR_;
    }
}

/// Format par défaut de l'éditeur : police du collage enrichi, sans aucun attribut.
fn default_format(font: &crate::rich::Font) -> CharFormat2 {
    let mut cf = CharFormat2::new();
    cf.mask = CFM_ALL_TEXT | CFM_FACE_;
    cf.effects = CFE_AUTOBACKCOLOR_;
    auto_text(&mut cf);
    cf.y_height = font.taille as i32 * 20;
    for (i, c) in font.nom.encode_utf16().take(31).enumerate() {
        cf.face[i] = c;
    }
    cf
}

fn span_format(sp: &crate::rich::Span, font: &crate::rich::Font) -> CharFormat2 {
    let mut cf = CharFormat2::new();
    cf.mask = CFM_ALL_TEXT;
    let mut e = 0;
    if sp.g { e |= CFM_BOLD_; }
    if sp.i { e |= CFM_ITALIC_; }
    if sp.s { e |= CFM_UNDERLINE_; }
    if sp.b { e |= CFM_STRIKEOUT_; }
    let auto = sp.couleur.is_none();
    if let Some(c) = sp.couleur {
        cf.text_color = swap_rb(c);
    }
    match sp.surlignage {
        Some(c) => cf.back_color = swap_rb(c),
        None => e |= CFE_AUTOBACKCOLOR_,
    }
    cf.effects = e;
    if auto {
        auto_text(&mut cf);
    }
    cf.y_height = sp.taille.unwrap_or(font.taille) as i32 * 20;
    cf
}

/// Attributs d'un caractère (format lu sur une sélection d'un seul caractère).
fn format_span(cf: &CharFormat2, font: &crate::rich::Font) -> crate::rich::Span {
    let e = cf.effects;
    let default_tw = font.taille as i32 * 20;
    let taille = if cf.mask & CFM_SIZE_ != 0 && cf.y_height > 0 && (cf.y_height - default_tw).abs() >= 10 {
        Some(((cf.y_height + 10) / 20).clamp(1, 400) as u16)
    } else {
        None
    };
    let page_auto = PAGE_DARK_NOW.with(|c| c.get()) && cf.text_color & 0xFFFFFF == theme::DARK_PAGE_AUTO;
    let couleur = if e & CFE_AUTOCOLOR_ == 0 && cf.text_color & 0xFFFFFF != 0 && !page_auto {
        Some(swap_rb(cf.text_color) & 0xFFFFFF)
    } else {
        None
    };
    let surlignage =
        if e & CFE_AUTOBACKCOLOR_ == 0 && cf.back_color & 0xFFFFFF != 0xFFFFFF { Some(swap_rb(cf.back_color) & 0xFFFFFF) } else { None };
    crate::rich::Span {
        texte: String::new(),
        g: e & CFM_BOLD_ != 0,
        i: e & CFM_ITALIC_ != 0,
        s: e & CFM_UNDERLINE_ != 0,
        b: e & CFM_STRIKEOUT_ != 0,
        taille,
        couleur,
        surlignage,
    }
}

/// Charge des segments dans l'éditeur.
fn editor_set_spans(spans: &[crate::rich::Span]) {
    let e = h().text;
    let font = editor_font();
    let mask = send(e, EM_GETEVENTMASK_, 0, 0);
    send(e, EM_SETEVENTMASK_, 0, 0);
    let plain = crate::rich::plain_text(spans).replace("\r\n", "\n");
    set_text(e, &plain.replace('\n', "\r\n"));
    let def = default_format(&font);
    re_set_fmt(e, SCF_ALL_, &def);
    re_set_fmt(e, 0 /* SCF_DEFAULT */, &def);
    let mut pos = 0i32;
    for sp in spans {
        let n = sp.texte.replace("\r\n", "\n").encode_utf16().count() as i32;
        if !sp.is_plain() && n > 0 {
            re_set_sel(e, pos, pos + n);
            re_set_fmt(e, SCF_SELECTION_, &span_format(sp, &font));
        }
        pos += n;
    }
    re_set_sel(e, 0, 0);
    re_set_fmt(e, SCF_SELECTION_, &def);
    send(e, EM_EMPTYUNDOBUFFER_, 0, 0);
    send(e, EM_SETEVENTMASK_, 0, mask);
    update_format_bar();
}

/// Lit le contenu de l'éditeur sous forme de segments homogènes.
fn editor_get_spans() -> Vec<crate::rich::Span> {
    let e = h().text;
    let font = editor_font();
    let units = re_units(e);
    if units.is_empty() {
        return Vec::new();
    }
    let mask = send(e, EM_GETEVENTMASK_, 0, 0);
    send(e, EM_SETEVENTMASK_, 0, 0);
    let (sa, sb) = re_get_sel(e);
    let mut scroll = POINT { x: 0, y: 0 };
    send(e, EM_GETSCROLLPOS_, 0, &mut scroll as *mut _ as isize);
    send(e, WM_SETREDRAW, 0, 0);
    send(e, EM_HIDESELECTION_, 1, 0);

    let mut out: Vec<crate::rich::Span> = Vec::new();
    let mut cur: Option<crate::rich::Span> = None;
    let mut run: Vec<u16> = Vec::new();
    for (i, &u) in units.iter().enumerate() {
        let low_surrogate = (0xDC00..0xE000).contains(&u);
        if !low_surrogate && u != 0x0D && u != 0x0A {
            re_set_sel(e, i as i32, i as i32 + 1);
            let sp = format_span(&re_get_fmt(e), &font);
            let same = cur.as_ref().map(|c| c.same_style(&sp)).unwrap_or(false);
            if !same {
                if let Some(mut c) = cur.take() {
                    c.texte = units_to_text(&run);
                    out.push(c);
                    run.clear();
                }
                cur = Some(sp);
            }
        } else if cur.is_none() {
            cur = Some(crate::rich::Span::default());
        }
        run.push(u);
    }
    if let Some(mut c) = cur.take() {
        c.texte = units_to_text(&run);
        out.push(c);
    }

    re_set_sel(e, sa, sb);
    send(e, EM_SETSCROLLPOS_, 0, &scroll as *const _ as isize);
    send(e, EM_HIDESELECTION_, 0, 0);
    send(e, WM_SETREDRAW, 1, 0);
    unsafe {
        InvalidateRect(e, std::ptr::null(), 1);
    }
    send(e, EM_SETEVENTMASK_, 0, mask);
    crate::rich::normalize(out)
}

/// Met à jour l'état des boutons de mise en forme d'après la sélection.
fn update_format_bar() {
    let hs = h();
    let cf = re_get_fmt(hs.text);
    for (b, bit) in [(hs.fmt_bold, CFM_BOLD_), (hs.fmt_italic, CFM_ITALIC_), (hs.fmt_under, CFM_UNDERLINE_), (hs.fmt_strike, CFM_STRIKEOUT_)] {
        set_checked(b, cf.mask & bit != 0 && cf.effects & bit != 0);
    }
    let idx = if cf.mask & CFM_SIZE_ != 0 {
        let pt = ((cf.y_height + 10) / 20) as u16;
        crate::rich::SIZES.iter().position(|&s| s == pt).map(|p| p as isize).unwrap_or(-1)
    } else {
        -1
    };
    send(hs.fmt_size, CB_SETCURSEL, idx as usize, 0);
}

fn format_changed() {
    mark_dirty();
    update_format_bar();
    unsafe {
        SetFocus(h().text);
    }
}

fn toggle_effect(bit: u32) {
    let e = h().text;
    let cur = re_get_fmt(e);
    let on = cur.mask & bit != 0 && cur.effects & bit != 0;
    let mut cf = CharFormat2::new();
    cf.mask = bit;
    cf.effects = if on { 0 } else { bit };
    re_set_fmt(e, SCF_SELECTION_, &cf);
    format_changed();
}

fn apply_size_from_combo() {
    let hs = h();
    let i = send(hs.fmt_size, CB_GETCURSEL, 0, 0);
    if let Some(&pt) = crate::rich::SIZES.get(i.max(0) as usize).filter(|_| i >= 0) {
        let mut cf = CharFormat2::new();
        cf.mask = CFM_SIZE_;
        cf.y_height = pt as i32 * 20;
        re_set_fmt(hs.text, SCF_SELECTION_, &cf);
    }
    format_changed();
}

fn apply_color(highlight: bool, c: Option<u32>) {
    let mut cf = CharFormat2::new();
    if highlight {
        cf.mask = CFM_BACKCOLOR_;
        match c {
            Some(c) => cf.back_color = swap_rb(c),
            None => cf.effects = CFE_AUTOBACKCOLOR_,
        }
    } else {
        cf.mask = CFM_COLOR_;
        match c {
            Some(c) => cf.text_color = swap_rb(c),
            None => auto_text(&mut cf),
        }
    }
    re_set_fmt(h().text, SCF_SELECTION_, &cf);
    format_changed();
}

/// « Sans mise en forme » : sur la sélection, ou sur tout le texte si rien n'est sélectionné.
fn clear_format() {
    let e = h().text;
    let def = default_format(&editor_font());
    let (a, b) = re_get_sel(e);
    re_set_fmt(e, if a == b { SCF_ALL_ } else { SCF_SELECTION_ }, &def);
    if a == b {
        re_set_fmt(e, SCF_SELECTION_, &def);
    }
    format_changed();
}

/// Copier / Couper dans l'éditeur. Page claire : copie native de RichEdit. Page sombre : la
/// couleur d'affichage du texte « automatique » (gris clair) ne doit pas partir dans la copie,
/// on dépose donc nous-mêmes la sélection mise en forme (RTF, HTML, texte brut).
fn editor_copy(cut: bool) {
    let e = h().text;
    if !PAGE_DARK_NOW.with(|c| c.get()) {
        send(e, if cut { 0x0300 /* WM_CUT */ } else { 0x0301 /* WM_COPY */ }, 0, 0);
        return;
    }
    let (a, b) = re_get_sel(e);
    if a == b {
        return;
    }
    let units = re_units(e);
    let clean = |i: i32| -> usize {
        let i = (i.max(0) as usize).min(units.len());
        i - units[..i].iter().filter(|&&u| is_dropped_unit(u)).count()
    };
    let spans = crate::rich::slice_spans(&editor_get_spans(), clean(a.min(b)), clean(a.max(b)));
    if insert::copy_rich(h().main, &spans, &editor_font()) && cut {
        send(e, EM_REPLACESEL_, 1, wide("").as_ptr() as isize);
    }
}

/// Collage dans l'éditeur : texte brut uniquement (il prend la mise en forme du curseur).
fn editor_paste_plain() {
    if let Some(t) = insert::clipboard_text() {
        let t = t.replace("\r\n", "\r").replace('\n', "\r").replace('\0', "");
        let w = wide(&t);
        send(h().text, EM_REPLACESEL_, 1, w.as_ptr() as isize);
    }
}

// ---------------------------------------------------------------- Collage avec mise en forme
const EM_PASTESPECIAL_: u32 = 0x0440;
const EM_GETPARAFORMAT_: u32 = 0x043D;
const EM_SETPARAFORMAT_: u32 = 0x0447;
const EM_STREAMIN_: u32 = 0x0449;
const EM_SCROLLCARET_: u32 = 0x00B7;
const EM_POSFROMCHAR_: u32 = 0x00D6;
const EM_CHARFROMPOS_: u32 = 0x00D7;
const EM_GETRECT_: u32 = 0x00B2;

/// PARAFORMAT2 (188 octets).
#[repr(C)]
struct ParaFormat2 {
    cb_size: u32,
    mask: u32,
    numbering: u16,
    effects: u16,
    start_indent: i32,
    right_indent: i32,
    offset: i32,
    alignment: u16,
    tab_count: i16,
    tabs: [i32; 32],
    space_before: i32,
    space_after: i32,
    line_spacing: i32,
    style: i16,
    line_spacing_rule: u8,
    outline_level: u8,
    shading_weight: u16,
    shading_style: u16,
    numbering_start: u16,
    numbering_style: u16,
    numbering_tab: u16,
    border_space: u16,
    border_width: u16,
    borders: u16,
}

impl ParaFormat2 {
    fn new() -> Self {
        let mut p: ParaFormat2 = unsafe { std::mem::zeroed() };
        p.cb_size = std::mem::size_of::<ParaFormat2>() as u32;
        p
    }
}

/// EDITSTREAM : structure RichEdit alignée sur 4 octets (pshpack4), même en 64 bits.
#[repr(C, packed(4))]
struct EditStream {
    cookie: usize,
    error: u32,
    callback: Option<unsafe extern "system" fn(usize, *mut u8, i32, *mut i32) -> u32>,
}

struct StreamCursor {
    data: Vec<u8>,
    pos: usize,
}

unsafe extern "system" fn stream_in_cb(cookie: usize, buf: *mut u8, cb: i32, pcb: *mut i32) -> u32 {
    let c = &mut *(cookie as *mut StreamCursor);
    let n = (c.data.len() - c.pos).min(cb.max(0) as usize);
    std::ptr::copy_nonoverlapping(c.data.as_ptr().add(c.pos), buf, n);
    c.pos += n;
    *pcb = n as i32;
    0
}

/// Insère un document RTF à la place de la sélection.
fn stream_rtf_into_selection(e: HWND, rtf: &str) {
    let mut cur = StreamCursor { data: rtf.as_bytes().to_vec(), pos: 0 };
    let es = EditStream { cookie: &mut cur as *mut _ as usize, error: 0, callback: Some(stream_in_cb) };
    send(e, EM_STREAMIN_, 0x0002 /* SF_RTF */ | 0x8000 /* SFF_SELECTION */, &es as *const _ as isize);
}

/// Ctrl+V dans la zone de texte : garde gras, italique, souligné, barré, taille, couleurs et surlignage
/// (depuis Word, Outlook, WordPad, LibreOffice via RTF ; navigateurs, Teams, Outlook web via HTML).
/// La police devient celle du collage enrichi ; listes en « • » ; images et objets ignorés.
fn editor_paste_rich() {
    let e = h().text;
    let has_rich = insert::clipboard_has("Rich Text Format") || insert::clipboard_has("HTML Format");
    if has_rich {
        // Le passage collé garde SA mise en forme, pas celle du curseur (ex. gras en cours)
        re_set_fmt(e, SCF_SELECTION_, &default_format(&editor_font()));
    }
    if insert::clipboard_has("Rich Text Format") {
        let f = unsafe { windows_sys::Win32::System::DataExchange::RegisterClipboardFormatW(wide("Rich Text Format").as_ptr()) };
        send(e, EM_PASTESPECIAL_, f as usize, 0);
        // « Tout sélectionner » dans Word/WordPad copie aussi la dernière marque de paragraphe :
        // collée en fin de texte, elle ajouterait une ligne vide non voulue.
        let (_, caret) = re_get_sel(e);
        let units = re_units(e);
        if caret > 0 && caret as usize == units.len() && units[caret as usize - 1] == 0x0D {
            re_set_sel(e, caret - 1, caret);
            send(e, EM_REPLACESEL_, 1, wide("").as_ptr() as isize);
        }
    } else if let Some(html) = insert::clipboard_named("HTML Format") {
        let spans = crate::rich::spans_from_html(&String::from_utf8_lossy(&html));
        if spans.is_empty() {
            editor_paste_plain();
            return;
        }
        stream_rtf_into_selection(e, &crate::rich::build_rtf(&spans, None, false, &editor_font()));
    } else if insert::clipboard_text().is_some() {
        editor_paste_plain();
        return;
    } else {
        // Seulement une image dans le presse-papiers : elle va dans la zone « Image »
        image_from_clipboard();
        return;
    }
    normalize_editor();
    mark_dirty();
}

/// Ramène le contenu de l'éditeur à ce que Frappe Express sait restituer :
/// numérotation des paragraphes convertie en texte, police unique, mise en page de paragraphe neutre.
fn normalize_editor() {
    let e = h().text;
    let mask = send(e, EM_GETEVENTMASK_, 0, 0);
    send(e, EM_SETEVENTMASK_, 0, 0);
    send(e, WM_SETREDRAW, 0, 0);
    let (_, mut caret) = re_get_sel(e);

    // 1. Listes à puces ou numérotées : le symbole devient du texte
    let units = re_units(e);
    let mut starts = vec![0i32];
    for (i, &u) in units.iter().enumerate() {
        if u == 0x0D && i + 1 < units.len() {
            starts.push(i as i32 + 1);
        }
    }
    let mut marks: Vec<(i32, String)> = Vec::new();
    let mut n = 0u32;
    for &s in &starts {
        re_set_sel(e, s, s);
        let mut pf = ParaFormat2::new();
        send(e, EM_GETPARAFORMAT_, 0, &mut pf as *mut _ as isize);
        if pf.numbering == 0 {
            n = 0;
            continue;
        }
        let m = if pf.numbering == 1 {
            "• ".to_string()
        } else {
            n += 1;
            format!("{}. ", n)
        };
        marks.push((s, m));
    }
    for (s, m) in marks.iter().rev() {
        re_set_sel(e, *s, *s);
        let w = wide(m);
        send(e, EM_REPLACESEL_, 0, w.as_ptr() as isize);
        if *s <= caret {
            caret += m.encode_utf16().count() as i32;
        }
    }

    // 2. Position du curseur dans le texte nettoyé
    let units = re_units(e);
    let c = (caret.max(0) as usize).min(units.len());
    let dropped = units[..c].iter().filter(|&&u| is_dropped_unit(u)).count() as i32;
    let caret_clean = c as i32 - dropped;

    // 3. Relecture des attributs pris en charge, puis rechargement propre
    send(e, EM_SETEVENTMASK_, 0, mask);
    let spans = editor_get_spans();
    editor_set_spans(&spans);
    let mut pf = ParaFormat2::new();
    pf.mask = 0x1 | 0x2 | 0x4 | 0x8 | 0x20 | 0x40 | 0x80 | 0x100; // retraits, alignement, numérotation, espacements
    pf.alignment = 1; // gauche
    re_set_sel(e, 0, -1);
    send(e, EM_SETPARAFORMAT_, 0, &pf as *const _ as isize);
    re_set_sel(e, caret_clean, caret_clean);
    send(e, WM_SETREDRAW, 1, 0);
    unsafe {
        InvalidateRect(e, std::ptr::null(), 1);
    }
    send(e, EM_SCROLLCARET_, 0, 0);
    update_format_bar();
}

// ---------------------------------------------------------------- Marques de mise en page (¶ · →)
static SHOW_MARKS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static RICH_ORIG_PROC: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

fn install_marks_overlay(e: HWND) {
    if e.is_null() {
        return;
    }
    let old = unsafe { SetWindowLongPtrW(e, GWLP_WNDPROC, rich_proc as *const () as isize) };
    RICH_ORIG_PROC.store(old, std::sync::atomic::Ordering::Relaxed);
}

unsafe extern "system" fn rich_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let orig: WNDPROC = std::mem::transmute(RICH_ORIG_PROC.load(std::sync::atomic::Ordering::Relaxed));
    let marks = SHOW_MARKS.load(std::sync::atomic::Ordering::Relaxed);
    let image = EDIT_IMG.with(|c| c.get()).0 > 0;
    if msg == WM_PAINT && (marks || image) {
        use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, GetUpdateRgn};
        let rgn = CreateRectRgn(0, 0, 0, 0);
        let kind = GetUpdateRgn(hwnd, rgn, 0);
        let r = CallWindowProcW(orig, hwnd, msg, wp, lp);
        if marks && kind > 1 {
            draw_marks(hwnd, rgn);
        }
        if image {
            draw_editor_image(hwnd);
        }
        DeleteObject(rgn as _);
        return r;
    }
    let r = CallWindowProcW(orig, hwnd, msg, wp, lp);
    // Redimensionnement : zone de saisie recalculée (avec ou sans image) à partir de la nouvelle taille
    if msg == WM_SIZE {
        update_editor_image();
    }
    r
}

// ---------------------------------------------------------------- Aperçu de l'image dans la zone de texte
// L'image du texte est dessinée dans la zone de texte, à l'endroit où elle sera insérée : en haut
// (« Avant le texte ») ou juste après la dernière ligne (« Après le texte »). C'est un aperçu : elle
// ne fait pas partie du texte modifiable. La zone de saisie (rectangle de mise en forme de RichEdit)
// est réduite pour lui laisser la place.
const EM_SETRECT_: u32 = 0x00B3;
const EN_VSCROLL_: u16 = 0x0602;
const ENM_SCROLL_: u32 = 0x0004;

thread_local! {
    /// Image affichée dans l'éditeur : (largeur, hauteur) à l'écran, avant le texte
    static EDIT_IMG: Cell<(i32, i32, bool)> = const { Cell::new((0, 0, false)) };
}

/// Taille d'affichage : taille réelle (à l'échelle de l'écran), réduite pour tenir dans la place disponible.
fn fit_image(w: i32, hh: i32, max_w: i32, max_h: i32) -> (i32, i32) {
    if w <= 0 || hh <= 0 || max_w <= 0 || max_h <= 0 {
        return (0, 0);
    }
    let k = f64::min(1.0, f64::min(max_w as f64 / w as f64, max_h as f64 / hh as f64));
    (((w as f64) * k).round().max(1.0) as i32, ((hh as f64) * k).round().max(1.0) as i32)
}

/// Zone de saisie (rectangle de mise en forme) et taille de l'aperçu, calculées à partir de la
/// zone cliente de l'éditeur — jamais à partir de la zone précédente, sinon la réduction
/// s'accumulerait à chaque appel. `img` : taille réelle de l'image à l'écran ; `m` : marge.
/// Renvoie (zone de saisie, (largeur, hauteur) de l'aperçu ou (0, 0)).
fn editor_layout(client: RECT, img: Option<(i32, i32)>, before: bool, m: i32, gap: i32, min_text: i32) -> (RECT, (i32, i32)) {
    let base = RECT { left: client.left + m, top: client.top + m / 2, right: client.right - m, bottom: client.bottom - m / 2 };
    let Some((w, hh)) = img else { return (base, (0, 0)) };
    let max_h = ((base.bottom - base.top) * 45 / 100).max(min_text);
    let (dw, dh) = fit_image(w, hh, (base.right - base.left).max(1), max_h);
    if dw == 0 {
        return (base, (0, 0));
    }
    let mut r = base;
    if before {
        r.top += dh + gap;
    } else {
        r.bottom -= dh + gap;
    }
    if r.bottom - r.top < min_text {
        return (base, (0, 0)); // zone trop petite : pas d'aperçu, texte intact
    }
    (r, (dw, dh))
}

/// Recalcule la place réservée à l'image dans l'éditeur (image, position, taille de la zone).
fn update_editor_image() {
    let hs = h();
    let e = hs.text;
    if e.is_null() {
        return;
    }
    let info = try_st(|s| if s.mode == TextMode::Normal { s.cur_image.as_ref().map(|i| (i.largeur as i32, i.hauteur as i32)) } else { None }).flatten();
    let before = send(hs.img_pos, CB_GETCURSEL, 0, 0) == 1;
    unsafe {
        let mut cr: RECT = std::mem::zeroed();
        GetClientRect(e, &mut cr);
        let (r, (dw, dh)) = editor_layout(cr, info.map(|(w, hh)| (sc(w), sc(hh))), before, sc(4), sc(6), sc(24));
        SendMessageW(e, EM_SETRECT_, 0, &r as *const _ as isize);
        EDIT_IMG.with(|c| c.set(if dw > 0 { (dw, dh, before) } else { (0, 0, false) }));
        InvalidateRect(e, std::ptr::null(), 1);
    }
}

/// Fin du texte affiché (ordonnée sous la dernière ligne), en coordonnées de la zone de texte.
fn text_end_y(e: HWND, r: &RECT) -> i32 {
    let units = re_units(e);
    if units.is_empty() {
        return r.top;
    }
    let n = units.len() as i32;
    let p = pos_from_char(e, n);
    // Lecture non bloquante de l'état : cette fonction est appelée pendant la peinture
    let size = try_st(|s| s.cur_font.clone().map(|f| f.sanitized()).unwrap_or_else(|| s.cfg.paste_font()).taille).unwrap_or(11);
    let line = sc((size as i32 * 96 / 72) * 135 / 100);
    if p.x == 0 && p.y == 0 {
        // position non calculable (texte hors de vue) : sous la dernière ligne visible
        return r.bottom;
    }
    p.y + line
}

unsafe fn draw_editor_image(e: HWND) {
    use windows_sys::Win32::Graphics::Gdi::{GetDC, ReleaseDC, SetStretchBltMode, StretchDIBits, BITMAPINFO};
    let (dw, dh, before) = EDIT_IMG.with(|c| c.get());
    if dw <= 0 {
        return;
    }
    let Some(d) = try_st(|s| s.thumb_dib.clone()).flatten() else { return };
    if d.len() <= 40 {
        return;
    }
    let w = i32::from_le_bytes([d[4], d[5], d[6], d[7]]);
    let hh = i32::from_le_bytes([d[8], d[9], d[10], d[11]]).abs();
    let mut r: RECT = std::mem::zeroed();
    SendMessageW(e, EM_GETRECT_, 0, &mut r as *mut _ as isize);
    let mut cr: RECT = std::mem::zeroed();
    GetClientRect(e, &mut cr);
    let gap = sc(6);
    let bg = if PAGE_DARK_NOW.with(|c| c.get()) { pal().surface } else { WHITE };
    let hdc = GetDC(e);
    let y = if before {
        theme::fill(hdc, &RECT { left: cr.left, top: cr.top, right: cr.right, bottom: r.top }, bg);
        r.top - gap - dh
    } else {
        theme::fill(hdc, &RECT { left: cr.left, top: r.bottom, right: cr.right, bottom: cr.bottom }, bg);
        // Juste après le texte ; si le texte remplit la zone, dans la bande réservée en bas
        (text_end_y(e, &r) + gap).clamp(r.top, r.bottom + gap)
    };
    SetStretchBltMode(hdc, 4); // HALFTONE
    StretchDIBits(hdc, r.left, y, dw, dh, 0, 0, w, hh, d[40..].as_ptr() as *const _, d.as_ptr() as *const BITMAPINFO, 0, 0x00CC0020);
    // liseré discret : signale un aperçu (l'image ne fait pas partie du texte modifiable)
    let b = CreateSolidBrush(pal().border);
    windows_sys::Win32::Graphics::Gdi::FrameRect(hdc, &RECT { left: r.left - 1, top: y - 1, right: r.left + dw + 1, bottom: y + dh + 1 }, b);
    DeleteObject(b as _);
    ReleaseDC(e, hdc);
}

fn pos_from_char(e: HWND, i: i32) -> POINT {
    let mut p = POINT { x: 0, y: 0 };
    send(e, EM_POSFROMCHAR_, &mut p as *mut _ as usize, i as isize);
    p
}

/// Dessine ¶ (fin de paragraphe), · (espace) et → (tabulation) par-dessus le texte visible.
unsafe fn draw_marks(e: HWND, clip: windows_sys::Win32::Graphics::Gdi::HRGN) {
    use windows_sys::Win32::Graphics::Gdi::{GetDC, GetTextExtentPoint32W, IntersectClipRect, ReleaseDC, SelectClipRgn, TextOutW};
    let units = re_units(e);
    let n = units.len() as i32;
    let (face, size) = try_st(|s| {
        let f = s.cur_font.clone().map(|f| f.sanitized()).unwrap_or_else(|| s.cfg.paste_font());
        (f.nom, f.taille)
    })
    .unwrap_or(("Calibri".into(), 11));
    let hdc = GetDC(e);
    SelectClipRgn(hdc, clip);
    let mut fr: RECT = std::mem::zeroed();
    send(e, EM_GETRECT_, 0, &mut fr as *mut _ as isize);
    IntersectClipRect(hdc, fr.left, fr.top, fr.right, fr.bottom);
    let fw = wide(&face);
    let height = -((size as i64 * util::dpi() as i64 + 36) / 72) as i32;
    let font = CreateFontW(height, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, fw.as_ptr());
    let old = SelectObject(hdc, font as _);
    SetBkMode(hdc, 1);
    SetTextColor(hdc, if PAGE_DARK_NOW.with(|c| c.get()) { pal().marks } else { 0x00C08040 }); // bleu discret
    let top = POINT { x: fr.left, y: fr.top };
    let bottom = POINT { x: fr.right, y: fr.bottom };
    let first = (send(e, EM_CHARFROMPOS_, 0, &top as *const _ as isize) as i32).clamp(0, n);
    let last = (send(e, EM_CHARFROMPOS_, 0, &bottom as *const _ as isize) as i32 + 1).clamp(0, n);
    let draw = |text: &str, x: i32, y: i32| {
        let w = wide(text);
        TextOutW(hdc, x, y, w.as_ptr(), w.len() as i32 - 1);
    };
    let width_of = |text: &str| -> i32 {
        let w = wide(text);
        let mut sz = windows_sys::Win32::Foundation::SIZE { cx: 0, cy: 0 };
        GetTextExtentPoint32W(hdc, w.as_ptr(), w.len() as i32 - 1, &mut sz);
        sz.cx
    };
    for i in first..last {
        let u = units[i as usize];
        let mark = match u {
            0x20 | 0xA0 => "·",
            0x09 | 0x07 => "→",
            0x0D => "¶",
            0x0B => "↵",
            _ => continue,
        };
        let p = pos_from_char(e, i);
        if mark == "¶" || mark == "↵" {
            draw(mark, p.x + sc(1), p.y);
        } else {
            let q = pos_from_char(e, i + 1);
            let span = if q.y == p.y && q.x > p.x { q.x - p.x } else { width_of(" ") };
            let mw = width_of(mark);
            draw(mark, p.x + (span - mw) / 2, p.y);
        }
    }
    // Fin du texte
    if last >= n {
        let p = pos_from_char(e, n);
        if n == 0 || p.x != 0 || p.y != 0 {
            draw("¶", p.x + sc(1), p.y);
        }
    }
    SelectObject(hdc, old);
    DeleteObject(font as _);
    ReleaseDC(e, hdc);
}

/// Affiche ou masque les marques de mise en page (réglage mémorisé).
fn toggle_marks(on: Option<bool>) {
    let hs = h();
    let v = on.unwrap_or(!SHOW_MARKS.load(std::sync::atomic::Ordering::Relaxed));
    SHOW_MARKS.store(v, std::sync::atomic::Ordering::Relaxed);
    set_checked(hs.fmt_marks, v);
    let res = st(|s| {
        s.cfg.marques_visibles = v;
        config::save(&s.cfg)
    });
    if let Err(e) = res {
        util::log_line(&format!("Enregistrement du réglage des marques impossible : {}", e));
    }
    unsafe {
        InvalidateRect(hs.text, std::ptr::null(), 1);
        SetFocus(hs.text);
    }
}

/// Après une modification ou un déplacement, les marques sont redessinées.
fn refresh_marks() {
    if SHOW_MARKS.load(std::sync::atomic::Ordering::Relaxed) {
        unsafe {
            InvalidateRect(h().text, std::ptr::null(), 0);
        }
    }
}

thread_local! {
    static CUSTOM_COLORS: RefCell<[u32; 16]> = const { RefCell::new([0x00FFFFFF; 16]) };
}

/// Boîte Windows « Couleurs » (couleurs personnalisées conservées pendant la session).
fn choose_color(initial: u32) -> Option<u32> {
    use windows_sys::Win32::UI::Controls::Dialogs::{ChooseColorW, CHOOSECOLORW};
    CUSTOM_COLORS.with(|cc| {
        let mut custom = *cc.borrow();
        let mut c: CHOOSECOLORW = unsafe { std::mem::zeroed() };
        c.lStructSize = std::mem::size_of::<CHOOSECOLORW>() as u32;
        c.hwndOwner = h().main;
        c.rgbResult = swap_rb(initial);
        c.lpCustColors = custom.as_mut_ptr();
        c.Flags = 0x1 | 0x2; // CC_RGBINIT | CC_FULLOPEN
        let ok = unsafe { ChooseColorW(&mut c) } != 0;
        *cc.borrow_mut() = custom;
        if ok { Some(swap_rb(c.rgbResult) & 0xFFFFFF) } else { None }
    })
}

/// Pastille de couleur pour les menus.
unsafe fn swatch(rgb: Option<u32>) -> windows_sys::Win32::Graphics::Gdi::HBITMAP {
    use windows_sys::Win32::Graphics::Gdi::{CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, GetDC, ReleaseDC};
    let sz = sc(16);
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let bmp = CreateCompatibleBitmap(screen, sz, sz);
    let old = SelectObject(dc, bmp as _);
    let all = RECT { left: 0, top: 0, right: sz, bottom: sz };
    let border = CreateSolidBrush(0x00808080);
    FillRect(dc, &all, border);
    DeleteObject(border as _);
    let inner = RECT { left: 1, top: 1, right: sz - 1, bottom: sz - 1 };
    let fill = CreateSolidBrush(rgb.map(swap_rb).unwrap_or(WHITE));
    FillRect(dc, &inner, fill);
    DeleteObject(fill as _);
    if rgb.is_none() {
        // diagonale : « aucune couleur »
        let pen = CreatePen(0, 1, 0x000000C0);
        let op = SelectObject(dc, pen as _);
        windows_sys::Win32::Graphics::Gdi::MoveToEx(dc, 1, sz - 2, std::ptr::null_mut());
        windows_sys::Win32::Graphics::Gdi::LineTo(dc, sz - 1, 0);
        SelectObject(dc, op);
        DeleteObject(pen as _);
    }
    SelectObject(dc, old);
    DeleteDC(dc);
    ReleaseDC(null_mut(), screen);
    bmp
}

/// Menu de couleurs sous le bouton (texte ou surlignage).
fn color_menu(highlight: bool) {
    let hs = h();
    let button = if highlight { hs.fmt_high } else { hs.fmt_color };
    let palette: &[(&str, u32)] = if highlight { &crate::rich::HIGHLIGHTS } else { &crate::rich::TEXT_COLORS };
    const ID_NONE: usize = 1;
    const ID_OTHER: usize = 2;
    const ID_BASE: usize = 10;
    unsafe {
        let m = CreatePopupMenu();
        let mut bitmaps = Vec::new();
        let mut add = |id: usize, label: &str, rgb: Option<u32>, with_swatch: bool| {
            let w = wide(label);
            AppendMenuW(m, MF_STRING, id, w.as_ptr());
            if with_swatch {
                let bmp = swatch(rgb);
                let mut mii: MENUITEMINFOW = std::mem::zeroed();
                mii.cbSize = std::mem::size_of::<MENUITEMINFOW>() as u32;
                mii.fMask = 0x0080; // MIIM_BITMAP
                mii.hbmpItem = bmp;
                SetMenuItemInfoW(m, id as u32, 0, &mii);
                bitmaps.push(bmp);
            }
        };
        add(ID_NONE, if highlight { "Aucun surlignage" } else { "Automatique (noir)" }, None, true);
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        for (i, (name, rgb)) in palette.iter().enumerate() {
            add(ID_BASE + i, name, Some(*rgb), true);
        }
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        add(ID_OTHER, "Autres couleurs…", None, false);
        let mut rc: RECT = std::mem::zeroed();
        GetWindowRect(button, &mut rc);
        let cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN, rc.left, rc.bottom, 0, hs.main, std::ptr::null()) as usize;
        DestroyMenu(m);
        for b in bitmaps {
            DeleteObject(b as _);
        }
        match cmd {
            0 => {
                SetFocus(hs.text);
            }
            ID_NONE => apply_color(highlight, None),
            ID_OTHER => {
                let init = if highlight { 0xFFFF00 } else { 0xC00000 };
                match choose_color(init) {
                    Some(c) => apply_color(highlight, Some(c)),
                    None => {
                        SetFocus(hs.text);
                    }
                }
            }
            n if n >= ID_BASE && n - ID_BASE < palette.len() => apply_color(highlight, Some(palette[n - ID_BASE].1)),
            _ => {}
        }
    }
}

/// Menu contextuel de la zone de texte (le contrôle RichEdit n'en fournit pas).
fn editor_context_menu(lp: LPARAM) {
    let e = h().text;
    const ID_UNDO: usize = 1;
    const ID_CUT: usize = 2;
    const ID_COPY: usize = 3;
    const ID_PASTE: usize = 4;
    const ID_PASTE_PLAIN: usize = 8;
    const ID_MARKS: usize = 9;
    const ID_DEL: usize = 5;
    const ID_ALL: usize = 6;
    const ID_PLAIN: usize = 7;
    let (a, b) = re_get_sel(e);
    let has_sel = a != b;
    let can_undo = send(e, 0x00C6 /* EM_CANUNDO */, 0, 0) != 0;
    let can_paste = unsafe { windows_sys::Win32::System::DataExchange::IsClipboardFormatAvailable(13 /* CF_UNICODETEXT */) } != 0;
    unsafe {
        SetFocus(e);
        let m = CreatePopupMenu();
        let add = |id: usize, t: &str, on: bool| {
            let w = wide(t);
            AppendMenuW(m, MF_STRING | if on { 0 } else { MF_GRAYED }, id, w.as_ptr());
        };
        add(ID_UNDO, "Annuler\tCtrl+Z", can_undo);
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        add(ID_CUT, "Couper\tCtrl+X", has_sel);
        add(ID_COPY, "Copier\tCtrl+C", has_sel);
        add(ID_PASTE, "Coller avec la mise en forme\tCtrl+V", can_paste);
        add(ID_PASTE_PLAIN, "Coller en texte brut\tCtrl+Maj+V", can_paste);
        add(ID_DEL, "Supprimer", has_sel);
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        add(ID_PLAIN, "Sans mise en forme", true);
        add(ID_ALL, "Tout sélectionner\tCtrl+A", true);
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        let wm = wide("Afficher les marques de mise en page (¶)\tCtrl+Maj+8");
        AppendMenuW(m, MF_STRING | if SHOW_MARKS.load(std::sync::atomic::Ordering::Relaxed) { MF_CHECKED } else { 0 }, ID_MARKS, wm.as_ptr());
        let (mut x, mut y) = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
        if x == -1 && y == -1 {
            // menu ouvert au clavier (Maj+F10, touche Menu) : sous la zone de texte
            let mut rc: RECT = std::mem::zeroed();
            GetWindowRect(e, &mut rc);
            x = rc.left + sc(10);
            y = rc.top + sc(10);
        }
        let cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, 0, h().main, std::ptr::null()) as usize;
        DestroyMenu(m);
        match cmd {
            ID_UNDO => { send(e, 0x0304 /* WM_UNDO */, 0, 0); }
            ID_CUT => editor_copy(true),
            ID_COPY => editor_copy(false),
            ID_PASTE => editor_paste_rich(),
            ID_PASTE_PLAIN => editor_paste_plain(),
            ID_MARKS => toggle_marks(None),
            ID_DEL => { send(e, 0x0303 /* WM_CLEAR */, 0, 0); }
            ID_ALL => re_set_sel(e, 0, -1),
            ID_PLAIN => clear_format(),
            _ => {}
        }
    }
}

/// Barre de mise en forme visible et active seulement pour un texte normal.
fn show_format_bar(on: bool) {
    let hs = h();
    for c in [hs.fmt_bold, hs.fmt_italic, hs.fmt_under, hs.fmt_strike, hs.fmt_size, hs.fmt_color, hs.fmt_high, hs.fmt_marks, hs.fmt_clear] {
        show(c, on);
    }
    show(hs.fmt_page, on && theme::is_dark());
}

fn font_label(f: &crate::rich::Font) -> String {
    format!("{}, {} pt", f.nom, f.taille)
}

/// Réglage « Police du collage enrichi » (boîte Windows « Police »).
fn choose_paste_font() {
    let hs = h();
    let cur = st(|s| s.cfg.paste_font());
    let Some(new) = font_dialog(if unsafe { IsWindowVisible(hs.settings) } != 0 { hs.settings } else { hs.main }, &cur) else { return };
    let (res, dirty, own) = st(|s| {
        s.cfg.police_collage = new.nom.clone();
        s.cfg.taille_collage = new.taille;
        (config::save(&s.cfg), s.dirty, s.cur_font.is_some())
    });
    set_text(hs.font_btn, &font_label(&new));
    if let Err(e) = res {
        util::error(hs.main, &format!("Enregistrement impossible : {}", e));
        return;
    }
    // Éditeur : nouvelle police de base si le texte en cours n'a pas sa propre police
    if !own && st(|s| s.mode == TextMode::Normal) {
        let spans = editor_get_spans_with(&cur);
        editor_set_spans(&spans);
        if dirty {
            mark_dirty();
        }
    }
    update_text_font_ui();
    update_status(&format!("Police du collage enrichi : {}.", font_label(&new)));
}

/// Boîte Windows « Police » : renvoie la police choisie (nom, taille), ou None si annulé.
fn font_dialog(owner: HWND, cur: &crate::rich::Font) -> Option<crate::rich::Font> {
    use windows_sys::Win32::Graphics::Gdi::LOGFONTW;
    use windows_sys::Win32::UI::Controls::Dialogs::{ChooseFontW, CHOOSEFONTW};
    let mut lf: LOGFONTW = unsafe { std::mem::zeroed() };
    for (i, c) in cur.nom.encode_utf16().take(31).enumerate() {
        lf.lfFaceName[i] = c;
    }
    lf.lfHeight = -((cur.taille as i64 * util::dpi() as i64 + 36) / 72) as i32;
    lf.lfWeight = 400;
    lf.lfCharSet = 1;
    let mut cf: CHOOSEFONTW = unsafe { std::mem::zeroed() };
    cf.lStructSize = std::mem::size_of::<CHOOSEFONTW>() as u32;
    cf.hwndOwner = owner;
    cf.lpLogFont = &mut lf;
    cf.iPointSize = cur.taille as i32 * 10;
    // CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT | CF_NOSCRIPTSEL | CF_LIMITSIZE | CF_NOVERTFONTS | CF_SCALABLEONLY
    cf.Flags = 0x1 | 0x40 | 0x0080_0000 | 0x2000 | 0x0100_0000 | 0x0002_0000;
    cf.nSizeMin = 6;
    cf.nSizeMax = 72;
    if unsafe { ChooseFontW(&mut cf) } == 0 {
        return None;
    }
    let nom = util::from_wide(&lf.lfFaceName);
    let taille = ((cf.iPointSize + 5) / 10).clamp(6, 72) as u16;
    if nom.trim().is_empty() {
        return None;
    }
    Some(crate::rich::Font { nom: nom.trim().to_string(), taille }.sanitized())
}

/// Bouton « Police » du détail : choix d'une police propre au texte en cours.
fn choose_text_font() {
    let hs = h();
    let cur = editor_font();
    if let Some(f) = font_dialog(hs.main, &cur) {
        set_text_font(Some(f));
    }
    unsafe {
        SetFocus(hs.text);
    }
}

/// Police propre du texte en cours (None : police du collage enrichi). Le contenu est conservé.
fn set_text_font(font: Option<crate::rich::Font>) {
    if st(|s| s.mode != TextMode::Normal) {
        return;
    }
    let old = editor_font();
    let same = st(|s| s.cur_font == font);
    if same {
        return;
    }
    let spans = editor_get_spans_ref(&old);
    st(|s| s.cur_font = font);
    editor_set_spans(&spans);
    update_text_font_ui();
    mark_dirty();
}

/// Libellé du bouton « Police » du détail et état du bouton « Par défaut ».
fn update_text_font_ui() {
    let hs = h();
    let (own, f) = st(|s| (s.cur_font.is_some(), s.cur_font.clone().map(|f| f.sanitized()).unwrap_or_else(|| s.cfg.paste_font())));
    let label = if own { font_label(&f) } else { format!("{}  (par défaut)", font_label(&f)) };
    set_text(hs.txt_font, &label);
    enable(hs.txt_font_reset, own);
}

/// Lecture des segments par rapport à une police de base donnée (changement de police du texte).
fn editor_get_spans_ref(reference: &crate::rich::Font) -> Vec<crate::rich::Span> {
    let saved = st(|s| s.cur_font.replace(reference.clone()));
    let spans = editor_get_spans();
    st(|s| s.cur_font = saved);
    spans
}

/// Lecture des segments avec une police de référence donnée (changement de police par défaut).
fn editor_get_spans_with(reference: &crate::rich::Font) -> Vec<crate::rich::Span> {
    // On relit avec l'ancienne taille de référence, puis on rétablit la configuration.
    let (old_nom, old_taille) = (reference.nom.clone(), reference.taille);
    let saved = st(|s| {
        let v = (s.cfg.police_collage.clone(), s.cfg.taille_collage);
        s.cfg.police_collage = old_nom;
        s.cfg.taille_collage = old_taille;
        v
    });
    let spans = editor_get_spans();
    st(|s| {
        s.cfg.police_collage = saved.0;
        s.cfg.taille_collage = saved.1;
    });
    spans
}

// ---------------------------------------------------------------- Liste et éditeur
fn first_line_preview(t: &str, max: usize) -> String {
    let line = t.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
    let mut s: String = line.chars().take(max).collect();
    if line.chars().count() > max || t.trim().lines().count() > 1 {
        s.push('…');
    }
    s
}

/// Texte affiché dans les listes pour un élément (jamais la valeur d'un mot de passe).
fn display_label(t: &Snippet, max: usize) -> String {
    if t.secret {
        if t.libelle.trim().is_empty() { MASK.to_string() } else { format!("{}   {}", t.libelle, MASK) }
    } else {
        let base = if t.libelle.trim().is_empty() {
            if t.texte.trim().is_empty() { String::new() } else { first_line_preview(&t.texte, max) }
        } else {
            t.libelle.clone()
        };
        let mut tags = String::new();
        if t.has_image() {
            tags.push_str("[Image] ");
        }
        if t.has_styled_spans() {
            tags.push_str("[Mis en forme] ");
        } else if t.police.is_some() {
            tags.push_str("[Police] ");
        }
        format!("{}{}", tags, base).trim_end().to_string()
    }
}

/// Recherche : le contenu des mots de passe n'est jamais examiné.
fn matches_filter(t: &Snippet, filter: &str) -> bool {
    filter.is_empty()
        || (!t.abbr_hidden() && t.abreviation.to_lowercase().contains(filter))
        || t.libelle.to_lowercase().contains(filter)
        || (!t.secret && t.texte.to_lowercase().contains(filter))
}

fn refresh_list(select: Option<usize>) {
    let hs = h();
    let filter = get_text(hs.search).to_lowercase();
    let rows: Vec<(usize, String, String, String)> = st(|s| {
        let mut rows: Vec<(usize, String, String, String, u32)> = s
            .cfg
            .textes
            .iter()
            .enumerate()
            .filter(|(_, t)| matches_filter(t, &filter))
            .map(|(i, t)| {
                (i, t.shown_abbr(&s.cfg.prefixe), display_label(t, 60), t.utilisations.to_string(), t.utilisations)
            })
            .collect();
        let textes = &s.cfg.textes;
        match s.cfg.tri {
            // Z-A ; les abréviations masquées restent en dernier
            1 => rows.sort_by(|a, b| {
                let (ta, tb) = (&textes[a.0], &textes[b.0]);
                ta.abbr_hidden().cmp(&tb.abbr_hidden()).then_with(|| {
                    if ta.abbr_hidden() { a.0.cmp(&b.0) } else { b.0.cmp(&a.0) }
                })
            }),
            2 | 3 => {
                let desc = s.cfg.tri == 3;
                rows.sort_by(|a, b| {
                    let (ka, kb) = (config::sort_key(&a.2), config::sort_key(&b.2));
                    // Libellés vides toujours en dernier
                    (ka.is_empty()).cmp(&kb.is_empty()).then_with(|| if desc { kb.cmp(&ka) } else { ka.cmp(&kb) }).then(a.0.cmp(&b.0))
                })
            }
            4 => rows.sort_by(|a, b| b.4.cmp(&a.4).then(a.0.cmp(&b.0))),
            _ => {} // 0 : ordre de rangement (abréviation A-Z)
        }
        let rows: Vec<(usize, String, String, String)> = rows.into_iter().map(|r| (r.0, r.1, r.2, r.3)).collect();
        s.visible = rows.iter().map(|r| r.0).collect();
        s.refreshing = true;
        rows
    });
    // Position de défilement conservée (la liste est reconstruite)
    let top = send(hs.list, LVM_GETTOPINDEX, 0, 0).max(0);
    send(hs.list, WM_SETREDRAW, 0, 0);
    send(hs.list, LVM_DELETEALLITEMS, 0, 0);
    let mut sel_row: Option<usize> = None;
    for (row, (idx, abbr, lib, uses)) in rows.iter().enumerate() {
        // N° : position dans la liste complète (stable même quand la liste est filtrée)
        let mut n = wide(&(idx + 1).to_string());
        let mut item: LVITEMW = unsafe { std::mem::zeroed() };
        item.mask = LVIF_TEXT;
        item.iItem = row as i32;
        item.pszText = n.as_mut_ptr();
        send(hs.list, LVM_INSERTITEMW, 0, &item as *const _ as isize);
        for (col, txt) in [(1, abbr), (2, lib), (3, uses)] {
            let mut w = wide(txt);
            let mut sub: LVITEMW = unsafe { std::mem::zeroed() };
            sub.iSubItem = col;
            sub.pszText = w.as_mut_ptr();
            send(hs.list, LVM_SETITEMTEXTW, row, &sub as *const _ as isize);
        }
        if Some(*idx) == select {
            sel_row = Some(row);
        }
    }
    if top > 0 && (top as usize) < rows.len() {
        let mut ir = RECT { left: 0x0 /* LVIR_BOUNDS */, top: 0, right: 0, bottom: 0 };
        send(hs.list, LVM_GETITEMRECT, 0, &mut ir as *mut _ as isize);
        let row_h = (ir.bottom - ir.top).max(1);
        send(hs.list, LVM_SCROLL, 0, (top as i32 * row_h) as isize);
    }
    if let Some(r) = sel_row {
        select_row(r);
    }
    send(hs.list, WM_SETREDRAW, 1, 0);
    unsafe {
        InvalidateRect(hs.list, std::ptr::null(), 1);
    }
    st(|s| s.refreshing = false);
    update_summary();
}

/// Met à jour la seule cellule « Usages » d'un texte (sans reconstruire la liste).
fn update_usage_cell(idx: usize) {
    let hs = h();
    let found = st(|s| s.visible.iter().position(|&i| i == idx).map(|row| (row, s.cfg.textes.get(idx).map(|t| t.utilisations).unwrap_or(0))));
    if let Some((row, n)) = found {
        let mut w = wide(&n.to_string());
        let mut sub: LVITEMW = unsafe { std::mem::zeroed() };
        sub.iSubItem = 3;
        sub.pszText = w.as_mut_ptr();
        send(hs.list, LVM_SETITEMTEXTW, row, &sub as *const _ as isize);
    }
    update_summary();
}

/// Sélectionne une ligne sans déclencher le chargement de l'éditeur.
fn select_row(row: usize) {
    let hs = h();
    let prev = st(|s| std::mem::replace(&mut s.refreshing, true));
    let mut item: LVITEMW = unsafe { std::mem::zeroed() };
    item.stateMask = LVIS_SELECTED | LVIS_FOCUSED;
    item.state = LVIS_SELECTED | LVIS_FOCUSED;
    send(hs.list, LVM_SETITEMSTATE, row, &item as *const _ as isize);
    send(hs.list, LVM_ENSUREVISIBLE, row, 0);
    st(|s| s.refreshing = prev);
}

fn clear_list_selection() {
    let hs = h();
    let prev = st(|s| std::mem::replace(&mut s.refreshing, true));
    let mut item: LVITEMW = unsafe { std::mem::zeroed() };
    item.stateMask = LVIS_SELECTED;
    item.state = 0;
    send(hs.list, LVM_SETITEMSTATE, usize::MAX /* -1 : toutes */, &item as *const _ as isize);
    st(|s| s.refreshing = prev);
}

fn focus_list_first() {
    let hs = h();
    unsafe { SetFocus(hs.list); }
    let has = st(|s| !s.visible.is_empty());
    if has && send(hs.list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize) < 0 {
        let mut item: LVITEMW = unsafe { std::mem::zeroed() };
        item.stateMask = LVIS_SELECTED | LVIS_FOCUSED;
        item.state = LVIS_SELECTED | LVIS_FOCUSED;
        send(hs.list, LVM_SETITEMSTATE, 0, &item as *const _ as isize); // déclenche le chargement
    }
}

/// Propose d'enregistrer les modifications en cours. Renvoie false si l'utilisateur annule.
fn confirm_discard() -> bool {
    let (dirty, name) = st(|s| {
        (s.dirty, s.current.and_then(|i| s.cfg.textes.get(i)).map(|t| t.shown_abbr(&s.cfg.prefixe)))
    });
    if !dirty {
        return true;
    }
    let q = match name {
        Some(n) => format!("Le texte « {} » a été modifié.\n\nEnregistrer les modifications ?", n),
        None => "Le nouveau texte n'a pas été enregistré.\n\nL'enregistrer maintenant ?".to_string(),
    };
    match util::ask_yes_no_cancel(h().main, &q) {
        6 => save_snippet(),
        7 => {
            st(|s| s.dirty = false);
            true
        }
        _ => false,
    }
}

fn on_select_row(row: i32) {
    let Some(idx) = st(|s| s.visible.get(row as usize).copied()) else { return };
    if st(|s| s.current == Some(idx) && !s.dirty) {
        return;
    }
    let target = st(|s| s.cfg.textes[idx].abreviation.clone());
    if !confirm_discard() {
        // Annulation : on revient sur l'élément en cours
        let cur = st(|s| s.current);
        refresh_list(cur);
        return;
    }
    let idx = st(|s| s.cfg.find(&target));
    refresh_list(idx);
    load_editor(idx);
}

/// Affiche la zone de texte adaptée : texte normal, saisie d'un mot de passe, ou mot de passe enregistré.
fn set_text_mode(mode: TextMode) {
    let hs = h();
    st(|s| s.mode = mode);
    let normal = mode == TextMode::Normal;
    let new_secret = mode == TextMode::NewSecret;
    let saved = mode == TextMode::SavedSecret;
    show(hs.text, normal);
    show_format_bar(normal);
    show(hs.hint_lbl, normal);
    for c in [hs.font_lbl, hs.txt_font, hs.txt_font_reset] {
        show(c, normal);
    }
    show(hs.chk_anywhere, !normal);
    enable(hs.chk_anywhere, new_secret);
    show(hs.chk_hide_abbr, !normal);
    enable(hs.chk_hide_abbr, new_secret);
    if normal {
        set_checked(hs.chk_hide_abbr, false);
    }
    for c in [hs.img_lbl, hs.thumb, hs.b_img_file, hs.b_img_paste, hs.b_img_del, hs.img_pos_lbl, hs.img_pos, hs.img_w_lbl, hs.img_w, hs.img_px_lbl] {
        show(c, normal);
    }
    for c in [hs.pw_lbl1, hs.pw1, hs.pw_lbl2, hs.pw2] {
        show(c, new_secret);
    }
    show(hs.secret_dots, saved);
    show(hs.secret_info, !normal);
    set_text(hs.text_lbl, if normal { "Texte à insérer :" } else { "Valeur secrète :" });
    if new_secret {
        set_text(
            hs.secret_info,
            "Saisissez deux fois la valeur secrète (mot de passe, code PIN, clé…).\n\n\
             Après enregistrement, elle ne pourra plus jamais être affichée ni modifiée : \
             elle sera seulement insérée par frappe simulée (jamais via le presse-papiers), \
             et uniquement dans un champ « mot de passe » dont le contenu est masqué à l'écran. \
             En cas de doute, supprimez-la et recréez-la.",
        );
    } else if saved {
        set_text(
            hs.secret_info,
            "Valeur secrète enregistrée : elle n'est pas consultable.\n\n\
             Elle reste utilisable par son abréviation ou par la mini-fenêtre, dans un champ \
             « mot de passe » (sauf si la case ci-dessus est cochée).\n\
             Pour la changer : cliquez sur Supprimer, puis recréez-la.",
        );
    }
    for e in [hs.abbr, hs.label] {
        send(e, EM_SETREADONLY_, saved as usize, 0);
    }
    set_checked(hs.chk_secret, !normal);
    enable(hs.chk_secret, !saved);
    enable(hs.chk_enter, !saved);
    unsafe {
        InvalidateRect(hs.mode_lbl, std::ptr::null(), 1);
    }
    update_buttons();
    update_editor_image();
    apply_abbr_masking();
}

fn load_editor(idx: Option<usize>) {
    let hs = h();
    let snip: Snippet = st(|s| {
        s.loading = true;
        s.current = idx;
        let t = idx.and_then(|i| s.cfg.textes.get(i).cloned()).unwrap_or_default();
        s.cur_font = if t.secret { None } else { t.police.clone() };
        t
    });
    // Abréviation masquée : jamais chargée dans un contrôle
    set_text(hs.abbr, if snip.abbr_hidden() { config::ABBR_MASK } else { &snip.abreviation });
    set_text(hs.label, &snip.libelle);
    set_checked(hs.chk_hide_abbr, snip.abbr_hidden());
    set_text(hs.pw1, "");
    set_text(hs.pw2, "");
    if snip.secret {
        editor_set_spans(&[]); // la valeur n'est jamais chargée dans un contrôle
        set_text_mode(TextMode::SavedSecret);
    } else {
        editor_set_spans(&snip.spans());
        set_text_mode(TextMode::Normal);
    }
    set_checked(hs.chk_enter, snip.entree_finale);
    set_checked(hs.chk_anywhere, snip.hors_champ_masque);
    apply_abbr_masking();
    update_text_font_ui();
    send(hs.img_pos, CB_SETCURSEL, if snip.image_avant { 1 } else { 0 }, 0);
    set_text(hs.img_w, &snip.image.as_ref().map(|i| i.largeur).unwrap_or(picture::DEFAULT_MAX_WIDTH).to_string());
    set_image(if snip.secret { None } else { snip.image.clone() });
    st(|s| {
        s.loading = false;
        s.dirty = false;
    });
    update_mode_label();
    update_trigger_label();
}

/// État des boutons : Enregistrer seulement s'il y a des modifications ; Dupliquer et Supprimer
/// seulement pour un texte existant (Dupliquer : jamais pour un mot de passe).
fn update_buttons() {
    let hs = h();
    let (dirty, mode, cur) = st(|s| (s.dirty, s.mode, s.current.is_some()));
    enable(hs.b_save, dirty && mode != TextMode::SavedSecret);
    enable(hs.b_dup, cur && mode == TextMode::Normal);
    enable(hs.b_delete, cur);
}

// ---------------------------------------------------------------- Image de l'élément en cours
fn mark_dirty() {
    let changed = st(|s| {
        if s.loading { false } else { s.dirty = true; true }
    });
    if changed {
        update_mode_label();
    }
}

/// Définit l'image affichée dans l'éditeur (et sa vignette).
fn set_image(img: Option<ImageData>) {
    let hs = h();
    let dib = img.as_ref().and_then(picture::on_white).map(|rgb| picture::to_dib24(&rgb));
    let label = match &img {
        Some(i) => format!("Image (facultative) : {} × {} px", i.largeur, i.hauteur),
        None => "Image (facultative) :".to_string(),
    };
    let has = img.is_some();
    st(|s| {
        s.cur_image = img;
        s.thumb_dib = dib;
    });
    set_text(hs.img_lbl, &label);
    enable(hs.b_img_del, has);
    unsafe {
        InvalidateRect(hs.thumb, std::ptr::null(), 1);
    }
    update_editor_image();
}

fn current_max_width() -> u32 {
    get_text(h().img_w).trim().parse::<u32>().ok().filter(|w| *w >= 16).unwrap_or(picture::DEFAULT_MAX_WIDTH).min(4000)
}

fn image_from_file() {
    let Some(path) = image_file_dialog() else { return };
    let hs = h();
    match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| picture::from_bytes(&b, current_max_width())) {
        Ok(img) => {
            set_image(Some(img));
            mark_dirty();
        }
        Err(e) => util::error(hs.main, &format!("Impossible d'utiliser cette image : {}.", e)),
    }
}

fn image_from_clipboard() {
    let hs = h();
    match insert::clipboard_image(current_max_width()) {
        Some(Ok(img)) => {
            set_image(Some(img));
            mark_dirty();
        }
        Some(Err(e)) => util::error(hs.main, &format!("Impossible d'utiliser l'image du presse-papiers : {}.", e)),
        None => util::info(
            hs.main,
            "Le presse-papiers ne contient pas d'image.\n\nCopiez d'abord une image (capture d'écran avec Win+Maj+S, \
             image copiée dans une application, ou fichier image copié dans l'Explorateur).",
        ),
    }
}

/// Dessin de la vignette (proportions conservées, centrée).
unsafe fn draw_thumbnail(dis: &DRAWITEMSTRUCT) {
    use windows_sys::Win32::Graphics::Gdi::{SetStretchBltMode, StretchDIBits, BITMAPINFO};
    let hs = h();
    let hdc = dis.hDC;
    let rc = dis.rcItem;
    theme::fill(hdc, &rc, pal().surface);
    let dib = try_st(|s| s.thumb_dib.clone()).flatten();
    match dib {
        Some(d) if d.len() > 40 => {
            let w = i32::from_le_bytes([d[4], d[5], d[6], d[7]]);
            let hh = i32::from_le_bytes([d[8], d[9], d[10], d[11]]).abs();
            let (bw, bh) = (rc.right - rc.left - 4, rc.bottom - rc.top - 4);
            if w <= 0 || hh <= 0 || bw <= 0 || bh <= 0 {
                return;
            }
            let scale = f64::min(bw as f64 / w as f64, bh as f64 / hh as f64).min(1.0);
            let (dw, dh) = (((w as f64) * scale) as i32, ((hh as f64) * scale) as i32);
            let (dx, dy) = (rc.left + 2 + (bw - dw) / 2, rc.top + 2 + (bh - dh) / 2);
            SetStretchBltMode(hdc, 4); // HALFTONE
            StretchDIBits(hdc, dx, dy, dw.max(1), dh.max(1), 0, 0, w, hh, d[40..].as_ptr() as *const _, d.as_ptr() as *const BITMAPINFO, 0, 0x00CC0020);
        }
        _ => {
            SetBkMode(hdc, 1);
            SetTextColor(hdc, pal().muted);
            let old = SelectObject(hdc, hs.font as _);
            let mut t = wide("Aucune image");
            let mut r = rc;
            DrawTextW(hdc, t.as_mut_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(hdc, old);
        }
    }
}

fn image_file_dialog() -> Option<String> {
    let hs = h();
    let mut buf = [0u16; 1024];
    let filter: Vec<u16> = "Images (*.png;*.jpg;*.jpeg;*.bmp;*.gif)\0*.png;*.jpg;*.jpeg;*.bmp;*.gif\0Tous les fichiers (*.*)\0*.*\0\0".encode_utf16().collect();
    let title = wide("Choisir une image");
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hs.main;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST;
    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok != 0 { Some(util::from_wide(&buf)) } else { None }
}

/// Case « Mot de passe » cochée/décochée pendant la saisie.
fn on_secret_toggled() {
    let hs = h();
    if st(|s| s.mode == TextMode::SavedSecret) {
        set_checked(hs.chk_secret, true);
        return;
    }
    let to_secret = is_checked(hs.chk_secret);
    st(|s| s.loading = true);
    if to_secret {
        st(|s| s.cur_font = None);
        update_text_font_ui();
        set_checked(hs.chk_anywhere, false);
        set_checked(hs.chk_hide_abbr, false);
        let t = editor_plain_text().replace('\n', " ");
        set_text(hs.pw1, &t);
        set_text(hs.pw2, &t);
        set_text_mode(TextMode::NewSecret);
        unsafe { SetFocus(hs.pw1); }
    } else {
        editor_set_spans(&[crate::rich::Span::plain(&get_text(hs.pw1))]);
        set_text(hs.pw1, "");
        set_text(hs.pw2, "");
        set_text_mode(TextMode::Normal);
    }
    st(|s| {
        s.loading = false;
        s.dirty = true;
    });
    update_mode_label();
}

fn update_mode_label() {
    let (cur, dirty, prefix, mode) = st(|s| {
        (s.current.and_then(|i| s.cfg.textes.get(i)).map(|t| t.shown_abbr("")), s.dirty, s.cfg.prefixe.clone(), s.mode)
    });
    let mut t = match (cur, mode) {
        (Some(a), TextMode::SavedSecret) => format!("Valeur secrète « {}{} » — non consultable", prefix, a),
        (Some(a), _) => format!("Modification de « {}{} »", prefix, a),
        (None, TextMode::NewSecret) => "Nouvelle valeur secrète".to_string(),
        (None, _) => "Nouveau texte".to_string(),
    };
    if dirty {
        t.push_str("   — modifications non enregistrées");
    }
    set_text(h().mode_lbl, &t);
    update_buttons();
}

/// Saisie de l'abréviation en points (case « Masquer aussi l'abréviation » d'une nouvelle
/// valeur secrète). Une abréviation masquée enregistrée n'est jamais chargée : le champ montre
/// seulement des points, en clair.
fn apply_abbr_masking() {
    let hs = h();
    let typing_hidden = is_checked(hs.chk_hide_abbr) && st(|s| s.mode == TextMode::NewSecret);
    send(hs.abbr, 0x00CC /* EM_SETPASSWORDCHAR */, if typing_hidden { 0x25CF } else { 0 }, 0);
    unsafe {
        InvalidateRect(hs.abbr, std::ptr::null(), 1);
    }
    update_trigger_label();
}

fn update_trigger_label() {
    let hs = h();
    let a = get_text(hs.abbr).trim().to_string();
    let prefix = st(|s| s.cfg.prefixe.clone());
    let hidden = is_checked(hs.chk_hide_abbr) && st(|s| s.mode != TextMode::Normal);
    let t = if hidden {
        "→ abréviation masquée : tapez-la de mémoire".to_string()
    } else if a.is_empty() {
        String::new()
    } else {
        format!("→ se déclenche en tapant  {}{}", prefix, a)
    };
    set_text(hs.trig_lbl, &t);
}

fn new_snippet() {
    if !confirm_discard() {
        return;
    }
    clear_list_selection();
    load_editor(None);
    unsafe { SetFocus(h().abbr); }
}

/// « Nouvelle valeur secrète » : éditeur directement en saisie masquée.
fn new_secret_snippet() {
    if !confirm_discard() {
        return;
    }
    let hs = h();
    clear_list_selection();
    load_editor(None);
    set_checked(hs.chk_secret, true);
    on_secret_toggled();
    st(|s| s.dirty = false); // rien n'est encore saisi
    update_mode_label();
    update_status("Nouvelle valeur secrète : abréviation, puis valeur saisie deux fois, puis Enregistrer.");
    unsafe { SetFocus(hs.abbr); }
}

/// Valide et enregistre le texte en cours. Renvoie true en cas de succès.
fn save_snippet() -> bool {
    let hs = h();
    let mode = st(|s| s.mode);
    if mode == TextMode::SavedSecret {
        util::info(hs.main, "Une valeur secrète enregistrée ne peut pas être modifiée.\nPour la changer : Supprimer, puis la recréer.");
        return false;
    }
    if !st(|s| s.dirty) && st(|s| s.current.is_some()) {
        update_status("Aucune modification à enregistrer.");
        return true;
    }
    let secret = mode == TextMode::NewSecret;
    let abbr = get_text(hs.abbr).trim().to_string();
    let label = get_text(hs.label).trim().to_string();
    let spans = if secret { Vec::new() } else { editor_get_spans() };
    let text = if secret { get_text(hs.pw1) } else { crate::rich::plain_text(&spans) };
    let mise_en_forme = if !secret && crate::rich::is_formatted(&spans) { Some(spans) } else { None };

    if abbr.is_empty() {
        util::warn(hs.main, "Indiquez une abréviation (ex. bjr).");
        unsafe { SetFocus(hs.abbr); }
        return false;
    }
    if abbr.chars().any(|c| c.is_whitespace()) {
        util::warn(hs.main, "L'abréviation ne doit pas contenir d'espace.");
        unsafe { SetFocus(hs.abbr); }
        return false;
    }
    let mut image = if secret { None } else { st(|s| s.cur_image.clone()) };
    let image_avant = send(hs.img_pos, CB_GETCURSEL, 0, 0) == 1;
    // Largeur maximale abaissée : l'image est réduite à l'enregistrement
    if let Some(img) = &image {
        let maxw: u32 = get_text(hs.img_w).trim().parse().unwrap_or(img.largeur);
        if maxw >= 16 && maxw < img.largeur {
            match picture::resize(img, maxw) {
                Ok(r) => image = Some(r),
                Err(e) => {
                    util::warn(hs.main, &format!("Redimensionnement impossible : {}.", e));
                    return false;
                }
            }
        }
    }
    if text.is_empty() && image.is_none() {
        util::warn(hs.main, if secret { "La valeur secrète est vide." } else { "Le texte à insérer est vide (ajoutez un texte et/ou une image)." });
        unsafe { SetFocus(if secret { hs.pw1 } else { hs.text }); }
        return false;
    }
    if secret && text != get_text(hs.pw2) {
        util::warn(hs.main, "Les deux saisies de la valeur secrète ne correspondent pas.");
        set_text(hs.pw2, "");
        unsafe { SetFocus(hs.pw2); }
        return false;
    }
    let conflict = st(|s| match s.cfg.find(&abbr) {
        Some(i) if Some(i) != s.current => Some(s.cfg.textes[i].shown_abbr(&s.cfg.prefixe)),
        _ => None,
    });
    if let Some(c) = conflict {
        util::warn(hs.main, &format!("L'abréviation « {} » existe déjà. Choisissez-en une autre.", c));
        unsafe { SetFocus(hs.abbr); }
        return false;
    }
    // Abréviations qui se masquent mutuellement (ex. « rdv » empêche « rdvtel » de se déclencher)
    let shadow = st(|s| {
        let a = abbr.to_lowercase();
        s.cfg.textes.iter().enumerate().find_map(|(i, t)| {
            if Some(i) == s.current {
                return None;
            }
            let o = t.abreviation.to_lowercase();
            let shown = t.shown_abbr(&s.cfg.prefixe);
            if a.starts_with(&o) {
                Some(format!("« {p}{n} » ne pourra jamais se déclencher : « {o} » se déclenche avant, dès sa dernière lettre.", p = s.cfg.prefixe, n = abbr, o = shown))
            } else if o.starts_with(&a) {
                Some(format!("« {o} » ne pourra plus se déclencher : « {p}{n} » se déclenchera avant, dès sa dernière lettre.", p = s.cfg.prefixe, n = abbr, o = shown))
            } else {
                None
            }
        })
    });
    if let Some(msg) = shadow {
        if !util::ask_yes_no(hs.main, &format!("{}\n\nEnregistrer quand même ?", msg)) {
            unsafe { SetFocus(hs.abbr); }
            return false;
        }
    }
    if secret {
        let p = st(|s| s.cfg.prefixe.clone());
        let hide = is_checked(hs.chk_hide_abbr);
        let q = if hide {
            if label.is_empty() {
                util::warn(hs.main, "Abréviation masquée : indiquez un libellé, c'est le seul repère qui restera affiché.");
                unsafe { SetFocus(hs.label); }
                return false;
            }
            format!(
                "Enregistrer la valeur secrète « {} » avec une abréviation masquée ?\n\n\
                 Ni la valeur ni l'abréviation ne pourront plus être affichées : retenez bien \
                 l'abréviation que vous venez de saisir, elle ne sera plus jamais montrée.\n\
                 Seule la suppression sera possible.",
                label
            )
        } else {
            format!(
                "Enregistrer la valeur secrète « {}{} » ?\n\n\
                 Après enregistrement, elle ne pourra plus être affichée ni modifiée : \
                 seule sa suppression sera possible.",
                p, abbr
            )
        };
        if !util::ask_yes_no(hs.main, &q) {
            return false;
        }
    }

    // Un texte modifié conserve son compteur d'usage ; un nouveau texte démarre à 0
    let utilisations = st(|s| s.current.and_then(|i| s.cfg.textes.get(i)).map(|t| t.utilisations).unwrap_or(0));
    let police = if secret { None } else { st(|s| s.cur_font.clone()) };
    let snip = Snippet {
        abreviation: abbr.clone(),
        libelle: label,
        texte: text,
        secret,
        image,
        image_avant,
        utilisations,
        mise_en_forme,
        entree_finale: is_checked(hs.chk_enter),
        police,
        hors_champ_masque: secret && is_checked(hs.chk_anywhere),
        abrev_masquee: secret && is_checked(hs.chk_hide_abbr),
    };
    let shown = snip.shown_abbr(&st(|s| s.cfg.prefixe.clone()));
    let (result, idx) = st(|s| {
        match s.current {
            Some(i) if i < s.cfg.textes.len() => s.cfg.textes[i] = snip,
            _ => s.cfg.textes.push(snip),
        }
        s.cfg.sort();
        let idx = s.cfg.find(&abbr);
        s.current = idx;
        s.dirty = false;
        (config::save(&s.cfg), idx)
    });
    sync_engine();
    refresh_list(idx);
    load_editor(idx);
    match result {
        Ok(()) => {
            update_status(&if secret { format!("Valeur secrète « {} » enregistrée.", shown) } else { format!("Texte « {} » enregistré.", shown) });
            true
        }
        Err(e) => {
            util::error(hs.main, &format!("Impossible d'écrire le fichier de configuration :\n{}", e));
            true // modifié en mémoire malgré tout
        }
    }
}

fn delete_snippet() {
    let hs = h();
    let Some((idx, name, secret)) = st(|s| {
        s.current.and_then(|i| s.cfg.textes.get(i).map(|t| (i, if t.abbr_hidden() { format!("{} ({})", t.shown_abbr(&s.cfg.prefixe), t.libelle) } else { t.shown_abbr(&s.cfg.prefixe) }, t.secret)))
    }) else {
        return;
    };
    let what = if secret { "la valeur secrète" } else { "le texte" };
    if !util::ask_yes_no(hs.main, &format!("Supprimer définitivement {} « {} » ?", what, name)) {
        return;
    }
    let r = st(|s| {
        s.cfg.textes.remove(idx);
        s.current = None;
        s.dirty = false;
        config::save(&s.cfg)
    });
    sync_engine();
    refresh_list(None);
    load_editor(None);
    match r {
        Ok(()) => update_status(&format!("« {} » supprimé.", name)),
        Err(e) => util::error(hs.main, &format!("Impossible d'écrire le fichier de configuration :\n{}", e)),
    }
}

/// Transmet préfixe et abréviations au crochet clavier. La liste transmise est conservée par
/// génération : une abréviation détectée juste avant une modification de la liste désigne
/// toujours le bon texte (son index a pu changer entre-temps).
fn sync_engine() {
    let (prefix, abbrs) = st(|s| (s.cfg.prefixe.clone(), s.cfg.textes.iter().map(|t| t.abreviation.clone()).collect::<Vec<_>>()));
    let gen = hook::set_triggers(&prefix, &abbrs);
    st(|s| {
        s.trig_snap.push((gen, abbrs));
        let n = s.trig_snap.len();
        if n > 3 {
            s.trig_snap.drain(..n - 3);
        }
    });
}

/// Index actuel du texte désigné par le crochet (index et génération reçus).
fn resolve_expand(idx: usize, gen: u16) -> Option<usize> {
    st(|s| {
        let snap = s.trig_snap.iter().rev().find(|e| e.0 == gen)?;
        let name = snap.1.get(idx)?;
        s.cfg.find(name)
    })
}

/// Nouveau texte prérempli à partir du texte affiché (Ctrl+D).
fn duplicate_snippet() {
    let hs = h();
    if st(|s| s.mode != TextMode::Normal || s.current.is_none()) {
        return;
    }
    // Le texte affiché (avec ses modifications éventuelles) sert de modèle
    let spans = editor_get_spans();
    let abbr = get_text(hs.abbr).trim().to_string();
    let label = get_text(hs.label).trim().to_string();
    let new_abbr = st(|s| {
        let base: String = abbr.chars().take(MAX_ABBR_LEN - 1).collect();
        (2..100)
            .map(|n| {
                let suffix = n.to_string();
                let keep = MAX_ABBR_LEN.saturating_sub(suffix.len()).min(base.chars().count());
                format!("{}{}", base.chars().take(keep).collect::<String>(), suffix)
            })
            .find(|a| s.cfg.find(a).is_none())
            .unwrap_or_default()
    });
    st(|s| {
        s.loading = true;
        s.current = None;
    });
    clear_list_selection();
    set_text(hs.abbr, &new_abbr);
    set_text(hs.label, &if label.is_empty() { String::new() } else { format!("{} (copie)", label) });
    editor_set_spans(&spans);
    st(|s| {
        s.loading = false;
        s.dirty = true;
    });
    update_mode_label();
    update_trigger_label();
    update_status("Copie prête : modifiez l'abréviation si besoin, puis enregistrez.");
    unsafe {
        SetFocus(hs.abbr);
    }
    send(hs.abbr, 0x00B1 /* EM_SETSEL */, 0, -1);
}

// ---------------------------------------------------------------- Paramètres
fn load_settings_into_ui() {
    let hs = h();
    let (prefix, pm, pv, wm, wv, seuil, active) = st(|s| {
        (
            s.cfg.prefixe.clone(),
            s.cfg.raccourci_modificateurs,
            s.cfg.raccourci_touche,
            s.cfg.raccourci_fenetre_modificateurs,
            s.cfg.raccourci_fenetre_touche,
            s.cfg.seuil_collage,
            s.cfg.expansion_active,
        )
    });
    set_text(hs.prefix, &prefix);
    update_prefix_preview();
    set_hotkey_ctl(hs.hotkey, pm, pv);
    set_hotkey_ctl(hs.hotkey_win, wm, wv);
    set_text(hs.seuil, &seuil.to_string());
    set_checked(hs.chk_active, active);
    set_text(hs.font_btn, &font_label(&st(|s| s.cfg.paste_font())));
    send(hs.theme, CB_SETCURSEL, st(|s| s.cfg.theme).min(2) as usize, 0);
    let marks = st(|s| s.cfg.marques_visibles);
    SHOW_MARKS.store(marks, std::sync::atomic::Ordering::Relaxed);
    set_checked(hs.fmt_marks, marks);
    refresh_autostart_ui();
}

/// Démarrage automatique effectif pour l'utilisateur courant.
fn autostart_effective() -> bool {
    (util::autostart_user() || util::autostart_machine()) && !st(|s| s.cfg.demarrage_auto_desactive)
}

fn refresh_autostart_ui() {
    let hs = h();
    set_checked(hs.chk_auto, autostart_effective());
    enable(hs.chk_auto, true);
    let note = if util::autostart_machine() {
        "Démarrage prévu pour tous les utilisateurs par l'installateur : décocher le désactive pour votre session uniquement."
    } else {
        "Préfixe, seuil et raccourcis : appliqués par OK ou Appliquer. Thème, police et cases à cocher : appliqués immédiatement."
    };
    set_text(hs.note_lbl, note);
}

fn hotkey_valid(mods: u32, vk: u32) -> bool {
    vk == 0 || mods & (MOD_CONTROL | MOD_ALT) != 0 || (0x70..=0x87).contains(&vk)
}

/// Applique préfixe, seuil et raccourcis. Renvoie false si une saisie est invalide.
fn apply_settings() -> bool {
    let hs = h();
    let owner = hs.settings;
    let prefix = get_text(hs.prefix).trim().to_string();
    if prefix.is_empty() || prefix.chars().any(|c| c.is_whitespace()) {
        util::warn(owner, "Le préfixe doit contenir 1 à 5 caractères, sans espace (ex. « ; » ou « // »).");
        unsafe { SetFocus(hs.prefix); }
        return false;
    }
    let seuil: usize = match get_text(hs.seuil).trim().parse() {
        Ok(v) if v <= 100_000 => v,
        _ => {
            util::warn(owner, "Le seuil de collage doit être un nombre entre 0 et 100000.");
            unsafe { SetFocus(hs.seuil); }
            return false;
        }
    };
    let (pm, pv) = get_hotkey_ctl(hs.hotkey);
    let (wm, wv) = get_hotkey_ctl(hs.hotkey_win);
    if !hotkey_valid(pm, pv) || !hotkey_valid(wm, wv) {
        util::warn(owner, "Chaque raccourci doit comporter Ctrl ou Alt (ou être une touche de fonction F1 à F24).");
        unsafe { SetFocus(if hotkey_valid(wm, wv) { hs.hotkey } else { hs.hotkey_win }); }
        return false;
    }
    if pv != 0 && (pm, pv) == (wm, wv) {
        util::warn(owner, "Les deux raccourcis doivent être différents.");
        return false;
    }
    let (old_pm, old_pv, old_wm, old_wv, pok, wok) = st(|s| {
        (s.cfg.raccourci_modificateurs, s.cfg.raccourci_touche, s.cfg.raccourci_fenetre_modificateurs, s.cfg.raccourci_fenetre_touche, s.picker_ok, s.window_ok)
    });
    let mut kept = Vec::new();
    let mut new_p = (old_pm, old_pv);
    let mut new_w = (old_wm, old_wv);
    if (pm, pv) != (old_pm, old_pv) || (wm, wv) != (old_wm, old_wv) || !pok || !wok {
        // Libère d'abord les deux raccourcis : permet notamment de les échanger
        unsafe {
            UnregisterHotKey(hs.main, HOTKEY_PICKER);
            UnregisterHotKey(hs.main, HOTKEY_WINDOW);
        }
        let ok_p = register_hotkey(HOTKEY_PICKER, pm, pv);
        let ok_w = register_hotkey(HOTKEY_WINDOW, wm, wv);
        if ok_p {
            new_p = (pm, pv);
        } else {
            kept.push(format_hotkey(pm, pv));
            set_hotkey_ctl(hs.hotkey, old_pm, old_pv);
        }
        if ok_w {
            new_w = (wm, wv);
        } else {
            kept.push(format_hotkey(wm, wv));
            set_hotkey_ctl(hs.hotkey_win, old_wm, old_wv);
        }
        // En cas d'échec, on tente de rétablir l'ancien raccourci (s'il n'est pas repris par l'autre)
        let fin_p = if ok_p { true } else { new_p != new_w && register_hotkey(HOTKEY_PICKER, old_pm, old_pv) };
        let fin_w = if ok_w { true } else { new_w != new_p && register_hotkey(HOTKEY_WINDOW, old_wm, old_wv) };
        if !fin_p {
            new_p = (0, 0);
            set_hotkey_ctl(hs.hotkey, 0, 0);
        }
        if !fin_w {
            new_w = (0, 0);
            set_hotkey_ctl(hs.hotkey_win, 0, 0);
        }
        st(|s| {
            s.picker_ok = true;
            s.window_ok = true;
        });
    }
    if !kept.is_empty() {
        util::warn(
            owner,
            &format!("{} : déjà utilisé par une autre application.\nL'ancien raccourci est conservé.", kept.join(", ")),
        );
    }
    let r = st(|s| {
        s.cfg.prefixe = prefix;
        s.cfg.seuil_collage = seuil;
        s.cfg.raccourci_modificateurs = new_p.0;
        s.cfg.raccourci_touche = new_p.1;
        s.cfg.raccourci_fenetre_modificateurs = new_w.0;
        s.cfg.raccourci_fenetre_touche = new_w.1;
        config::save(&s.cfg)
    });
    sync_engine();
    let cur = st(|s| s.current);
    refresh_list(cur);
    update_mode_label();
    update_trigger_label();
    update_editor_tile();
    tray_update();
    match r {
        Ok(()) => update_status(if kept.is_empty() { "Paramètres appliqués." } else { "Paramètres appliqués (raccourci inchangé)." }),
        Err(e) => util::error(owner, &format!("Impossible d'écrire le fichier de configuration :\n{}", e)),
    }
    kept.is_empty()
}

fn toggle_active(value: Option<bool>) {
    let on = value.unwrap_or_else(|| !st(|s| s.cfg.expansion_active));
    let r = st(|s| {
        s.cfg.expansion_active = on;
        config::save(&s.cfg)
    });
    hook::ENABLED.store(on, std::sync::atomic::Ordering::Relaxed);
    hook::clear_buffer();
    set_checked(h().chk_active, on);
    tray_update();
    if r.is_ok() {
        update_status(if on { "Expansion automatique activée." } else { "Expansion automatique en pause." });
    }
}

fn toggle_autostart(value: Option<bool>) {
    let on = value.unwrap_or_else(|| !autostart_effective());
    let machine = util::autostart_machine();
    let mut ok = true;
    if on {
        // Réactivation : on lève le refus éventuel ; entrée utilisateur si l'installateur n'en a pas posé
        if !machine && !util::autostart_user() {
            ok = util::set_autostart_user(true);
        }
    } else if util::autostart_user() {
        ok = util::set_autostart_user(false);
    }
    // Entrée « tous les utilisateurs » (HKLM) : non modifiable sans droits administrateur,
    // on mémorise donc le refus dans la configuration de l'utilisateur.
    let r = st(|s| {
        s.cfg.demarrage_auto_desactive = !on && machine;
        if !on && !machine {
            s.cfg.demarrage_auto_desactive = false;
        }
        config::save(&s.cfg)
    });
    if ok && r.is_ok() {
        update_status(if on {
            "Frappe Express démarrera automatiquement à l'ouverture de session."
        } else {
            "Démarrage automatique désactivé pour votre session."
        });
    } else {
        util::error(h().main, "Impossible de modifier le démarrage automatique (registre ou configuration inaccessible).");
    }
    refresh_autostart_ui();
}

// ---------------------------------------------------------------- Chien de garde du crochet clavier
/// Compte les touches enfoncées vues par l'entrée brute.
fn count_raw_key(lp: LPARAM) {
    use windows_sys::Win32::UI::Input::{GetRawInputData, RAWINPUTHEADER, RAWKEYBOARD};
    let mut buf = [0u8; 64];
    let mut size = buf.len() as u32;
    let hdr = std::mem::size_of::<RAWINPUTHEADER>();
    let n = unsafe { GetRawInputData(lp as _, 0x1000_0003 /* RID_INPUT */, buf.as_mut_ptr() as *mut _, &mut size, hdr as u32) };
    if n == u32::MAX || (n as usize) < hdr + std::mem::size_of::<RAWKEYBOARD>() {
        return;
    }
    let header: RAWINPUTHEADER = unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const RAWINPUTHEADER) };
    if header.dwType != 1 {
        return; // RIM_TYPEKEYBOARD
    }
    let kb: RAWKEYBOARD = unsafe { std::ptr::read_unaligned(buf.as_ptr().add(hdr) as *const RAWKEYBOARD) };
    if kb.Message == WM_KEYDOWN || kb.Message == WM_SYSKEYDOWN {
        RAW_KEYS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Chaque seconde : si l'entrée brute a vu au moins 3 frappes depuis la dernière frappe reçue
/// par le crochet, c'est que Windows l'a retiré : on le réinstalle.
fn watchdog() {
    use std::sync::atomic::Ordering::Relaxed;
    let raw = RAW_KEYS.load(Relaxed);
    let hk = hook::HOOK_KEYS.load(Relaxed);
    let (raw_ref, hook_ref) = WATCH.with(|w| w.get());
    match watchdog_step(raw, hk, raw_ref, hook_ref) {
        Watch::Reinstall => {
            hook::request_reinstall("crochet inactif détecté par le chien de garde");
            WATCH.with(|w| w.set((raw, hk)));
        }
        Watch::Rebase => WATCH.with(|w| w.set((raw, hk))),
        Watch::Keep => {}
    }
}

#[derive(Debug, PartialEq)]
enum Watch {
    /// Le crochet a reçu des frappes : nouvelle référence
    Rebase,
    /// Rien à conclure pour l'instant
    Keep,
    /// Au moins 3 frappes réelles sans aucune reçue par le crochet
    Reinstall,
}

/// Règle de décision du chien de garde.
fn watchdog_step(raw: u32, hook_keys: u32, raw_ref: u32, hook_ref: u32) -> Watch {
    if hook_keys != hook_ref {
        Watch::Rebase
    } else if raw.wrapping_sub(raw_ref) >= 3 {
        Watch::Reinstall
    } else {
        Watch::Keep
    }
}

// ---------------------------------------------------------------- Compteurs d'usage
/// Compte une insertion ; l'enregistrement est groupé quelques secondes plus tard.
fn count_use(idx: usize) {
    st(|s| {
        if let Some(t) = s.cfg.textes.get_mut(idx) {
            t.count_use();
            s.stats_dirty = true;
        }
    });
    if st(|s| s.cfg.tri == 4) {
        let cur = st(|s| s.current);
        refresh_list(cur); // l'ordre peut changer
    } else {
        update_usage_cell(idx);
    }
    unsafe {
        SetTimer(h().main, TIMER_STATS, 4000, None);
    }
}

/// Enregistre les compteurs s'ils ont changé.
fn save_stats() {
    let r = st(|s| {
        if !s.stats_dirty {
            return None;
        }
        s.stats_dirty = false;
        Some(config::save(&s.cfg))
    });
    if let Some(Err(e)) = r {
        util::log_line(&format!("Enregistrement des compteurs impossible : {}", e));
    }
}

/// Tri suivant après un clic sur l'en-tête de la colonne `col` :
/// N° et Abréviation alternent A-Z / Z-A, Libellé de même, Usages bascule tri par usage / A-Z.
fn next_sort(cur: u8, col: i32) -> u8 {
    match col {
        0 | 1 => if cur == 0 { 1 } else { 0 },
        2 => if cur == 2 { 3 } else { 2 },
        3 => if cur == 4 { 0 } else { 4 },
        _ => cur,
    }
}

fn sort_label(tri: u8) -> &'static str {
    match tri {
        1 => "Liste triée par abréviation, de Z à A.",
        2 => "Liste triée par libellé, de A à Z.",
        3 => "Liste triée par libellé, de Z à A.",
        4 => "Liste triée par nombre d'usages (les plus utilisés d'abord).",
        _ => "Liste triée par abréviation, de A à Z.",
    }
}

fn update_sort_header() {
    // Flèches de tri natives de l'en-tête (comme dans l'Explorateur Windows)
    let tri = st(|s| s.cfg.tri);
    let header = send(h().list, LVM_FIRST + 31 /* LVM_GETHEADER */, 0, 0) as HWND;
    if header.is_null() {
        return;
    }
    let (col, flag) = match tri {
        1 => (1, 0x0200),     // HDF_SORTDOWN
        2 => (2, 0x0400),     // HDF_SORTUP
        3 => (2, 0x0200),
        4 => (3, 0x0200),
        _ => (1, 0x0400),
    };
    for c in 0..4usize {
        let mut item: windows_sys::Win32::UI::Controls::HDITEMW = unsafe { std::mem::zeroed() };
        item.mask = 0x0004; // HDI_FORMAT
        send(header, 0x1200 + 11 /* HDM_GETITEMW */, c, &mut item as *mut _ as isize);
        item.fmt &= !(0x0200 | 0x0400);
        if c == col {
            item.fmt |= flag;
        }
        send(header, 0x1200 + 12 /* HDM_SETITEMW */, c, &item as *const _ as isize);
    }
}

/// Menu contextuel de la liste (clic droit sur une ligne).
fn list_context_menu() {
    let hs = h();
    let cur = st(|s| s.current.and_then(|i| s.cfg.textes.get(i).map(|t| (t.shown_abbr(&s.cfg.prefixe), t.utilisations))));
    unsafe {
        let m = CreatePopupMenu();
        match &cur {
            Some((name, n)) => {
                let label = wide(&format!("Remettre à zéro le compteur de « {} » ({})", name, n));
                AppendMenuW(m, MF_STRING | if *n == 0 { MF_GRAYED } else { 0 }, IDM_RESET_ONE as usize, label.as_ptr());
            }
            None => {
                let label = wide("Remettre à zéro le compteur de l'élément sélectionné");
                AppendMenuW(m, MF_STRING | MF_GRAYED, IDM_RESET_ONE as usize, label.as_ptr());
            }
        }
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        let all = wide("Remettre à zéro tous les compteurs…");
        AppendMenuW(m, MF_STRING, IDM_RESET_ALL as usize, all.as_ptr());
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        TrackPopupMenu(m, TPM_RIGHTBUTTON, pt.x, pt.y, 0, hs.main, std::ptr::null());
        DestroyMenu(m);
    }
}

/// Remise à zéro d'un compteur (élément sélectionné) ou de tous (avec confirmation).
fn reset_counter(all: bool) {
    let hs = h();
    if all {
        let total: u64 = st(|s| s.cfg.textes.iter().map(|t| t.utilisations as u64).sum());
        if total == 0 {
            update_status("Tous les compteurs sont déjà à zéro.");
            return;
        }
        if !util::ask_yes_no(hs.main, &format!("Remettre à zéro les compteurs d'usage de tous les textes ({} insertions au total) ?", total)) {
            return;
        }
    }
    let (r, msg) = st(|s| {
        let msg = if all {
            s.cfg.textes.iter_mut().for_each(|t| t.utilisations = 0);
            "Tous les compteurs d'usage ont été remis à zéro.".to_string()
        } else {
            match s.current.and_then(|i| s.cfg.textes.get_mut(i)) {
                Some(t) => {
                    t.utilisations = 0;
                    format!("Compteur de « {} » remis à zéro.", t.shown_abbr(&s.cfg.prefixe))
                }
                None => return (None, String::new()),
            }
        };
        s.stats_dirty = false;
        (Some(config::save(&s.cfg)), msg)
    });
    match r {
        Some(Ok(())) => update_status(&msg),
        Some(Err(e)) => util::error(hs.main, &format!("Impossible d'écrire le fichier de configuration :\n{}", e)),
        None => return,
    }
    let cur = st(|s| s.current);
    refresh_list(cur);
}

// ---------------------------------------------------------------- Barre d'état
fn update_status(msg: &str) {
    STATUS.with(|s| s.borrow_mut().0 = msg.to_string());
    update_status_rect();
}

fn update_summary() {
    let (n, secrets, active, prefix, total) = st(|s| {
        (
            s.cfg.textes.len(),
            s.cfg.textes.iter().filter(|t| t.secret).count(),
            s.cfg.expansion_active,
            s.cfg.prefixe.clone(),
            s.cfg.textes.iter().map(|t| t.utilisations as u64).sum::<u64>(),
        )
    });
    let mut t = format!(
        "{}  ·  {} texte{}",
        if active { "● Actif" } else { "○ En pause" },
        n,
        if n > 1 { "s" } else { "" },
    );
    if secrets > 0 {
        t.push_str(&format!(" (dont {} valeur{} secrète{})", secrets, if secrets > 1 { "s" } else { "" }, if secrets > 1 { "s" } else { "" }));
    }
    t.push_str(&format!("  ·  préfixe {}  ·  {} insertion{}", prefix, total, if total > 1 { "s" } else { "" }));
    STATUS.with(|s| s.borrow_mut().1 = t);
    update_status_rect();
}

// ---------------------------------------------------------------- Affichage / masquage / sortie
fn show_main() {
    let hs = h();
    let first = st(|s| !std::mem::replace(&mut s.shown_once, true));
    let maximized = first && st(|s| s.cfg.fenetre.map(|p| p.agrandie).unwrap_or(false));
    unsafe {
        ShowWindow(hs.main, if maximized { SW_SHOWMAXIMIZED } else { SW_SHOW });
        if IsIconic(hs.main) != 0 {
            ShowWindow(hs.main, SW_RESTORE);
        }
        SetForegroundWindow(hs.main);
    }
    refresh_autostart_ui();
}

/// Raccourci « Afficher Frappe Express » : met la fenêtre au premier plan, ou la masque si elle y est déjà.
fn toggle_main() {
    let hs = h();
    let front = unsafe { IsWindowVisible(hs.main) != 0 && IsIconic(hs.main) == 0 && GetForegroundWindow() == hs.main };
    if front {
        hide_main();
    } else {
        show_main();
    }
}

fn hide_main() {
    if !confirm_discard() {
        return;
    }
    let cur = st(|s| s.current);
    load_editor(cur); // abandonne les modifications refusées
    remember_placement();
    unsafe { ShowWindow(h().main, SW_HIDE); }
    if !st(|s| std::mem::replace(&mut s.balloon_done, true)) {
        let (wm, wv) = st(|s| (s.cfg.raccourci_fenetre_modificateurs, s.cfg.raccourci_fenetre_touche));
        let how = if wv != 0 { format!("{} ou un clic sur l'icône pour rouvrir.", format_hotkey(wm, wv)) } else { "Clic sur l'icône pour rouvrir.".into() };
        tray_balloon("Frappe Express reste actif", &format!("Vos abréviations restent disponibles. {}", how), false);
    }
}

fn quit_app(ask: bool) {
    if ask && !confirm_discard() {
        return;
    }
    if unsafe { IsWindowVisible(h().main) } != 0 {
        remember_placement();
    }
    save_stats();
    let hs = h();
    unsafe {
        UnregisterHotKey(hs.main, HOTKEY_PICKER);
        UnregisterHotKey(hs.main, HOTKEY_WINDOW);
    }
    stop_live_field();
    tray_delete();
    help::close();
    insert::cleanup_temp();
    unsafe {
        DestroyWindow(hs.popup);
        DestroyWindow(hs.settings);
        DestroyWindow(hs.main);
    }
}

// ---------------------------------------------------------------- Icône de notification
fn nid() -> NOTIFYICONDATAW {
    let mut n: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    n.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = h().main;
    n.uID = 1;
    n
}

fn copy_w(dst: &mut [u16], s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(dst.len() - 1).collect();
    dst[..w.len()].copy_from_slice(&w);
    dst[w.len()] = 0;
}

fn tray_tip() -> String {
    let active = st(|s| s.cfg.expansion_active);
    format!("Frappe Express {} — {}", APP_VERSION, if active { "actif" } else { "en pause" })
}

fn tray_add() {
    let mut n = nid();
    n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    n.uCallbackMessage = WM_APP_TRAY;
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cx = GetSystemMetrics(SM_CXSMICON);
        n.hIcon = LoadImageW(hinst, 1 as _, IMAGE_ICON, cx, cx, 0) as HICON;
    }
    copy_w(&mut n.szTip, &tray_tip());
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &n);
        Shell_NotifyIconW(NIM_ADD, &n);
    }
}

fn tray_update() {
    let mut n = nid();
    n.uFlags = NIF_TIP;
    copy_w(&mut n.szTip, &tray_tip());
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &n); }
    update_summary();
}

fn tray_delete() {
    let n = nid();
    unsafe { Shell_NotifyIconW(NIM_DELETE, &n); }
}

fn tray_balloon(title: &str, text: &str, warning: bool) {
    let mut n = nid();
    n.uFlags = NIF_INFO;
    copy_w(&mut n.szInfoTitle, title);
    copy_w(&mut n.szInfo, text);
    n.dwInfoFlags = if warning { NIIF_WARNING } else { NIIF_INFO };
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &n); }
}

fn tray_menu() {
    let hs = h();
    let (active, pm, pv, wm, wv) = st(|s| {
        (s.cfg.expansion_active, s.cfg.raccourci_modificateurs, s.cfg.raccourci_touche, s.cfg.raccourci_fenetre_modificateurs, s.cfg.raccourci_fenetre_touche)
    });
    let auto = autostart_effective();
    let with_key = |label: &str, m: u32, v: u32| if v != 0 { format!("{}\t{}", label, format_hotkey(m, v)) } else { label.to_string() };
    unsafe {
        let m = CreatePopupMenu();
        let add = |id: u16, t: &str, flags: u32| {
            let w = wide(t);
            AppendMenuW(m, MF_STRING | flags, id as usize, w.as_ptr());
        };
        add(IDM_SHOW, &with_key("&Afficher Frappe Express", wm, wv), 0);
        add(IDM_PICKER, &with_key("&Choisir un texte…", pm, pv), 0);
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        add(IDM_TOGGLE, "&Expansion automatique", if active { MF_CHECKED } else { 0 });
        add(IDM_AUTOSTART, "&Démarrer avec Windows", if auto { MF_CHECKED } else { 0 });
        add(IDM_REHOOK, "&Réactiver la détection clavier", 0);
        add(IDM_LIVE_FIELD, "A&nalyse en direct du champ actif", if LIVE_ON.load(std::sync::atomic::Ordering::Relaxed) { MF_CHECKED } else { 0 });
        add(IDM_DIAG_FIELD, "Dia&gnostiquer le champ actif…", 0);
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        add(IDM_SETTINGS, "&Paramètres…", 0);
        add(IDM_HELP, "A&ide", 0);
        add(IDM_ABOUT, "À &propos", 0);
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        add(IDM_QUIT, "&Quitter", 0);
        SetMenuDefaultItem(m, IDM_SHOW as u32, 0);
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hs.main);
        TrackPopupMenu(m, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hs.main, std::ptr::null());
        PostMessageW(hs.main, WM_NULL, 0, 0);
        DestroyMenu(m);
    }
}

// ---------------------------------------------------------------- Insertion
/// Insère un élément :
/// - mot de passe : uniquement dans un champ « mot de passe » (texte masqué), sauf option contraire ;
///   toujours frappé (jamais collé), sans variables ni mise en forme ;
/// - avec image, mise en forme ou police propre : collage enrichi en un seul geste (l'application
///   garde ce qu'elle sait lire, à défaut le texte brut) ;
/// - texte simple : frappé, ou collé au-delà du seuil.
///
/// Renvoie false si rien n'a été inséré (mot de passe refusé).
fn insert_snippet(t: Snippet, backspaces: usize, seuil: usize, delay: u32) -> bool {
    if t.secret && !t.hors_champ_masque {
        let (field, report) = fieldcheck::focused_field();
        let name = st(|s| t.shown_abbr(&s.cfg.prefixe));
        util::log_line(&format!("Contrôle du champ pour « {} » : {}", name, report.summary()));
        if field != fieldcheck::Field::Masked {
            insert::erase_only(backspaces);
            password_refused(&t, field);
            return false;
        }
    }
    let enter = t.entree_finale;
    insert_body(t, backspaces, seuil, delay);
    if enter {
        insert::press_enter();
    }
    true
}

// ---------------------------------------------------------------- Analyse en direct du champ actif
/// Petite fenêtre toujours visible, qui ne prend jamais le focus : indique en continu si le champ
/// où se trouve le curseur est un champ « mot de passe » (insertion d'un mot de passe autorisée).
fn toggle_live_field() {
    if LIVE_ON.load(std::sync::atomic::Ordering::Relaxed) {
        stop_live_field();
    } else {
        start_live_field();
    }
}

fn start_live_field() {
    use std::sync::atomic::Ordering::Relaxed;
    unsafe {
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
        LIVE_DETAILS.store(false, std::sync::atomic::Ordering::Relaxed);
        let mut rc = RECT { left: 0, top: 0, right: sc(LIVE_W), bottom: sc(LIVE_H) };
        AdjustWindowRectEx(&mut rc, style, 0, ex);
        let (w, hh) = (rc.right - rc.left, rc.bottom - rc.top);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromPoint(POINT { x: 0, y: 0 }, 1 /* MONITOR_DEFAULTTOPRIMARY */), &mut mi);
        let wa = mi.rcWork;
        let hwnd = CreateWindowExW(
            ex,
            wide(LIVE_CLASS).as_ptr(),
            wide("Frappe Express — analyse du champ actif").as_ptr(),
            style,
            wa.right - w - sc(16),
            wa.bottom - hh - sc(16),
            w,
            hh,
            null_mut(),
            null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }
        *LIVE_REPORT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        LIVE_HWND.store(hwnd as isize, Relaxed);
        LIVE_ON.store(true, Relaxed);
        theme::apply_to_window(hwnd);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    // Analyse dans un thread : une application lente ne fige jamais l'interface
    let gen = LIVE_GEN.fetch_add(1, Relaxed).wrapping_add(1);
    std::thread::spawn(move || {
        while LIVE_ON.load(Relaxed) && LIVE_GEN.load(Relaxed) == gen {
            let (_, report) = fieldcheck::focused_field();
            if LIVE_GEN.load(Relaxed) != gen {
                break;
            }
            *LIVE_REPORT.lock().unwrap_or_else(|e| e.into_inner()) = Some(report);
            let hw = LIVE_HWND.load(Relaxed);
            if hw != 0 {
                unsafe {
                    PostMessageW(hw as HWND, WM_APP_LIVE, 0, 0);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(LIVE_PERIOD_MS));
        }
    });
    update_live_menu();
    update_status("Analyse en direct : cliquez dans un champ de n'importe quelle application pour voir si une valeur secrète y serait insérée.");
}

fn stop_live_field() {
    use std::sync::atomic::Ordering::Relaxed;
    LIVE_ON.store(false, Relaxed);
    LIVE_GEN.fetch_add(1, Relaxed);
    let hw = LIVE_HWND.swap(0, Relaxed);
    if hw != 0 {
        unsafe {
            DestroyWindow(hw as HWND);
        }
    }
    update_live_menu();
}

fn update_live_menu() {
    let m = h().menu_tools;
    if !m.is_null() {
        let on = LIVE_ON.load(std::sync::atomic::Ordering::Relaxed);
        unsafe {
            CheckMenuItem(m, IDM_LIVE_FIELD as u32, if on { MF_CHECKED } else { MF_UNCHECKED });
        }
    }
}

// Mise en page de la fenêtre d'analyse (pixels à 96 ppp)
const LIVE_W: i32 = 480;
const LIVE_H: i32 = 240;
const LIVE_DETAILS_H: i32 = 126;
static LIVE_DETAILS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

thread_local! {
    /// Polices de la fenêtre d'analyse : titre, texte, petit texte
    static LIVE_FONTS: Cell<Option<(HFONT, HFONT, HFONT)>> = const { Cell::new(None) };
}

fn live_fonts() -> (HFONT, HFONT, HFONT) {
    LIVE_FONTS.with(|c| {
        if let Some(f) = c.get() {
            return f;
        }
        let f = (make_font(12, 600, "Segoe UI Semibold"), make_font(10, 400, "Segoe UI"), make_font(9, 400, "Segoe UI"));
        c.set(Some(f));
        f
    })
}

/// Zone cliquable « Détails techniques » (coordonnées à 96 ppp).
fn live_link_rect() -> RECT {
    RECT { left: LIVE_W - 230, top: LIVE_H - 30, right: LIVE_W - 14, bottom: LIVE_H - 8 }
}

/// Affiche ou masque les détails techniques (la fenêtre grandit vers le haut).
fn toggle_live_details() {
    use std::sync::atomic::Ordering::Relaxed;
    let on = !LIVE_DETAILS.load(Relaxed);
    LIVE_DETAILS.store(on, Relaxed);
    let hw = LIVE_HWND.load(Relaxed) as HWND;
    if hw.is_null() {
        return;
    }
    unsafe {
        let mut wr: RECT = std::mem::zeroed();
        GetWindowRect(hw, &mut wr);
        let delta = sc(LIVE_DETAILS_H) * if on { 1 } else { -1 };
        SetWindowPos(hw, null_mut(), wr.left, wr.top - delta, wr.right - wr.left, wr.bottom - wr.top + delta, SWP_NOZORDER | SWP_NOACTIVATE);
        InvalidateRect(hw, std::ptr::null(), 0);
    }
}

/// Icône ronde : coche (autorisé), croix (refusé) ou point d'interrogation (indéterminé).
unsafe fn live_icon(hdc: HDC, cx: i32, cy: i32, r: i32, color: u32, field: fieldcheck::Field, font: HFONT) {
    let br = CreateSolidBrush(color);
    let pen = CreatePen(0, 1, color);
    let ob = SelectObject(hdc, br as _);
    let op = SelectObject(hdc, pen as _);
    windows_sys::Win32::Graphics::Gdi::Ellipse(hdc, cx - r, cy - r, cx + r, cy + r);
    SelectObject(hdc, ob);
    SelectObject(hdc, op);
    DeleteObject(br as _);
    DeleteObject(pen as _);
    let w = sc(3).max(2);
    let pen = CreatePen(0, w, WHITE);
    let op = SelectObject(hdc, pen as _);
    let k = r * 45 / 100;
    match field {
        fieldcheck::Field::Masked => {
            windows_sys::Win32::Graphics::Gdi::MoveToEx(hdc, cx - k, cy, null_mut());
            windows_sys::Win32::Graphics::Gdi::LineTo(hdc, cx - k / 3, cy + k * 2 / 3);
            windows_sys::Win32::Graphics::Gdi::LineTo(hdc, cx + k, cy - k * 2 / 3);
        }
        fieldcheck::Field::Visible => {
            windows_sys::Win32::Graphics::Gdi::MoveToEx(hdc, cx - k * 3 / 4, cy - k * 3 / 4, null_mut());
            windows_sys::Win32::Graphics::Gdi::LineTo(hdc, cx + k * 3 / 4, cy + k * 3 / 4);
            windows_sys::Win32::Graphics::Gdi::MoveToEx(hdc, cx + k * 3 / 4, cy - k * 3 / 4, null_mut());
            windows_sys::Win32::Graphics::Gdi::LineTo(hdc, cx - k * 3 / 4, cy + k * 3 / 4);
        }
        fieldcheck::Field::Unknown => {
            let rr = RECT { left: cx - r, top: cy - r, right: cx + r, bottom: cy + r };
            theme::text(hdc, font, WHITE, "?", &rr, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
        }
    }
    SelectObject(hdc, op);
    DeleteObject(pen as _);
}

unsafe fn paint_live(hdc: HDC, rc: &RECT) {
    let p = pal();
    let (f_title, f_text, f_small) = live_fonts();
    theme::fill(hdc, rc, p.bg);
    let details = LIVE_DETAILS.load(std::sync::atomic::Ordering::Relaxed);
    // Contenu principal en bas de la fenêtre : les détails s'ajoutent au-dessus du pied de page
    let base = if details { sc(LIVE_DETAILS_H) } else { 0 };
    let report = LIVE_REPORT.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let Some(r) = report else {
        let tr = RECT { left: sc(20), top: 0, right: rc.right - sc(20), bottom: rc.bottom };
        theme::text(hdc, f_text, p.muted, "Analyse en cours… cliquez dans un champ de n'importe quelle application.", &tr, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        return;
    };
    let (color, tint) = match (r.field, p.dark) {
        (fieldcheck::Field::Masked, false) => (GREEN, 0x00E9F5E8),
        (fieldcheck::Field::Masked, true) => (0x0050A050, 0x00233C1E),
        (fieldcheck::Field::Visible, false) => (0x002F2FC6, 0x00EEEBFD),
        (fieldcheck::Field::Visible, true) => (0x006E6EF0, 0x00281E46),
        (fieldcheck::Field::Unknown, false) => (ORANGE, 0x00E0F3FF),
        (fieldcheck::Field::Unknown, true) => (0x0040A0F0, 0x00143246),
    };
    let (title, explain, tip) = fieldcheck::friendly_advice(&r);
    let right = rc.right - sc(18);
    // En-tête teinté : pastille, phrase principale, explication
    let head = RECT { left: 0, top: 0, right: rc.right, bottom: sc(92) };
    theme::fill(hdc, &head, tint);
    theme::fill(hdc, &RECT { left: 0, top: 0, right: sc(5), bottom: head.bottom }, color);
    live_icon(hdc, sc(40), sc(40), sc(20), color, r.field, f_title);
    theme::text(hdc, f_title, p.text, title, &RECT { left: sc(74), top: sc(12), right, bottom: sc(36) }, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    theme::text(hdc, f_text, p.text, explain, &RECT { left: sc(74), top: sc(38), right, bottom: sc(88) }, DT_LEFT | DT_WORDBREAK | 0x0004_0000 /* DT_WORD_ELLIPSIS */);
    // Où se trouve le curseur
    let rows = [("Application", fieldcheck::friendly_app(&r.exe)), ("Champ", fieldcheck::friendly_field(&r).to_string())];
    for (i, (label, value)) in rows.iter().enumerate() {
        let top = sc(102 + i as i32 * 24);
        theme::text(hdc, f_text, p.muted, label, &RECT { left: sc(20), top, right: sc(118), bottom: top + sc(22) }, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
        theme::text(hdc, f_text, p.text, value, &RECT { left: sc(118), top, right, bottom: top + sc(22) }, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }
    // Conseil
    let tip_r = RECT { left: sc(20), top: sc(156), right, bottom: sc(204) };
    theme::fill(hdc, &RECT { left: sc(20), top: sc(158), right: sc(23), bottom: sc(200) }, p.accent);
    theme::text(hdc, f_small, p.muted, tip, &RECT { left: tip_r.left + sc(10), ..tip_r }, DT_LEFT | DT_WORDBREAK | 0x0004_0000);
    // Détails techniques (repliables)
    if details {
        let top0 = sc(212);
        theme::hline(hdc, sc(20), right, top0 - sc(4), p.border);
        let yn = |b: bool| if b { "oui" } else { "non" };
        let uia = match &r.uia {
            Some(u) => format!(
                "UI Automation : IsPassword {} · {} · « {} »{}",
                yn(u.is_password),
                fieldcheck::control_type_name(u.control_type),
                u.class,
                if u.framework.is_empty() { String::new() } else { format!(" · {}", u.framework) }
            ),
            None if r.method.starts_with("Win32") => "UI Automation : non consultée (champ Windows classique)".into(),
            None => "UI Automation : pas de réponse".into(),
        };
        let lines = [
            format!("Programme : {}", if r.exe.is_empty() { "?" } else { &r.exe }),
            format!("Classe du champ : « {} » · ES_PASSWORD {} · masquage {}", r.focus_class, yn(r.es_password), yn(r.password_char)),
            uia,
            if r.deep.is_empty() { "Recherche approfondie : non nécessaire".into() } else { format!("Recherche approfondie : {}", r.deep.join(" · ")) },
            format!("Méthode : {} · {} essai(s) · {} ms", r.method, r.attempts, r.millis),
        ];
        for (i, l) in lines.iter().enumerate() {
            let top = top0 + sc(i as i32 * 22);
            theme::text(hdc, f_small, p.muted, l, &RECT { left: sc(20), top, right, bottom: top + sc(20) }, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }
    }
    // Pied de page : mise à jour continue et lien vers les détails
    let fy = base + sc(LIVE_H - 30);
    theme::hline(hdc, sc(20), right, fy - sc(4), p.border);
    theme::text(hdc, f_small, p.muted, "Mise à jour en continu", &RECT { left: sc(20), top: fy, right: sc(240), bottom: fy + sc(22) }, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
    let link = live_link_rect();
    let lr = RECT { left: sc(link.left), top: base + sc(link.top), right: sc(link.right), bottom: base + sc(link.bottom) };
    theme::text(hdc, f_small, p.accent, if details { "Masquer les détails techniques" } else { "Afficher les détails techniques" }, &lr, DT_RIGHT | DT_SINGLELINE | DT_VCENTER);
}

/// Le point (coordonnées client) est-il sur le lien « Détails techniques » ?
fn live_on_link(x: i32, y: i32) -> bool {
    let base = if LIVE_DETAILS.load(std::sync::atomic::Ordering::Relaxed) { sc(LIVE_DETAILS_H) } else { 0 };
    let l = live_link_rect();
    x >= sc(l.left) && x <= sc(l.right) && y >= base + sc(l.top) && y <= base + sc(l.bottom)
}

unsafe extern "system" fn live_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            theme::buffered_paint(hwnd, |hdc, rc| paint_live(hdc, rc));
            0
        }
        WM_ERASEBKGND => 1,
        WM_APP_LIVE => {
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }
        WM_MOUSEACTIVATE => 3, // MA_NOACTIVATE : un clic n'enlève pas le focus au champ analysé
        WM_LBUTTONUP => {
            let (x, y) = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
            if live_on_link(x, y) {
                toggle_live_details();
            }
            0
        }
        WM_SETCURSOR => {
            let mut pt = POINT { x: 0, y: 0 };
            windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt);
            windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut pt);
            if (lp & 0xFFFF) as u32 == HTCLIENT && live_on_link(pt.x, pt.y) {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_CLOSE => {
            stop_live_field();
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// « Diagnostiquer le champ actif » : laisse quelques secondes pour cliquer dans le champ à
/// tester, puis affiche ce que Windows en dit (et la décision qui serait prise pour un mot de passe).
fn start_field_diagnostic() {
    let hs = h();
    unsafe {
        SetTimer(hs.main, TIMER_DIAG, DIAG_DELAY_S * 1000, None);
    }
    let msg = format!(
        "Cliquez dans le champ à tester (navigateur, application…) : analyse dans {} secondes.",
        DIAG_DELAY_S
    );
    update_status(&msg);
    tray_balloon("Diagnostic du champ actif", &msg, false);
}

fn finish_field_diagnostic() {
    let (field, r) = fieldcheck::focused_field();
    util::log_line(&format!("Diagnostic du champ actif : {}", r.summary()));
    let uia = match &r.uia {
        Some(u) => format!(
            "UI Automation : IsPassword = {}\n   type « {} », classe « {} », cadre « {} »",
            if u.is_password { "oui" } else { "non" },
            fieldcheck::control_type_name(u.control_type),
            u.class,
            u.framework
        ),
        None => "UI Automation : pas de réponse".into(),
    };
    let decision = if field == fieldcheck::Field::Masked {
        "Une valeur secrète SERAIT insérée dans ce champ."
    } else {
        "Une valeur secrète ne serait PAS insérée dans ce champ (sauf si elle est créée avec « Utilisable aussi hors d'un champ mot de passe »)."
    };
    let text = format!(
        "Résultat : {}\n{}\n\n\
         Application : {}\n\
         Fenêtre ayant le focus : classe « {} »\n\
         Win32 : style ES_PASSWORD = {}, caractère de masquage = {}\n\
         {}\n\
         Recherche approfondie : {}\n\
         Méthode : {} — {} essai(s), {} ms\n\n\
         Ce résumé est aussi enregistré dans le journal (Fichier › Ouvrir le dossier de configuration).",
        fieldcheck::verdict_text(field),
        decision,
        if r.exe.is_empty() { "?" } else { &r.exe },
        r.focus_class,
        if r.es_password { "oui" } else { "non" },
        if r.password_char { "oui" } else { "non" },
        uia,
        if r.deep.is_empty() { "non nécessaire".to_string() } else { format!("\n   {}", r.deep.join("\n   ")) },
        r.method,
        r.attempts,
        r.millis
    );
    update_status(&format!("Diagnostic : {}.", fieldcheck::verdict_text(field)));
    unsafe {
        let t = wide(&text);
        let c = wide("Frappe Express — diagnostic du champ actif");
        MessageBoxW(null_mut(), t.as_ptr(), c.as_ptr(), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST);
    }
}

/// Mot de passe refusé : l'abréviation tapée est effacée et l'utilisateur est prévenu.
fn password_refused(t: &Snippet, field: fieldcheck::Field) {
    let name = st(|s| t.shown_abbr(&s.cfg.prefixe));
    let why = match field {
        fieldcheck::Field::Unknown => "la nature du champ actif n'a pas pu être vérifiée",
        _ => "le champ actif l'afficherait en clair",
    };
    util::log_line(&format!("Valeur secrète « {} » non insérée : {}.", name, why));
    update_status(&format!("Valeur secrète « {} » non insérée : {}.", name, why));
    tray_balloon(
        "Valeur secrète non insérée",
        &format!("« {} » ne s'insère que dans un champ « mot de passe » (texte masqué) : {}.", name, why),
        true,
    );
}

fn insert_body(t: Snippet, backspaces: usize, seuil: usize, delay: u32) {
    if t.secret {
        insert::insert(h().main, &t.texte, backspaces, 0, delay);
        return;
    }
    if t.has_image() || t.is_formatted() {
        let font = st(|s| t.font(&s.cfg.paste_font()));
        let spans = crate::rich::map_text(&t.spans(), insert::resolve_variables);
        insert::insert_rich(h().main, &spans, t.image.as_ref(), t.image_avant, &font, backspaces, delay);
        return;
    }
    let text = insert::resolve_variables(&t.texte);
    insert::insert(h().main, &text, backspaces, seuil, delay);
}

/// Abréviation détectée par le crochet clavier (index et génération de la liste des déclencheurs).
fn on_expand(idx: usize, backspaces: usize, gen: u16) {
    let Some(idx) = resolve_expand(idx, gen) else {
        util::log_line("Abréviation ignorée : la liste des textes a changé pendant la frappe.");
        return;
    };
    let data = st(|s| s.cfg.textes.get(idx).map(|t| (t.clone(), s.cfg.seuil_collage, s.cfg.delai_collage_ms)));
    if let Some((t, seuil, delay)) = data {
        if insert_snippet(t, backspaces, seuil, delay) {
            count_use(idx);
        }
    }
}

// ---------------------------------------------------------------- Mini-fenêtre « Choisir un texte »
fn show_popup() {
    let hs = h();
    unsafe {
        if IsWindowVisible(hs.popup) != 0 {
            SetForegroundWindow(hs.popup);
            return;
        }
        let target = GetForegroundWindow();
        st(|s| s.popup_target = target as isize);

        // Position : sous le curseur texte si l'application l'expose, sinon près de la souris
        let mut pt = POINT { x: 0, y: 0 };
        let mut found = false;
        if !target.is_null() {
            let tid = GetWindowThreadProcessId(target, null_mut());
            let mut gti: GUITHREADINFO = std::mem::zeroed();
            gti.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            if GetGUIThreadInfo(tid, &mut gti) != 0 && !gti.hwndCaret.is_null() {
                pt = POINT { x: gti.rcCaret.left, y: gti.rcCaret.bottom + 4 };
                ClientToScreen(gti.hwndCaret, &mut pt);
                found = true;
            }
        }
        if !found {
            GetCursorPos(&mut pt);
            pt.y += 12;
        }
        let (w, hh) = (sc(480), sc(352));
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let wa = mi.rcWork;
        let x = pt.x.clamp(wa.left, (wa.right - w).max(wa.left));
        let mut y = pt.y;
        if y + hh > wa.bottom {
            y = (pt.y - hh - sc(24)).max(wa.top);
        }
        set_text(hs.p_edit, "");
        popup_filter();
        SetWindowPos(hs.popup, HWND_TOPMOST, x, y, w, hh, SWP_SHOWWINDOW);
        // Prise de focus fiable : on rattache temporairement notre file d'entrée à celle
        // de l'application active, sinon Windows peut refuser le passage au premier plan.
        let my_tid = windows_sys::Win32::System::Threading::GetCurrentThreadId();
        let fg_tid = if target.is_null() { 0 } else { GetWindowThreadProcessId(target, null_mut()) };
        let attached = fg_tid != 0 && fg_tid != my_tid && windows_sys::Win32::System::Threading::AttachThreadInput(my_tid, fg_tid, 1) != 0;
        SetForegroundWindow(hs.popup);
        BringWindowToTop(hs.popup);
        SetFocus(hs.p_edit);
        if attached {
            windows_sys::Win32::System::Threading::AttachThreadInput(my_tid, fg_tid, 0);
        }
    }
}

fn popup_filter() {
    let hs = h();
    let q = get_text(hs.p_edit).to_lowercase();
    let items: Vec<(usize, String)> = st(|s| {
        let mut v: Vec<(u8, std::cmp::Reverse<u32>, usize, String)> = s
            .cfg
            .textes
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                // Abréviation masquée : jamais utilisée pour la recherche (elle ne doit rien révéler)
                let a = if t.abbr_hidden() { String::new() } else { t.abreviation.to_lowercase() };
                let rank = if q.is_empty() || (!a.is_empty() && a.starts_with(&q)) {
                    0
                } else if (!a.is_empty() && a.contains(&q)) || t.libelle.to_lowercase().contains(&q) {
                    1
                } else if !t.secret && t.texte.to_lowercase().contains(&q) {
                    2
                } else {
                    return None;
                };
                Some((rank, std::cmp::Reverse(t.utilisations), i, format!("{}\t{}", t.shown_abbr(&s.cfg.prefixe), display_label(t, 50))))
            })
            .collect();
        // Les plus utilisés d'abord (à pertinence égale), puis ordre alphabétique
        v.sort_by_key(|e| (e.0, e.1, e.2));
        let v: Vec<(u8, usize, String)> = v.into_iter().map(|e| (e.0, e.2, e.3)).collect();
        s.popup_items = v.iter().map(|e| e.1).collect();
        v.into_iter().map(|e| (e.1, e.2)).collect()
    });
    send(hs.p_list, LB_RESETCONTENT, 0, 0);
    for (_, label) in &items {
        let w = wide(label);
        send(hs.p_list, LB_ADDSTRING, 0, w.as_ptr() as isize);
    }
    if items.is_empty() {
        set_text(hs.p_preview, "Aucun texte ne correspond à la recherche.");
    } else {
        send(hs.p_list, LB_SETCURSEL, 0, 0);
        popup_preview();
    }
}

fn popup_preview() {
    let hs = h();
    let sel = send(hs.p_list, LB_GETCURSEL, 0, 0);
    let (text, secret, img, formatted) = st(|s| {
        if sel < 0 {
            return (String::new(), false, None, false);
        }
        s.popup_items
            .get(sel as usize)
            .and_then(|&i| s.cfg.textes.get(i))
            .map(|t| {
                let img = t.image.as_ref().filter(|_| !t.secret).map(|i| (i.largeur, i.hauteur, t.image_avant));
                (if t.secret { String::new() } else { t.texte.clone() }, t.secret, img, t.is_formatted())
            })
            .unwrap_or_default()
    });
    let enter = sel >= 0
        && st(|s| s.popup_items.get(sel as usize).and_then(|&i| s.cfg.textes.get(i)).map(|t| t.entree_finale).unwrap_or(false));
    let enter_note = if enter { "\r\n[Puis touche Entrée]" } else { "" };
    if secret {
        let anywhere = sel >= 0
            && st(|s| s.popup_items.get(sel as usize).and_then(|&i| s.cfg.textes.get(i)).map(|t| t.hors_champ_masque).unwrap_or(false));
        let where_ = if anywhere { "" } else { " Uniquement dans un champ « mot de passe » (masqué)." };
        set_text(hs.p_preview, &format!("{}\r\nValeur secrète : insérée par frappe, sans jamais être affichée.{}{}", MASK, where_, enter_note));
        return;
    }
    let mut p: String = text.chars().take(220).collect();
    if text.chars().count() > 220 {
        p.push('…');
    }
    if let Some((w, hh, before)) = img {
        let note = format!("[Image {} × {} px, {} le texte]", w, hh, if before { "avant" } else { "après" });
        p = if p.is_empty() { note } else if before { format!("{}\n{}", note, p) } else { format!("{}\n{}", p, note) };
    }
    if enter {
        p.push_str("\n[Puis touche Entrée]");
    }
    if formatted {
        let font = sel >= 0
            && st(|s| s.popup_items.get(sel as usize).and_then(|&i| s.cfg.textes.get(i)).map(|t| t.police.is_some()).unwrap_or(false));
        let what = if font { "Police propre / mise en forme" } else { "Mis en forme" };
        p = format!("[{} : conservée si l'application l'accepte]\n{}", what, p);
    }
    set_text(hs.p_preview, &p.replace('\n', "\r\n"));
}

fn popup_move(delta: i32) {
    let hs = h();
    let count = send(hs.p_list, LB_GETCOUNT, 0, 0) as i32;
    if count <= 0 {
        return;
    }
    let cur = send(hs.p_list, LB_GETCURSEL, 0, 0) as i32;
    let next = (cur.max(0) + delta).clamp(0, count - 1);
    send(hs.p_list, LB_SETCURSEL, next as usize, 0);
    popup_preview();
}

fn popup_cancel() {
    let hs = h();
    let target = st(|s| s.popup_target) as HWND;
    unsafe {
        ShowWindow(hs.popup, SW_HIDE);
        if !target.is_null() && IsWindow(target) != 0 {
            SetForegroundWindow(target);
        }
    }
}

fn popup_insert() {
    let hs = h();
    let sel = send(hs.p_list, LB_GETCURSEL, 0, 0);
    let data = st(|s| {
        if sel < 0 {
            return None;
        }
        let i = *s.popup_items.get(sel as usize)?;
        let t = s.cfg.textes.get(i)?;
        Some((i, t.clone(), s.cfg.seuil_collage, s.cfg.delai_collage_ms, s.popup_target))
    });
    let Some((idx, snip, seuil, delay, target)) = data else { return };
    let target = target as HWND;
    unsafe {
        ShowWindow(hs.popup, SW_HIDE);
        if target.is_null() || IsWindow(target) == 0 {
            util::warn(hs.main, "La fenêtre d'origine n'existe plus : le texte n'a pas été inséré.");
            return;
        }
        SetForegroundWindow(target);
        for _ in 0..50 {
            if GetForegroundWindow() == target {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
    if insert_snippet(snip, 0, seuil, delay) {
        count_use(idx);
    }
}

unsafe extern "system" fn popup_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let (m, v) = try_st(|s| (s.cfg.raccourci_modificateurs, s.cfg.raccourci_touche)).unwrap_or((0, 0));
            let hs = h();
            theme::buffered_paint(hwnd, |hdc, rc| {
                theme::fill(hdc, rc, pal().bg);
                paint_banner(hdc, rc.right, 36, (hs.font_title, hs.font_bold, hs.font), "Choisir un texte à insérer", "", &format_hotkey(m, v), 0);
            });
            0
        }
        WM_ERASEBKGND => {
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            theme::fill(wp as HDC, &rc, pal().bg);
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => ctl_color(wp as HDC, lp as HWND, msg),
        WM_COMMAND => {
            let id = loword(wp);
            let code = hiword(wp) as u32;
            if id == IDC_P_EDIT && code == EN_CHANGE {
                popup_filter();
            } else if id == IDC_P_LIST && code == LBN_SELCHANGE {
                popup_preview();
            } else if id == IDC_P_LIST && code == LBN_DBLCLK {
                popup_insert();
            }
            0
        }
        WM_ACTIVATE => {
            if loword(wp) == 0 {
                ShowWindow(hwnd, SW_HIDE); // perte du focus : on referme
            } else {
                SetFocus(h().p_edit);
            }
            0
        }
        WM_CLOSE => {
            popup_cancel();
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ---------------------------------------------------------------- Aide, À propos, import/export
pub fn open_help() {
    help::show();
}

fn about() {
    util::info(
        h().main,
        &format!(
            "Frappe Express — L'efficacité au bout des doigts\nVersion {}  (compilée le {})\n\n\
             Insertion de textes prédéfinis au curseur, dans toutes les applications :\n\
             par abréviation ou par la mini-fenêtre.\n\n\
             Vos textes sont chiffrés (AES-256-GCM) avec une clé propre à votre compte Windows :\n{}\n\n\
             Fichier : {}\n\n\
             © Nov. 2026 S.BAILLEUL  -  Distribué sous licence GNU GPL v3 ou ultérieure  -  AI Claude Opus 5.5",
            APP_VERSION,
            BUILD_DATE,
            crate::crypto::current_account_name(),
            config::config_path().display()
        ),
    );
}

fn file_dialog(save: bool) -> Option<String> {
    let hs = h();
    let mut buf = [0u16; 1024];
    if save {
        let d = wide("FrappeExpress_textes.fxe");
        buf[..d.len()].copy_from_slice(&d);
    }
    let filter_s = if save {
        "Textes Frappe Express chiffrés (*.fxe)\0*.fxe\0\0"
    } else {
        "Textes Frappe Express (*.fxe;*.json)\0*.fxe;*.json\0Tous les fichiers (*.*)\0*.*\0\0"
    };
    let filter: Vec<u16> = filter_s.encode_utf16().collect();
    let title = wide(if save { "Exporter les textes" } else { "Importer des textes" });
    let ext = wide("fxe");
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hs.main;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.lpstrDefExt = ext.as_ptr();
    ofn.Flags = OFN_PATHMUSTEXIST | if save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST };
    let ok = unsafe { if save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) } };
    if ok != 0 { Some(util::from_wide(&buf)) } else { None }
}

fn import_snippets() {
    if !confirm_discard() {
        return;
    }
    let Some(path) = file_dialog(false) else { return };
    let hs = h();
    match config::import_from(&path) {
        Ok(list) => {
            let n = list.len();
            let secrets = list.iter().filter(|s| s.secret).count();
            let extra = if secrets > 0 { format!(" (dont {} valeur(s) secrète(s))", secrets) } else { String::new() };
            if !util::ask_yes_no(
                hs.main,
                &format!("{} texte(s) trouvé(s){}.\n\nLes textes de même abréviation seront remplacés. Continuer ?", n, extra),
            ) {
                return;
            }
            let (res, a, r) = st(|s| {
                let (a, r) = config::merge(&mut s.cfg, list);
                s.current = None;
                (config::save(&s.cfg), a, r)
            });
            sync_engine();
            refresh_list(None);
            load_editor(None);
            match res {
                Ok(()) => util::info(hs.main, &format!("Import terminé : {} ajouté(s), {} remplacé(s).", a, r)),
                Err(e) => util::error(hs.main, &format!("Import effectué mais enregistrement impossible :\n{}", e)),
            }
        }
        Err(e) => util::error(hs.main, &format!("Import impossible : {}.", e)),
    }
}

fn export_snippets() {
    let hs = h();
    let account = crate::crypto::current_account_name();
    let personal_txt = format!(
        "Export personnel (transfert vers un autre poste)\nLisible uniquement par votre compte Windows ({}), sur n'importe quel PC. Valeurs secrètes incluses si vous le souhaitez.",
        account
    );
    let choice = util::choose(
        hs.main,
        "Quel type d'export ?",
        "Dans les deux cas, le fichier est chiffré (AES-256-GCM).",
        &[
            (1001, &personal_txt),
            (1002, "Export partageable (bibliothèque pour des collègues)\nLisible par tout utilisateur de Frappe Express. Les valeurs secrètes ne sont jamais incluses."),
        ],
    );
    let personal = match choice {
        Some(1001) => true,
        Some(1002) => false,
        _ => return,
    };
    let has_secret = st(|s| s.cfg.textes.iter().any(|t| t.secret));
    let include_secrets = if personal && has_secret {
        match util::ask_yes_no_cancel(
            hs.main,
            "Inclure les valeurs secrètes dans l'export personnel ?\n\n\
             Elles resteront non consultables et seulement utilisables, après import par votre compte Windows.",
        ) {
            6 => true,
            7 => false,
            _ => return,
        }
    } else {
        false
    };
    let Some(path) = file_dialog(true) else { return };
    // Export personnel : vos compteurs vous suivent ; export partageable : compteurs remis à zéro
    let list: Vec<Snippet> = st(|s| {
        s.cfg
            .textes
            .iter()
            .filter(|t| include_secrets || !t.secret)
            .cloned()
            .map(|mut t| {
                if !personal {
                    t.utilisations = 0;
                }
                t
            })
            .collect()
    });
    match config::export_to(&path, &list, personal) {
        Ok(()) => update_status(&format!(
            "{} texte(s) exporté(s) — {}.",
            list.len(),
            if personal { "export personnel, lisible par votre compte uniquement" } else { "export partageable" }
        )),
        Err(e) => util::error(hs.main, &format!("Export impossible :\n{}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chien_de_garde() {
        assert_eq!(watchdog_step(10, 10, 5, 5), Watch::Rebase); // tout va bien
        assert_eq!(watchdog_step(5, 5, 5, 5), Watch::Keep); // personne ne tape
        assert_eq!(watchdog_step(7, 5, 5, 5), Watch::Keep); // 2 frappes : trop peu pour conclure
        assert_eq!(watchdog_step(8, 5, 5, 5), Watch::Reinstall); // 3 frappes ignorées par le crochet
        assert_eq!(watchdog_step(2, 5, u32::MAX, 5), Watch::Reinstall); // débordement du compteur
    }
}

#[cfg(test)]
mod ui_layout_tests {
    use super::*;

    #[test]
    fn nom_du_prefixe() {
        assert_eq!(prefix_name(";"), "point-virgule");
        assert_eq!(prefix_name(",,"), "2 × virgule");
        assert_eq!(prefix_name("//"), "2 × barre oblique");
        assert_eq!(prefix_name(";:"), "point-virgule + deux-points");
        assert_eq!(prefix_name("x"), "lettre « x »");
        assert_eq!(prefix_name(""), "");
        assert_eq!(tile_width(1), 36);
        assert!(tile_width(5) > tile_width(1));
        assert_eq!(tile_width(9), tile_width(5));
        assert_eq!(mix(0x00FF0000, 0x00000000, 50), 0x007F0000);
    }

    #[test]
    fn cycle_des_tris() {
        // Abréviation (ou N°) : A-Z <-> Z-A
        assert_eq!(next_sort(0, 1), 1);
        assert_eq!(next_sort(1, 1), 0);
        assert_eq!(next_sort(1, 0), 0);
        // Libellé : A-Z puis Z-A, depuis n'importe quel autre tri
        assert_eq!(next_sort(0, 2), 2);
        assert_eq!(next_sort(2, 2), 3);
        assert_eq!(next_sort(3, 2), 2);
        assert_eq!(next_sort(4, 2), 2);
        // Usages : bascule
        assert_eq!(next_sort(2, 3), 4);
        assert_eq!(next_sort(4, 3), 0);
        for t in 0..=4 {
            assert!(!sort_label(t).is_empty());
        }
    }

    #[test]
    fn zone_de_saisie_sans_cumul() {
        let client = RECT { left: 0, top: 0, right: 400, bottom: 200 };
        let (base, none) = editor_layout(client, None, true, 4, 6, 24);
        assert_eq!(none, (0, 0));
        assert_eq!((base.left, base.top, base.right, base.bottom), (4, 2, 396, 198));
        // Image avant : le texte commence sous l'image ; appels répétés = même résultat (pas de cumul)
        let a = editor_layout(client, Some((172, 74)), true, 4, 6, 24);
        let b = editor_layout(client, Some((172, 74)), true, 4, 6, 24);
        assert_eq!((a.0.top, a.1), (2 + 74 + 6, (172, 74)));
        assert_eq!((a.0.top, a.0.bottom), (b.0.top, b.0.bottom));
        // Image après : la zone de saisie se termine au-dessus de la bande réservée
        let c = editor_layout(client, Some((172, 74)), false, 4, 6, 24);
        assert_eq!((c.0.top, c.0.bottom), (2, 198 - 74 - 6));
        // Grande image : réduite à 45 % de la hauteur
        let d = editor_layout(client, Some((800, 400)), true, 4, 6, 24);
        assert!(d.1 .1 <= 196 * 45 / 100);
        // Zone trop petite : aucun aperçu, zone de saisie entière
        let tiny = RECT { left: 0, top: 0, right: 400, bottom: 40 };
        assert_eq!(editor_layout(tiny, Some((172, 74)), true, 4, 6, 24).1, (0, 0));
    }

    #[test]
    fn apercu_image_ajuste() {
        assert_eq!(fit_image(200, 100, 400, 300), (200, 100)); // jamais agrandie
        assert_eq!(fit_image(800, 400, 400, 300), (400, 200)); // limitée en largeur
        assert_eq!(fit_image(300, 600, 400, 150), (75, 150)); // limitée en hauteur
        assert_eq!(fit_image(0, 10, 100, 100), (0, 0));
    }

    #[test]
    fn largeurs_des_cadres() {
        for cw in [MIN_CW, DEF_CW, 1400, 2500] {
            let (l, r) = split_widths(cw);
            assert!(l >= LEFT_MIN && r >= RIGHT_MIN, "{} -> {} {}", cw, l, r);
            assert_eq!(l + r, (cw - 30).max(LEFT_MIN + RIGHT_MIN));
        }
        // Trop étroit : tailles minimales
        assert_eq!(split_widths(400), (LEFT_MIN, RIGHT_MIN));
    }

    #[test]
    fn hauteur_minimale_coherente() {
        const { assert!(DEF_CH >= MIN_CH) };
        assert_eq!(MIN_CH, BANNER + 8 + DETAIL_H + 8 + STATUS_H);
    }
}

#[cfg(test)]
mod layout_tests {
    // Tailles attendues par RichEdit (richedit.h, pshpack4) en 64 bits
    #[test]
    fn tailles_structures_richedit() {
        assert_eq!(std::mem::size_of::<super::CharFormat2>(), 116);
        assert_eq!(std::mem::size_of::<super::ParaFormat2>(), 188);
        assert_eq!(std::mem::size_of::<super::EditStream>(), 20);
        assert_eq!(std::mem::size_of::<super::GetTextEx>(), 28);
    }
}
