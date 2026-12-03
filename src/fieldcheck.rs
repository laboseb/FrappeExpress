// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Version 2.0 : un mot de passe n'est inséré que dans un champ « mot de passe » (texte masqué).
//!
//! Le champ qui a le focus clavier dans l'application active est examiné de deux façons :
//! 1. Win32 : zone d'édition classique (classe « Edit », « RichEdit », « WindowsForms…EDIT »,
//!    « TEdit »…) portant le style ES_PASSWORD ou un caractère de masquage (EM_GETPASSWORDCHAR).
//!    Réponse immédiate et sûre.
//! 2. UI Automation : propriété « IsPassword » de l'élément ayant le focus (navigateurs Chrome,
//!    Edge, Firefox, applications Electron, WPF, UWP, Java avec passerelle d'accessibilité…).
//!
//! 2.0.1 : les navigateurs à moteur Chromium (Chrome, Edge, Teams, applications Electron) ne
//! construisent leur arbre d'accessibilité qu'à la demande, et le désactivent après un temps
//! d'inactivité : la première interrogation peut donc ne renvoyer que la page (et non le champ).
//! L'interrogation est alors répétée quelques fois (jusqu'à environ 0,8 s) avant de conclure.
//!
//! Principe de sécurité : en cas de doute (pas de réponse, délai dépassé, erreur), le champ est
//! considéré comme visible et le mot de passe n'est pas inséré. Chaque contrôle est décrit dans
//! le journal (jamais la valeur du mot de passe) ; le menu « Diagnostiquer le champ actif »
//! affiche la même description à la demande.
//!
//! UI Automation est appelée depuis un thread dédié (appartement COM multithread), avec un délai
//! maximal : une application figée ne peut donc pas bloquer Frappe Express.

use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{CloseHandle, SysFreeString, HWND};
use windows_sys::Win32::System::Com::{CoCreateInstance, CoInitializeEx};
use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetAncestor, GetClassNameW, GetForegroundWindow, GetGUIThreadInfo, GetWindowLongW,
    GetWindowThreadProcessId, SendMessageTimeoutW, GA_ROOT, GUITHREADINFO, GWL_STYLE, OBJID_CLIENT,
    STATE_SYSTEM_PROTECTED, WS_POPUP,
};
use windows_sys::Win32::UI::Accessibility::AccessibleObjectFromWindow;

/// Résultat de l'examen du champ actif.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// Champ « mot de passe » : texte masqué à l'écran.
    Masked,
    /// Champ ordinaire : le texte inséré serait visible.
    Visible,
    /// Impossible de déterminer la nature du champ (traité comme visible).
    Unknown,
}

/// Description de l'élément ayant le focus selon UI Automation.
#[derive(Clone, Debug, Default)]
pub struct UiaInfo {
    pub is_password: bool,
    pub class: String,
    pub control_type: i32,
    pub framework: String,
}

/// Tout ce qui a servi à la décision (pour le journal et le diagnostic).
#[derive(Clone, Debug)]
pub struct Report {
    pub field: Field,
    pub exe: String,
    pub focus_class: String,
    pub es_password: bool,
    pub password_char: bool,
    pub uia: Option<UiaInfo>,
    pub attempts: u32,
    pub millis: u128,
    /// Méthode ayant conclu
    pub method: &'static str,
    /// 2.2.2 : résultat de la recherche approfondie (MSAA, UI Automation dans la fenêtre),
    /// tentée quand l'interrogation simple ne désigne pas de champ de saisie.
    pub deep: Vec<String>,
}

impl Report {
    /// Résumé sur une ligne (journal).
    pub fn summary(&self) -> String {
        let uia = match &self.uia {
            Some(u) => format!(
                "UIA IsPassword={} type={} classe=« {} » cadre=« {} »",
                u.is_password,
                control_type_name(u.control_type),
                u.class,
                u.framework
            ),
            None => "UIA sans réponse".into(),
        };
        let deep = if self.deep.is_empty() { String::new() } else { format!(" ; approfondi : {}", self.deep.join(" | ")) };
        format!(
            "{} — application {} ; focus classe « {} » (ES_PASSWORD={}, masquage={}) ; {}{} ; {} essai(s), {} ms ; méthode : {}",
            verdict_text(self.field),
            if self.exe.is_empty() { "?" } else { &self.exe },
            self.focus_class,
            self.es_password,
            self.password_char,
            uia,
            deep,
            self.attempts,
            self.millis,
            self.method
        )
    }
}

/// Nom courant d'une application (pour un affichage compréhensible par tous).
pub fn friendly_app(exe: &str) -> String {
    let e = exe.to_ascii_lowercase();
    let name = match e.as_str() {
        "" => return "application inconnue".into(),
        "outlook.exe" => "Microsoft Outlook",
        "olk.exe" => "Outlook (nouvelle version)",
        "winword.exe" => "Microsoft Word",
        "excel.exe" => "Microsoft Excel",
        "powerpnt.exe" => "Microsoft PowerPoint",
        "onenote.exe" => "Microsoft OneNote",
        "msedge.exe" => "Microsoft Edge",
        "chrome.exe" => "Google Chrome",
        "firefox.exe" => "Mozilla Firefox",
        "brave.exe" => "Brave",
        "opera.exe" => "Opera",
        "vivaldi.exe" => "Vivaldi",
        "ms-teams.exe" | "teams.exe" => "Microsoft Teams",
        "notepad.exe" => "Bloc-notes",
        "wordpad.exe" => "WordPad",
        "explorer.exe" => "Explorateur Windows",
        "cmd.exe" => "Invite de commandes",
        "powershell.exe" | "pwsh.exe" => "PowerShell",
        "windowsterminal.exe" => "Terminal Windows",
        "conhost.exe" | "openconsole.exe" => "Console Windows",
        "mstsc.exe" => "Bureau à distance",
        "wfica32.exe" | "cdviewer.exe" | "selfservice.exe" => "Citrix",
        "putty.exe" => "PuTTY",
        "thunderbird.exe" => "Thunderbird",
        "soffice.bin" | "soffice.exe" => "LibreOffice",
        "acrord32.exe" | "acrobat.exe" => "Adobe Acrobat",
        "frappeexpress.exe" => "Frappe Express",
        _ => {
            let stem = if e.ends_with(".exe") { &exe[..exe.len() - 4] } else { exe };
            return stem.to_string();
        }
    };
    name.into()
}

/// Navigateur ou application à moteur web (Chromium, Firefox).
pub fn is_web_app(r: &Report) -> bool {
    r.uia.as_ref().map(|u| matches!(u.framework.as_str(), "Chrome" | "Gecko")).unwrap_or(false)
        || r.focus_class.starts_with("Chrome_") || r.focus_class.starts_with("Mozilla")
}

/// Nature du champ, en mots simples.
pub fn friendly_field(r: &Report) -> &'static str {
    if r.field == Field::Masked {
        return "champ de mot de passe (texte masqué)";
    }
    if r.method.starts_with("Win32") {
        return "zone de saisie de texte (texte visible)";
    }
    match &r.uia {
        Some(u) => match u.control_type {
            50004 => "zone de saisie de texte (texte visible)",
            50030 if is_web_app(r) => "page web, aucun champ de saisie sélectionné",
            50030 => "document ou page (texte visible)",
            50000 => "bouton (pas un champ de saisie)",
            50003 => "liste de choix (pas un champ de saisie)",
            50032 | 50033 if is_web_app(r) => "contenu de la fenêtre non décrit par l'application",
            50032 | 50033 => "fenêtre, aucun champ de saisie identifié",
            _ => "élément non identifié",
        },
        None => "élément non identifié (l'application ne répond pas)",
    }
}

/// Phrase principale, explication et conseil adaptés à la situation (sans jargon).
pub fn friendly_advice(r: &Report) -> (&'static str, &'static str, &'static str) {
    match r.field {
        Field::Masked => (
            "Vous pouvez insérer une valeur secrète ici",
            "Ce champ cache ce que vous tapez (points ou étoiles) : votre valeur secrète y sera insérée sans apparaître à l'écran.",
            "Tapez l'abréviation de votre valeur secrète, ou choisissez-la dans la mini-fenêtre.",
        ),
        Field::Visible if is_web_app(r) && r.uia.as_ref().map(|u| u.control_type != 50004).unwrap_or(true) => (
            "Pas de valeur secrète ici",
            "Le curseur n'est dans aucun champ de saisie de la page : rien ne serait inséré.",
            "Cliquez dans le champ « Mot de passe » de la page pour vérifier qu'il est bien reconnu.",
        ),
        Field::Visible => (
            "Pas de valeur secrète ici",
            "Ce champ affiche en clair ce que vous tapez. Pour votre sécurité, Frappe Express n'y insérera pas de valeur secrète.",
            "C'est normal pour un message, un document ou une recherche. Vos textes ordinaires, eux, s'insèrent ici sans problème.",
        ),
        Field::Unknown if is_web_app(r) => (
            "Impossible de vérifier ce champ",
            "Le navigateur ne décrit pas le contenu de cette fenêtre (panneau d'extension, fenêtre surgissante…) : Frappe Express ne peut pas confirmer que le champ cache ce que vous tapez.",
            "Si le champ est bien un mot de passe, le gestionnaire de mots de passe peut le remplir lui-même ; sinon, la case « Utilisable aussi hors d'un champ mot de passe » de la valeur secrète lève ce contrôle.",
        ),
        Field::Unknown => (
            "Impossible de vérifier ce champ",
            "Cette application n'indique pas si le champ cache ce que vous tapez. Par prudence, aucune valeur secrète n'y sera insérée.",
            "Console, bureau à distance, Citrix… : pour y saisir une valeur secrète, créez-la avec la case « Utilisable aussi hors d'un champ mot de passe ».",
        ),
    }
}

pub fn verdict_text(f: Field) -> &'static str {
    match f {
        Field::Masked => "champ mot de passe (masqué)",
        Field::Visible => "champ ordinaire (texte visible)",
        Field::Unknown => "nature du champ indéterminée",
    }
}

/// Nom lisible d'un type de contrôle UI Automation.
pub fn control_type_name(t: i32) -> String {
    match t {
        50000 => "bouton".into(),
        50003 => "liste déroulante".into(),
        50004 => "zone d'édition".into(),
        50020 => "texte".into(),
        50030 => "document".into(),
        50032 => "fenêtre".into(),
        50033 => "panneau".into(),
        50025 => "personnalisé".into(),
        0 => "?".into(),
        n => n.to_string(),
    }
}

const ES_PASSWORD: u32 = 0x0020;
const EM_GETPASSWORDCHAR: u32 = 0x00D2;
/// Délai maximal d'une interrogation UI Automation.
const UIA_TIMEOUT: Duration = Duration::from_millis(800);
/// Interrogations successives quand la réponse n'est pas « mot de passe » (arbre d'accessibilité
/// d'un navigateur en cours de construction) et attente entre deux.
const UIA_ATTEMPTS: u32 = 4;
const UIA_RETRY_WAIT: Duration = Duration::from_millis(150);
/// Plafond des interrogations simples, puis plafond global (recherche approfondie comprise).
const UIA_BUDGET: Duration = Duration::from_millis(1500);
const TOTAL_BUDGET: Duration = Duration::from_millis(2600);
/// Délai maximal de la recherche approfondie.
const DEEP_TIMEOUT: Duration = Duration::from_millis(1100);
/// Type UI Automation « zone d'édition ».
const UIA_EDIT: i32 = 50004;

/// CLSID_CUIAutomation {FF48DBA4-60EF-4201-AA87-54103EEF594E}
const CLSID_CUIAUTOMATION: GUID = GUID::from_u128(0xff48dba4_60ef_4201_aa87_54103eef594e);
/// IID_IUIAutomation {30CBE57D-D9D0-452A-AB13-7AC5AC4825EE}
const IID_IUIAUTOMATION: GUID = GUID::from_u128(0x30cbe57d_d9d0_452a_ab13_7ac5ac4825ee);
/// Positions dans les tables de méthodes (UIAutomationClient.h).
const VT_RELEASE: usize = 2;
const VT_QUERY_INTERFACE: usize = 0;
const VT_ELEMENT_FROM_HANDLE: usize = 6; // IUIAutomation
const VT_GET_FOCUSED_ELEMENT: usize = 8;
const VT_CREATE_PROPERTY_CONDITION: usize = 23;
const VT_FIND_FIRST: usize = 5; // IUIAutomationElement
const VT_CURRENT_CONTROL_TYPE: usize = 21; // IUIAutomationElement
const VT_CURRENT_CLASS_NAME: usize = 30;
const VT_CURRENT_IS_PASSWORD: usize = 35;
const VT_CURRENT_FRAMEWORK_ID: usize = 40;
/// IAccessible (oleacc.h) : après IUnknown (0-2) et IDispatch (3-6).
const VT_ACC_ROLE: usize = 13;
const VT_ACC_STATE: usize = 14;
const VT_ACC_FOCUS: usize = 18;
/// IID_IAccessible {618736E0-3C3D-11CF-810C-00AA00389B71}
const IID_IACCESSIBLE: GUID = GUID::from_u128(0x618736e0_3c3d_11cf_810c_00aa00389b71);
const UIA_HAS_KEYBOARD_FOCUS: i32 = 30008;
const TREE_SCOPE_SUBTREE: i32 = 7;
const ROLE_SYSTEM_TEXT: i32 = 42;
const VT_EMPTY: u16 = 0;
const VT_I4: u16 = 3;
const VT_BSTR: u16 = 8;
const VT_DISPATCH: u16 = 9;
const VT_BOOL: u16 = 11;
const VT_UNKNOWN: u16 = 13;

/// Examine le champ qui a le focus clavier dans la fenêtre au premier plan.
pub fn focused_field() -> (Field, Report) {
    let start = Instant::now();
    let w = win32_info();
    let mut report = Report {
        field: Field::Unknown,
        exe: w.exe.clone(),
        focus_class: w.class.clone(),
        es_password: w.es_password,
        password_char: w.password_char,
        uia: None,
        attempts: 0,
        millis: 0,
        method: "aucune",
        deep: Vec::new(),
    };
    if w.is_edit {
        // Zone d'édition Win32 : réponse définitive
        report.field = if w.es_password || w.password_char { Field::Masked } else { Field::Visible };
        report.method = "Win32 (zone d'édition)";
        report.millis = start.elapsed().as_millis();
        return (report.field, report);
    }
    report.method = "UI Automation";
    for attempt in 1..=UIA_ATTEMPTS {
        report.attempts = attempt;
        if let Some(info) = uia_query() {
            let masked = info.is_password;
            report.field = field_from_uia(&info);
            report.uia = Some(info);
            if masked {
                break;
            }
        }
        if attempt == UIA_ATTEMPTS || start.elapsed() + UIA_RETRY_WAIT >= UIA_BUDGET {
            break;
        }
        std::thread::sleep(UIA_RETRY_WAIT);
    }
    // 2.2.2 : l'élément désigné n'est pas une zone d'édition (fenêtre, panneau, document…) :
    // recherche approfondie du champ qui a réellement le focus (panneaux d'extension de navigateur).
    let needs_deep = report.field != Field::Masked && report.uia.as_ref().map(|u| u.control_type != UIA_EDIT).unwrap_or(true);
    if needs_deep && !w.focus.is_null() && start.elapsed() < TOTAL_BUDGET {
        let left = TOTAL_BUDGET.saturating_sub(start.elapsed()).min(DEEP_TIMEOUT);
        match deep_query(w.focus as isize, w.root_popup, left) {
            Some(d) => {
                report.deep = d.lines;
                if let Some(m) = d.masked_by {
                    report.field = Field::Masked;
                    report.method = m;
                } else if let Some(info) = d.edit {
                    // Champ trouvé mais non masqué : texte visible
                    report.field = field_from_uia(&info);
                    report.uia = Some(info);
                    report.method = "UI Automation (recherche dans la fenêtre)";
                }
            }
            None => report.deep.push("recherche approfondie : délai dépassé".into()),
        }
    }
    report.millis = start.elapsed().as_millis();
    (report.field, report)
}

/// Verdict tiré d'un élément UI Automation : une fenêtre ou un panneau ne prouve rien
/// (contenu non décrit), une zone d'édition non masquée est un champ visible.
fn field_from_uia(info: &UiaInfo) -> Field {
    if info.is_password {
        Field::Masked
    } else if matches!(info.control_type, 50032 | 50033) {
        Field::Unknown
    } else {
        Field::Visible
    }
}

/// Classe de fenêtre « zone d'édition » (Edit, RichEdit, WindowsForms10.EDIT, TEdit…).
pub fn is_edit_class(class: &str) -> bool {
    class.to_ascii_lowercase().contains("edit")
}

struct Win32Info {
    focus: HWND,
    /// La fenêtre racine du champ est une fenêtre surgissante (panneau d'extension…)
    root_popup: bool,
    exe: String,
    class: String,
    is_edit: bool,
    es_password: bool,
    password_char: bool,
}

fn win32_info() -> Win32Info {
    let mut w = Win32Info { focus: std::ptr::null_mut(), root_popup: false, exe: String::new(), class: String::new(), is_edit: false, es_password: false, password_char: false };
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return w;
        }
        let mut pid = 0u32;
        let tid = GetWindowThreadProcessId(fg, &mut pid);
        w.exe = process_name(pid);
        let mut gti: GUITHREADINFO = std::mem::zeroed();
        gti.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(tid, &mut gti) == 0 || gti.hwndFocus.is_null() {
            return w;
        }
        w.focus = gti.hwndFocus;
        let root = GetAncestor(gti.hwndFocus, GA_ROOT);
        w.root_popup = !root.is_null() && (GetWindowLongW(root, GWL_STYLE) as u32) & WS_POPUP != 0;
        w.class = class_name(gti.hwndFocus);
        w.is_edit = is_edit_class(&w.class);
        if w.is_edit {
            let style = GetWindowLongW(gti.hwndFocus, GWL_STYLE) as u32;
            w.es_password = style & ES_PASSWORD != 0;
            // Caractère de masquage (zones d'édition qui ne posent pas le style)
            let mut ch: usize = 0;
            let ok = SendMessageTimeoutW(gti.hwndFocus, EM_GETPASSWORDCHAR, 0, 0, 0x0002 /* SMTO_ABORTIFHUNG */, 200, &mut ch);
            w.password_char = ok != 0 && ch != 0;
        }
    }
    w
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn process_name(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let h = OpenProcess(0x1000 /* PROCESS_QUERY_LIMITED_INFORMATION */, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
        CloseHandle(h);
        if !ok {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit(['\\', '/']).next().unwrap_or("").to_string()
    }
}

// ---------------------------------------------------------------- UI Automation (thread dédié)
/// Résultat de la recherche approfondie.
struct Deep {
    /// Méthode ayant reconnu un champ masqué ayant le focus
    masked_by: Option<&'static str>,
    /// Zone d'édition ayant le focus, trouvée dans la fenêtre (non masquée)
    edit: Option<UiaInfo>,
    /// Description de chaque essai (journal, détails techniques)
    lines: Vec<String>,
}

enum Req {
    Focused(Sender<Option<UiaInfo>>),
    Deep { hwnd: isize, popup: bool, reply: Sender<Deep> },
}

static WORKER: OnceLock<Mutex<Option<Sender<Req>>>> = OnceLock::new();

fn worker() -> Option<Sender<Req>> {
    let cell = WORKER.get_or_init(|| Mutex::new(None));
    let mut guard = cell.lock().ok()?;
    if guard.is_none() {
        let (tx, rx) = channel::<Req>();
        let spawned = std::thread::Builder::new().name("uia".into()).spawn(move || unsafe {
            CoInitializeEx(std::ptr::null(), 0 /* COINIT_MULTITHREADED */);
            let mut uia: *mut core::ffi::c_void = std::ptr::null_mut();
            let hr = CoCreateInstance(&CLSID_CUIAUTOMATION, std::ptr::null_mut(), 1 /* CLSCTX_INPROC_SERVER */, &IID_IUIAUTOMATION, &mut uia);
            if hr < 0 || uia.is_null() {
                crate::util::log_line("Avertissement : UI Automation indisponible (contrôle des champs mot de passe limité aux champs Win32).");
                uia = std::ptr::null_mut();
            }
            while let Ok(req) = rx.recv() {
                match req {
                    Req::Focused(reply) => {
                        let r = if uia.is_null() { None } else { focused_element_info(uia) };
                        let _ = reply.send(r);
                    }
                    Req::Deep { hwnd, popup, reply } => {
                        let _ = reply.send(deep_search(uia, hwnd as HWND, popup));
                    }
                }
            }
        });
        if spawned.is_err() {
            return None;
        }
        *guard = Some(tx);
    }
    guard.clone()
}

unsafe fn vtbl(obj: *mut core::ffi::c_void, index: usize) -> usize {
    let table = *(obj as *const *const usize);
    *table.add(index)
}

unsafe fn release(obj: *mut core::ffi::c_void) {
    if !obj.is_null() {
        let f: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(vtbl(obj, VT_RELEASE));
        f(obj);
    }
}

/// Propriété chaîne (BSTR) d'un élément.
unsafe fn bstr_property(elem: *mut core::ffi::c_void, index: usize) -> String {
    let get: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut u16) -> i32 = std::mem::transmute(vtbl(elem, index));
    let mut b: *mut u16 = std::ptr::null_mut();
    if get(elem, &mut b) < 0 || b.is_null() {
        return String::new();
    }
    let mut n = 0usize;
    while n < 256 && *b.add(n) != 0 {
        n += 1;
    }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(b, n));
    SysFreeString(b);
    s
}

/// IUIAutomation::GetFocusedElement puis propriétés de l'élément (jamais sa valeur).
unsafe fn focused_element_info(uia: *mut core::ffi::c_void) -> Option<UiaInfo> {
    let get_focused: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> i32 =
        std::mem::transmute(vtbl(uia, VT_GET_FOCUSED_ELEMENT));
    let mut elem: *mut core::ffi::c_void = std::ptr::null_mut();
    if get_focused(uia, &mut elem) < 0 || elem.is_null() {
        return None;
    }
    let info = element_info(elem);
    release(elem);
    info
}

/// Propriétés utiles d'un élément UI Automation (jamais sa valeur).
unsafe fn element_info(elem: *mut core::ffi::c_void) -> Option<UiaInfo> {
    let is_password: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> i32 =
        std::mem::transmute(vtbl(elem, VT_CURRENT_IS_PASSWORD));
    let mut v: i32 = 0;
    let hr = is_password(elem, &mut v);
    if hr < 0 {
        return None;
    }
    let control: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> i32 =
        std::mem::transmute(vtbl(elem, VT_CURRENT_CONTROL_TYPE));
    let mut ct: i32 = 0;
    control(elem, &mut ct);
    Some(UiaInfo {
        is_password: v != 0,
        class: bstr_property(elem, VT_CURRENT_CLASS_NAME),
        control_type: ct,
        framework: bstr_property(elem, VT_CURRENT_FRAMEWORK_ID),
    })
}

fn uia_query() -> Option<UiaInfo> {
    let tx = worker()?;
    let (rtx, rrx) = channel();
    tx.send(Req::Focused(rtx)).ok()?;
    rrx.recv_timeout(UIA_TIMEOUT).ok().flatten()
}

fn deep_query(hwnd: isize, popup: bool, timeout: Duration) -> Option<Deep> {
    let tx = worker()?;
    let (rtx, rrx) = channel();
    tx.send(Req::Deep { hwnd, popup, reply: rtx }).ok()?;
    rrx.recv_timeout(timeout).ok()
}

// ---------------------------------------------------------------- recherche approfondie (2.2.2)
/// VARIANT (oleauto.h) : 16 octets en 32 bits, 24 octets en 64 bits.
#[repr(C)]
#[derive(Clone, Copy)]
struct Variant {
    vt: u16,
    r1: u16,
    r2: u16,
    r3: u16,
    val: [usize; 2],
}

impl Variant {
    const fn empty() -> Self {
        Variant { vt: VT_EMPTY, r1: 0, r2: 0, r3: 0, val: [0; 2] }
    }
    const fn i4(v: i32) -> Self {
        Variant { vt: VT_I4, r1: 0, r2: 0, r3: 0, val: [v as u32 as usize, 0] }
    }
    const fn bool_true() -> Self {
        // VARIANT_TRUE = -1 sur 16 bits
        Variant { vt: VT_BOOL, r1: 0, r2: 0, r3: 0, val: [0xFFFF, 0] }
    }
    fn as_i4(&self) -> Option<i32> {
        (self.vt == VT_I4).then_some(self.val[0] as u32 as i32)
    }
    /// Libère ce que contient le VARIANT (objet ou chaîne).
    unsafe fn clear(&mut self) {
        match self.vt {
            VT_DISPATCH | VT_UNKNOWN => release(self.val[0] as *mut core::ffi::c_void),
            VT_BSTR => SysFreeString(self.val[0] as *mut u16),
            _ => {}
        }
        *self = Variant::empty();
    }
}

/// Élément MSAA ayant le focus : rôle et état.
struct MsaaFocus {
    role: i32,
    state: u32,
    depth: u32,
}

impl MsaaFocus {
    fn is_password(&self) -> bool {
        self.role == ROLE_SYSTEM_TEXT && self.state & STATE_SYSTEM_PROTECTED != 0
    }
    fn describe(&self, where_: &str) -> String {
        format!(
            "MSAA {} : {} · protégé {} · niveau {}",
            where_,
            if self.role == ROLE_SYSTEM_TEXT { "zone de texte".to_string() } else { format!("rôle {}", self.role) },
            if self.state & STATE_SYSTEM_PROTECTED != 0 { "oui" } else { "non" },
            self.depth
        )
    }
}

/// Suit la chaîne « accFocus » depuis une fenêtre jusqu'à l'élément qui a le focus.
/// Les navigateurs Chromium et Firefox décrivent leurs pages et panneaux par cette interface
/// historique (MSAA/IAccessible2) de façon plus complète que par UI Automation.
unsafe fn msaa_focus(hwnd: HWND) -> Option<MsaaFocus> {
    let mut acc: *mut core::ffi::c_void = std::ptr::null_mut();
    if AccessibleObjectFromWindow(hwnd, OBJID_CLIENT as u32, &IID_IACCESSIBLE, &mut acc) < 0 || acc.is_null() {
        return None;
    }
    type GetFocus = unsafe extern "system" fn(*mut core::ffi::c_void, *mut Variant) -> i32;
    type GetProp = unsafe extern "system" fn(*mut core::ffi::c_void, Variant, *mut Variant) -> i32;
    type Qi = unsafe extern "system" fn(*mut core::ffi::c_void, *const GUID, *mut *mut core::ffi::c_void) -> i32;
    let mut child = 0i32; // CHILDID_SELF
    let mut depth = 0u32;
    for _ in 0..16 {
        let get_focus: GetFocus = std::mem::transmute(vtbl(acc, VT_ACC_FOCUS));
        let mut v = Variant::empty();
        if get_focus(acc, &mut v) < 0 {
            break;
        }
        if v.vt == VT_DISPATCH && v.val[0] != 0 {
            let disp = v.val[0] as *mut core::ffi::c_void;
            let qi: Qi = std::mem::transmute(vtbl(disp, VT_QUERY_INTERFACE));
            let mut next: *mut core::ffi::c_void = std::ptr::null_mut();
            let ok = qi(disp, &IID_IACCESSIBLE, &mut next) >= 0 && !next.is_null();
            v.clear();
            if !ok {
                break;
            }
            if next == acc {
                release(next);
                break;
            }
            release(acc);
            acc = next;
            child = 0;
            depth += 1;
            continue;
        }
        if let Some(id) = v.as_i4() {
            child = id;
        }
        v.clear();
        break;
    }
    let get_role: GetProp = std::mem::transmute(vtbl(acc, VT_ACC_ROLE));
    let get_state: GetProp = std::mem::transmute(vtbl(acc, VT_ACC_STATE));
    let mut r = Variant::empty();
    let mut s = Variant::empty();
    let hr_role = get_role(acc, Variant::i4(child), &mut r);
    let hr_state = get_state(acc, Variant::i4(child), &mut s);
    let role = if hr_role >= 0 { r.as_i4().unwrap_or(0) } else { 0 };
    let state = if hr_state >= 0 { s.as_i4().unwrap_or(0) as u32 } else { 0 };
    r.clear();
    s.clear();
    release(acc);
    if hr_state < 0 {
        return None;
    }
    Some(MsaaFocus { role, state, depth: depth + u32::from(child != 0) })
}

/// UI Automation : élément ayant le focus clavier, recherché dans tout le contenu d'une fenêtre
/// (oblige l'application à décrire ce contenu).
unsafe fn uia_find_focused(uia: *mut core::ffi::c_void, hwnd: HWND) -> Option<UiaInfo> {
    type FromHandle = unsafe extern "system" fn(*mut core::ffi::c_void, HWND, *mut *mut core::ffi::c_void) -> i32;
    type CreateCond = unsafe extern "system" fn(*mut core::ffi::c_void, i32, Variant, *mut *mut core::ffi::c_void) -> i32;
    type FindFirst = unsafe extern "system" fn(*mut core::ffi::c_void, i32, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> i32;
    let from_handle: FromHandle = std::mem::transmute(vtbl(uia, VT_ELEMENT_FROM_HANDLE));
    let mut root: *mut core::ffi::c_void = std::ptr::null_mut();
    if from_handle(uia, hwnd, &mut root) < 0 || root.is_null() {
        return None;
    }
    let create: CreateCond = std::mem::transmute(vtbl(uia, VT_CREATE_PROPERTY_CONDITION));
    let mut cond: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut out = None;
    if create(uia, UIA_HAS_KEYBOARD_FOCUS, Variant::bool_true(), &mut cond) >= 0 && !cond.is_null() {
        let find: FindFirst = std::mem::transmute(vtbl(root, VT_FIND_FIRST));
        let mut found: *mut core::ffi::c_void = std::ptr::null_mut();
        if find(root, TREE_SCOPE_SUBTREE, cond, &mut found) >= 0 && !found.is_null() {
            out = element_info(found);
            release(found);
        }
        release(cond);
    }
    release(root);
    out
}

/// Fenêtres enfants d'une page Chromium (« Chrome_RenderWidgetHostHWND »), qui portent
/// l'accessibilité du contenu web.
unsafe fn web_children(hwnd: HWND) -> Vec<HWND> {
    unsafe extern "system" fn cb(h: HWND, l: isize) -> i32 {
        let v = &mut *(l as *mut Vec<HWND>);
        if class_name(h) == "Chrome_RenderWidgetHostHWND" {
            v.push(h);
        }
        i32::from(v.len() < 4)
    }
    let mut v: Vec<HWND> = Vec::new();
    EnumChildWindows(hwnd, Some(cb), &mut v as *mut Vec<HWND> as isize);
    v
}

/// Recherche approfondie (thread UI Automation). Un champ n'est reconnu masqué que s'il a
/// lui-même le focus et se déclare « protégé » / « mot de passe ».
unsafe fn deep_search(uia: *mut core::ffi::c_void, hwnd: HWND, popup: bool) -> Deep {
    let mut d = Deep { masked_by: None, edit: None, lines: Vec::new() };
    // 1. MSAA depuis la fenêtre du focus, puis depuis ses pages web
    let mut targets = vec![(hwnd, "fenêtre")];
    targets.extend(web_children(hwnd).into_iter().map(|h| (h, "page")));
    for (h, label) in targets {
        match msaa_focus(h) {
            Some(m) => {
                d.lines.push(m.describe(label));
                if m.is_password() {
                    d.masked_by = Some("MSAA (élément ayant le focus)");
                    return d;
                }
            }
            None => d.lines.push(format!("MSAA {} : pas de réponse", label)),
        }
    }
    // 2. UI Automation : recherche de l'élément ayant le focus dans la fenêtre. Limitée aux
    //    fenêtres surgissantes (panneaux d'extension) : sur une page entière, elle serait trop lente.
    if !uia.is_null() && popup {
        match uia_find_focused(uia, hwnd) {
            Some(info) => {
                d.lines.push(format!(
                    "UIA dans la fenêtre : IsPassword {} · {}",
                    if info.is_password { "oui" } else { "non" },
                    control_type_name(info.control_type)
                ));
                if info.is_password {
                    d.masked_by = Some("UI Automation (recherche dans la fenêtre)");
                } else if info.control_type == UIA_EDIT {
                    d.edit = Some(info);
                }
            }
            None => d.lines.push("UIA dans la fenêtre : aucun élément ayant le focus".into()),
        }
    }
    d
}

/// Prépare UI Automation en arrière-plan (évite une attente à la première insertion).
pub fn warm_up() {
    let _ = worker();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_et_verdicts() {
        #[cfg(target_pointer_width = "64")]
        assert_eq!(std::mem::size_of::<Variant>(), 24);
        assert_eq!(Variant::i4(-1).as_i4(), Some(-1));
        assert_eq!(Variant::empty().as_i4(), None);
        let mut u = UiaInfo { control_type: 50033, ..Default::default() };
        assert_eq!(field_from_uia(&u), Field::Unknown);
        u.control_type = UIA_EDIT;
        assert_eq!(field_from_uia(&u), Field::Visible);
        u.is_password = true;
        assert_eq!(field_from_uia(&u), Field::Masked);
        let m = MsaaFocus { role: ROLE_SYSTEM_TEXT, state: STATE_SYSTEM_PROTECTED | 4, depth: 3 };
        assert!(m.is_password());
        assert!(!MsaaFocus { role: 10, state: STATE_SYSTEM_PROTECTED, depth: 1 }.is_password());
        assert!(!MsaaFocus { role: ROLE_SYSTEM_TEXT, state: 4, depth: 1 }.is_password());
    }

    #[test]
    fn classes_edition() {
        assert!(is_edit_class("Edit"));
        assert!(is_edit_class("RICHEDIT50W"));
        assert!(is_edit_class("WindowsForms10.EDIT.app.0.141b42a_r6_ad1"));
        assert!(is_edit_class("TEdit"));
        assert!(!is_edit_class("Chrome_RenderWidgetHostHWND"));
        assert!(!is_edit_class("HwndWrapper[App;;]"));
    }

    #[test]
    fn resume_sans_secret() {
        let r = Report {
            field: Field::Visible,
            exe: "chrome.exe".into(),
            focus_class: "Chrome_RenderWidgetHostHWND".into(),
            es_password: false,
            password_char: false,
            uia: Some(UiaInfo { is_password: false, class: "".into(), control_type: 50030, framework: "Chrome".into() }),
            attempts: 4,
            millis: 612,
            method: "UI Automation",
            deep: vec!["MSAA page : rôle 15 · protégé non · niveau 2".into()],
        };
        let s = r.summary();
        assert!(s.contains("chrome.exe") && s.contains("document") && s.contains("4 essai"));
        assert!(s.contains("approfondi : MSAA page"));
        assert_eq!(control_type_name(50004), "zone d'édition");
        assert_eq!(friendly_field(&r), "page web, aucun champ de saisie sélectionné");
        assert_eq!(friendly_advice(&r).0, "Pas de valeur secrète ici");
    }

    #[test]
    fn noms_des_applications() {
        assert_eq!(friendly_app("OUTLOOK.EXE"), "Microsoft Outlook");
        assert_eq!(friendly_app("msedge.exe"), "Microsoft Edge");
        assert_eq!(friendly_app("Logiciel.exe"), "Logiciel");
        assert_eq!(friendly_app(""), "application inconnue");
    }
}
