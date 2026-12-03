// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
// Génère le fichier de ressources Windows (icône, manifeste, informations de version)
// à partir de la version déclarée dans Cargo.toml : source unique de versionning.
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts: Vec<u32> = version.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    while parts.len() < 4 {
        parts.push(0);
    }
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap().replace('\\', "/");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Date de compilation (AAAA-MM-JJ) calculée sans dépendance externe
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86400) as i64;
    let (y, m, d) = civil_from_days(days);
    println!("cargo:rustc-env=BUILD_DATE={:02}/{:02}/{:04}", d, m, y);

    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{dir}/res/app_icon.ico"
1 24 "{dir}/res/app.manifest"
1 VERSIONINFO
FILEVERSION {a},{b},{c},{d}
PRODUCTVERSION {a},{b},{c},{d}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040C04B0"
    BEGIN
      VALUE "CompanyName", "Frappe Express"
      VALUE "LegalCopyright", "© Nov. 2026 S.BAILLEUL - Distribué sous licence GNU GPL v3 ou ultérieure"
      VALUE "FileDescription", "Frappe Express - insertion de textes au curseur"
      VALUE "FileVersion", "{v}"
      VALUE "InternalName", "FrappeExpress"
      VALUE "OriginalFilename", "FrappeExpress.exe"
      VALUE "ProductName", "Frappe Express"
      VALUE "ProductVersion", "{v}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x040C, 1200
  END
END
"#,
        dir = manifest_dir,
        a = parts[0],
        b = parts[1],
        c = parts[2],
        d = parts[3],
        v = version
    );
    let rc_path = out_dir.join("app.rc");
    fs::write(&rc_path, rc).unwrap();
    println!("cargo:rerun-if-changed=res/app_icon.ico");
    println!("cargo:rerun-if-changed=res/app.manifest");
    println!("cargo:rerun-if-changed=Cargo.toml");
    if env::var("CARGO_CFG_TARGET_OS").map(|t| t == "windows").unwrap_or(false) {
        embed_resource::compile(&rc_path, embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
