// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Frappe Express — insertion de textes prédéfinis au curseur, dans toutes les applications.
//!
//! Arguments de ligne de commande :
//!   /tray     démarrage silencieux dans la zone de notification (utilisé au démarrage de Windows)
//!   /aide     ouvre l'aide intégrée (dans l'instance en cours, ou en démarrant l'application)
//!   /quitter  ferme l'instance en cours d'exécution (utilisé par l'installateur)

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod crypto;
mod fieldcheck;
mod help;
mod hook;
mod insert;
mod picture;
mod rich;
mod theme;
mod ui;
mod util;

use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, PostMessageW,
};

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("ERREUR FATALE : {}", info);
        util::log_line(&msg);
        util::error(
            std::ptr::null_mut(),
            &format!(
                "Frappe Express a rencontré une erreur inattendue et doit se fermer.\n\n{}\n\nDétail enregistré dans :\n{}",
                info,
                util::data_dir().join("journal.log").display()
            ),
        );
    }));

    let args: Vec<String> = std::env::args().skip(1).map(|a| a.to_lowercase()).collect();
    let has = |names: &[&str]| args.iter().any(|a| names.iter().any(|n| a == n));

    util::init_dpi();
    let class = util::wide(ui::MAIN_CLASS);

    if has(&["/quitter", "/quit"]) {
        unsafe {
            let hwnd = FindWindowW(class.as_ptr(), std::ptr::null());
            if !hwnd.is_null() {
                PostMessageW(hwnd, ui::WM_APP_QUIT, 0, 0);
            }
        }
        return;
    }

    // Instance unique par session utilisateur
    let name = util::wide("Local\\FrappeExpress_InstanceUnique");
    let _mutex = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    let want_help = has(&["/aide", "/help", "/?", "-h", "--help"]);
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if !has(&["/tray"]) {
            unsafe {
                let hwnd = FindWindowW(class.as_ptr(), std::ptr::null());
                if !hwnd.is_null() {
                    // Autorise l'instance existante à passer au premier plan (sinon Windows le refuse)
                    let mut pid: u32 = 0;
                    GetWindowThreadProcessId(hwnd, &mut pid);
                    AllowSetForegroundWindow(pid);
                    PostMessageW(hwnd, if want_help { ui::WM_APP_HELP } else { ui::WM_APP_SHOW }, 0, 0);
                }
            }
        }
        return;
    }

    // Démarrage automatique refusé par l'utilisateur (entrée posée pour tous par l'installateur)
    if has(&["/tray"]) && !want_help {
        let (cfg, _) = config::load();
        if cfg.demarrage_auto_desactive {
            util::log_line("Démarrage automatique désactivé par l'utilisateur : arrêt.");
            return;
        }
    }

    util::log_line("Démarrage.");
    let code = ui::run(has(&["/tray"]) || want_help, want_help);
    util::log_line("Arrêt.");
    std::process::exit(code);
}
