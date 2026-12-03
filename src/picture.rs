// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Images associées aux textes : import (fichier ou presse-papiers), redimensionnement,
//! conversion en PNG, et formats d'échange pour le collage enrichi (DIB, RTF, HTML).

use image::{DynamicImage, GenericImageView, ImageFormat, RgbImage, RgbaImage};
use serde::{Deserialize, Serialize};

/// Taille maximale d'un fichier image source.
pub const MAX_SOURCE_BYTES: usize = 25 * 1024 * 1024;
/// Taille maximale d'une image stockée (après conversion en PNG).
pub const MAX_STORED_BYTES: usize = 3 * 1024 * 1024;
/// Largeur maximale par défaut à l'import.
pub const DEFAULT_MAX_WIDTH: u32 = 400;

/// Image stockée (PNG), avec ses dimensions d'affichage en pixels.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ImageData {
    #[serde(with = "b64")]
    pub png: Vec<u8>,
    pub largeur: u32,
    pub hauteur: u32,
}

mod b64 {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&STANDARD.encode(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(d)?;
        STANDARD.decode(s.as_bytes()).map_err(serde::de::Error::custom)
    }
}

/// Convertit des octets image (PNG, JPEG, BMP, GIF) en image stockable, réduite à `max_width`.
pub fn from_bytes(bytes: &[u8], max_width: u32) -> Result<ImageData, String> {
    if bytes.len() > MAX_SOURCE_BYTES {
        return Err("image trop volumineuse (25 Mo au maximum)".into());
    }
    let img = image::load_from_memory(bytes).map_err(|e| format!("format d'image non reconnu ({})", e))?;
    from_image(img, max_width)
}

fn from_image(img: DynamicImage, max_width: u32) -> Result<ImageData, String> {
    let mut rgba: RgbaImage = img.to_rgba8();
    // Captures d'écran Windows (DIB 32 bits) : canal alpha souvent nul -> image opaque
    if rgba.pixels().all(|p| p[3] == 0) {
        rgba.pixels_mut().for_each(|p| p[3] = 255);
    }
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return Err("image vide".into());
    }
    let max_width = max_width.clamp(16, 4000);
    let rgba = if w > max_width {
        let nh = ((h as u64 * max_width as u64) / w as u64).max(1) as u32;
        image::imageops::resize(&rgba, max_width, nh, image::imageops::FilterType::Lanczos3)
    } else {
        rgba
    };
    let (w, h) = rgba.dimensions();
    let mut png = Vec::new();
    DynamicImage::ImageRgba8(rgba)
        .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|e| format!("conversion PNG impossible ({})", e))?;
    if png.len() > MAX_STORED_BYTES {
        return Err("image trop lourde une fois convertie : réduisez la largeur maximale".into());
    }
    Ok(ImageData { png, largeur: w, hauteur: h })
}

/// Redimensionne une image déjà stockée (changement de largeur maximale).
pub fn resize(img: &ImageData, max_width: u32) -> Result<ImageData, String> {
    from_bytes(&img.png, max_width)
}

/// Reconstitue un fichier BMP à partir d'un bloc DIB du presse-papiers (CF_DIB / CF_DIBV5).
pub fn bmp_from_dib(dib: &[u8]) -> Option<Vec<u8>> {
    if dib.len() < 40 {
        return None;
    }
    let rd32 = |o: usize| u32::from_le_bytes([dib[o], dib[o + 1], dib[o + 2], dib[o + 3]]);
    let header_size = rd32(0) as usize;
    let bit_count = u16::from_le_bytes([dib[14], dib[15]]) as u32;
    let compression = rd32(16);
    let clr_used = rd32(32) as usize;
    let mut colors = clr_used;
    if colors == 0 && bit_count <= 8 {
        colors = 1 << bit_count;
    }
    let mut offset = 14 + header_size + colors * 4;
    if header_size == 40 && (compression == 3 || compression == 6) {
        offset += if compression == 6 { 16 } else { 12 }; // masques BI_BITFIELDS
    }
    let file_size = 14 + dib.len();
    let mut out = Vec::with_capacity(file_size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(dib);
    Some(out)
}

/// Image composée sur fond blanc (pour les formats sans transparence).
pub fn on_white(img: &ImageData) -> Option<RgbImage> {
    let dynimg = image::load_from_memory_with_format(&img.png, ImageFormat::Png).ok()?;
    let (w, h) = dynimg.dimensions();
    let rgba = dynimg.to_rgba8();
    let mut out = RgbImage::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        out.put_pixel(x, y, image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])]));
    }
    Some(out)
}

/// Bloc CF_DIB (BITMAPINFOHEADER + pixels 24 bits, lignes de bas en haut).
pub fn to_dib24(rgb: &RgbImage) -> Vec<u8> {
    let (w, h) = rgb.dimensions();
    let stride = ((w * 3).div_ceil(4) * 4) as usize;
    let mut out = Vec::with_capacity(40 + stride * h as usize);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&((stride * h as usize) as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes()); // 72 ppp
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for y in (0..h).rev() {
        let start = out.len();
        for x in 0..w {
            let p = rgb.get_pixel(x, y);
            out.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        out.resize(start + stride, 0);
    }
    out
}

// ---------------------------------------------------------------- Collage enrichi : RTF et HTML

/// Enveloppe « HTML Format » du presse-papiers Windows (décalages en octets UTF-8).
pub fn build_cf_html(fragment: &str) -> Vec<u8> {
    const HEADER_LEN: usize = 105; // longueur fixe de l'en-tête ci-dessous
    let prefix = "<html><body>\r\n<!--StartFragment-->";
    let suffix = "<!--EndFragment-->\r\n</body></html>";
    let start_html = HEADER_LEN;
    let start_frag = start_html + prefix.len();
    let end_frag = start_frag + fragment.len();
    let end_html = end_frag + suffix.len();
    let header = format!(
        "Version:0.9\r\nStartHTML:{:010}\r\nEndHTML:{:010}\r\nStartFragment:{:010}\r\nEndFragment:{:010}\r\n",
        start_html, end_html, start_frag, end_frag
    );
    debug_assert_eq!(header.len(), HEADER_LEN);
    let mut out = header.into_bytes();
    out.extend_from_slice(prefix.as_bytes());
    out.extend_from_slice(fragment.as_bytes());
    out.extend_from_slice(suffix.as_bytes());
    out
}

/// Source « data: » (pour les éditeurs web : navigateurs, Teams, Outlook nouvelle version…).
pub fn data_uri(img: &ImageData) -> String {
    use base64::{engine::general_purpose::STANDARD, Engine};
    format!("data:image/png;base64,{}", STANDARD.encode(&img.png))
}

/// URL « file:/// » d'un chemin local (pour Word, Outlook classique, LibreOffice…).
pub fn file_url(path: &std::path::Path) -> String {
    let p = path.to_string_lossy().replace('\\', "/");
    let mut s = String::from("file:///");
    for b in p.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => s.push(b as char),
            _ => s.push_str(&format!("%{:02X}", b)),
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rich::{build_html_fragment, build_rtf};

    fn sample(w: u32, h: u32) -> Vec<u8> {
        let mut img = RgbaImage::new(w, h);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgba([(x % 255) as u8, (y % 255) as u8, 120, 255]);
        }
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), ImageFormat::Png).unwrap();
        out
    }

    #[test]
    fn reduction_largeur() {
        let d = from_bytes(&sample(1200, 300), 400).unwrap();
        assert_eq!((d.largeur, d.hauteur), (400, 100));
        let small = from_bytes(&sample(120, 60), 400).unwrap();
        assert_eq!((small.largeur, small.hauteur), (120, 60));
    }

    #[test]
    fn format_inconnu() {
        assert!(from_bytes(b"pas une image", 400).is_err());
    }

    #[test]
    fn dib_aller_retour() {
        let d = from_bytes(&sample(37, 11), 400).unwrap();
        let rgb = on_white(&d).unwrap();
        let dib = to_dib24(&rgb);
        let bmp = bmp_from_dib(&dib).unwrap();
        let back = from_bytes(&bmp, 400).unwrap();
        assert_eq!((back.largeur, back.hauteur), (37, 11));
    }

    #[test]
    fn alpha_nul_rendu_opaque() {
        let mut img = RgbaImage::new(4, 4);
        img.pixels_mut().for_each(|p| *p = image::Rgba([10, 20, 30, 0]));
        let d = from_image(DynamicImage::ImageRgba8(img), 400).unwrap();
        let rgb = on_white(&d).unwrap();
        assert_eq!(rgb.get_pixel(0, 0)[0], 10);
    }

    #[test]
    fn rtf_accents_et_image() {
        let d = ImageData { png: vec![0xab, 0xcd], largeur: 10, hauteur: 5 };
        let sp = |t: &str| vec![crate::rich::Span::plain(t)];
        let f = crate::rich::Font::default();
        let r = build_rtf(&sp("Été {x}\nFin"), Some(&d), false, &f);
        assert!(r.starts_with("{\\rtf1"));
        assert!(r.contains("\\u201?t\\u233? \\{x\\}\\par"));
        assert!(r.contains("\\pngblip\\picw10\\pich5\\picwgoal150\\pichgoal75"));
        assert!(r.contains("abcd"));
        assert!(r.find("Fin").unwrap() < r.find("pngblip").unwrap());
        let r2 = build_rtf(&sp("Texte"), Some(&d), true, &f);
        assert!(r2.find("pngblip").unwrap() < r2.find("Texte").unwrap());
        assert_eq!(r.matches('{').count() - r.matches("\\{").count(), r.matches('}').count() - r.matches("\\}").count());
    }

    #[test]
    fn cf_html_decalages() {
        let img = ImageData { png: vec![1], largeur: 3, hauteur: 2 };
        let frag = build_html_fragment(&[crate::rich::Span::plain("A < B\nC é")], Some((&img, "file:///x.png")), false, &crate::rich::Font::default());
        let data = build_cf_html(&frag);
        let s = String::from_utf8(data.clone()).unwrap();
        let num = |k: &str| -> usize {
            let i = s.find(k).unwrap() + k.len();
            s[i..i + 10].parse().unwrap()
        };
        let (sf, ef) = (num("StartFragment:"), num("EndFragment:"));
        assert_eq!(&data[sf..ef], frag.as_bytes());
        assert_eq!(num("EndHTML:"), data.len());
        assert!(&s[num("StartHTML:")..].starts_with("<html>"));
        assert!(frag.contains("A &lt; B<br>C é<br><img src=\"file:///x.png\""));
    }

    #[test]
    fn url_fichier() {
        let u = file_url(std::path::Path::new("C:\\Users\\Jean Dupont\\AppData\\img é.png"));
        assert_eq!(u, "file:///C:/Users/Jean%20Dupont/AppData/img%20%C3%A9.png");
    }
}
