// SPDX-License-Identifier: GPL-3.0-or-later
// Frappe Express — © Nov. 2026 S.BAILLEUL — distribué sous licence GNU GPL v3 ou ultérieure (voir LICENSE).
//! Mise en forme du texte : segments (gras, italique, souligné, barré, taille, couleur,
//! surlignage) et documents de collage enrichi RTF / HTML (avec image facultative).
//!
//! L'application réceptrice garde le format le plus riche qu'elle sait lire ; à défaut,
//! elle ne prend que le texte brut (même principe que pour les images).

use serde::{Deserialize, Serialize};

use crate::picture::ImageData;

fn is_false(b: &bool) -> bool {
    !*b
}

/// Segment de texte de mise en forme homogène.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Span {
    #[serde(rename = "t")]
    pub texte: String,
    #[serde(rename = "gras", skip_serializing_if = "is_false")]
    pub g: bool,
    #[serde(rename = "italique", skip_serializing_if = "is_false")]
    pub i: bool,
    #[serde(rename = "souligne", skip_serializing_if = "is_false")]
    pub s: bool,
    #[serde(rename = "barre", skip_serializing_if = "is_false")]
    pub b: bool,
    /// Taille en points (None : taille par défaut du collage enrichi).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taille: Option<u16>,
    /// Couleur du texte 0xRRGGBB (None : automatique).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub couleur: Option<u32>,
    /// Couleur de surlignage 0xRRGGBB (None : aucun).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surlignage: Option<u32>,
}

impl Span {
    pub fn plain(t: &str) -> Span {
        Span { texte: t.to_string(), ..Default::default() }
    }

    pub fn is_plain(&self) -> bool {
        !self.g && !self.i && !self.s && !self.b && self.taille.is_none() && self.couleur.is_none() && self.surlignage.is_none()
    }

    pub fn same_style(&self, o: &Span) -> bool {
        self.g == o.g
            && self.i == o.i
            && self.s == o.s
            && self.b == o.b
            && self.taille == o.taille
            && self.couleur == o.couleur
            && self.surlignage == o.surlignage
    }
}

/// Police de base d'un texte (réglage « Police du collage enrichi », ou police propre à un texte).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Font {
    pub nom: String,
    pub taille: u16,
}

impl Default for Font {
    fn default() -> Self {
        Font { nom: "Calibri".into(), taille: 11 }
    }
}

impl Font {
    /// Police utilisable : nom non vide, taille de 6 à 72 points (sinon valeurs par défaut).
    pub fn sanitized(&self) -> Font {
        let nom = self.nom.trim();
        Font {
            nom: if nom.is_empty() { "Calibri".into() } else { nom.chars().take(31).collect() },
            taille: if (6..=72).contains(&self.taille) { self.taille } else { 11 },
        }
    }
}

pub const SIZES: [u16; 13] = [8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 28, 36];

/// Palette « couleur du texte » : (nom, 0xRRGGBB).
pub const TEXT_COLORS: [(&str, u32); 8] = [
    ("Rouge foncé", 0xC00000),
    ("Rouge", 0xFF0000),
    ("Orange", 0xE46C0A),
    ("Vert", 0x00A050),
    ("Bleu clair", 0x00B0F0),
    ("Bleu", 0x0070C0),
    ("Bleu foncé", 0x002060),
    ("Violet", 0x7030A0),
];

/// Palette « surlignage » : couleurs reconnues par Word, Outlook et LibreOffice.
pub const HIGHLIGHTS: [(&str, u32); 5] = [
    ("Jaune", 0xFFFF00),
    ("Vert", 0x00FF00),
    ("Bleu clair", 0x00FFFF),
    ("Rose", 0xFF00FF),
    ("Gris", 0xC0C0C0),
];

/// Au moins un segment porte une mise en forme.
pub fn is_formatted(spans: &[Span]) -> bool {
    spans.iter().any(|s| !s.is_plain() && !s.texte.is_empty())
}

pub fn plain_text(spans: &[Span]) -> String {
    spans.iter().map(|s| s.texte.as_str()).collect()
}

/// Fusionne les segments contigus de même style et supprime les segments vides.
pub fn normalize(spans: Vec<Span>) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::with_capacity(spans.len());
    for s in spans {
        if s.texte.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.same_style(&s) => last.texte.push_str(&s.texte),
            _ => out.push(s),
        }
    }
    out
}

/// Extrait la partie [début, fin[ d'une suite de segments (positions en unités UTF-16 du texte).
pub fn slice_spans(spans: &[Span], start: usize, end: usize) -> Vec<Span> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    for sp in spans {
        let units: Vec<u16> = sp.texte.encode_utf16().collect();
        let (a, b) = (pos, pos + units.len());
        pos = b;
        let (lo, hi) = (start.max(a), end.min(b));
        if lo < hi {
            out.push(Span { texte: String::from_utf16_lossy(&units[lo - a..hi - a]), ..sp.clone() });
        }
    }
    normalize(out)
}

/// Applique une transformation au texte de chaque segment (ex. variables), mise en forme conservée.
pub fn map_text(spans: &[Span], f: impl Fn(&str) -> String) -> Vec<Span> {
    spans.iter().map(|s| Span { texte: f(&s.texte), ..s.clone() }).collect()
}

// ---------------------------------------------------------------- RTF

/// Échappe un texte pour RTF (accents en \uN?, retours à la ligne en \par).
pub fn rtf_escape(text: &str) -> String {
    let mut s = String::with_capacity(text.len() + 16);
    for ch in text.chars() {
        match ch {
            '\\' => s.push_str("\\\\"),
            '{' => s.push_str("\\{"),
            '}' => s.push_str("\\}"),
            '\n' => s.push_str("\\par\r\n"),
            '\r' => {}
            '\t' => s.push_str("\\tab "),
            c if (c as u32) < 0x80 => s.push(c),
            c => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf).iter() {
                    s.push_str(&format!("\\u{}?", *u as i16));
                }
            }
        }
    }
    s
}

fn rtf_font_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| !matches!(c, '\\' | '{' | '}' | ';')).collect();
    let n = rtf_escape(n.trim());
    if n.is_empty() { "Calibri".into() } else { n }
}

fn rtf_pict(img: &ImageData) -> String {
    let mut hex = String::with_capacity(img.png.len() * 2 + img.png.len() / 32);
    for (i, b) in img.png.iter().enumerate() {
        if i > 0 && i % 64 == 0 {
            hex.push_str("\r\n");
        }
        hex.push_str(&format!("{:02x}", b));
    }
    format!(
        "{{\\pict\\pngblip\\picw{w}\\pich{h}\\picwgoal{tw}\\pichgoal{th}\r\n{hex}}}",
        w = img.largeur,
        h = img.hauteur,
        tw = img.largeur * 15,
        th = img.hauteur * 15,
        hex = hex
    )
}

/// Document RTF : texte mis en forme (+ image PNG intégrée, avant ou après le texte).
pub fn build_rtf(spans: &[Span], img: Option<&ImageData>, image_first: bool, font: &Font) -> String {
    // Table des couleurs (index 0 = automatique)
    let mut colors: Vec<u32> = Vec::new();
    let idx = |c: u32, colors: &mut Vec<u32>| -> usize {
        match colors.iter().position(|&x| x == c) {
            Some(p) => p + 1,
            None => {
                colors.push(c);
                colors.len()
            }
        }
    };
    let mut body = String::new();
    for s in spans {
        if s.texte.is_empty() {
            continue;
        }
        if s.is_plain() {
            body.push_str(&rtf_escape(&s.texte));
            continue;
        }
        let mut ctl = String::from("{");
        if s.g {
            ctl.push_str("\\b");
        }
        if s.i {
            ctl.push_str("\\i");
        }
        if s.s {
            ctl.push_str("\\ul");
        }
        if s.b {
            ctl.push_str("\\strike");
        }
        if let Some(t) = s.taille {
            ctl.push_str(&format!("\\fs{}", t as u32 * 2));
        }
        if let Some(c) = s.couleur {
            ctl.push_str(&format!("\\cf{}", idx(c, &mut colors)));
        }
        if let Some(c) = s.surlignage {
            ctl.push_str(&format!("\\highlight{}", idx(c, &mut colors)));
        }
        ctl.push(' ');
        body.push_str(&ctl);
        body.push_str(&rtf_escape(&s.texte));
        body.push('}');
    }
    let text = plain_text(spans);
    let content = match img {
        None => body,
        Some(img) => {
            let pict = rtf_pict(img);
            match (text.is_empty(), image_first) {
                (true, _) => pict,
                (false, true) => format!("{}\\par\r\n{}", pict, body),
                (false, false) => {
                    let sep = if text.ends_with('\n') { "" } else { "\\par\r\n" };
                    format!("{}{}{}", body, sep, pict)
                }
            }
        }
    };
    let mut table = String::new();
    if !colors.is_empty() {
        table.push_str("{\\colortbl ;");
        for c in &colors {
            table.push_str(&format!("\\red{}\\green{}\\blue{};", (c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF));
        }
        table.push('}');
    }
    format!(
        "{{\\rtf1\\ansi\\ansicpg1252\\deff0\\uc1{{\\fonttbl{{\\f0\\fswiss\\fcharset0 {};}}}}{}\\f0\\fs{} {}}}",
        rtf_font_name(&font.nom),
        table,
        font.taille.clamp(6, 96) as u32 * 2,
        content
    )
}

// ---------------------------------------------------------------- HTML

pub fn html_escape(text: &str) -> String {
    let mut s = String::with_capacity(text.len() + 16);
    let mut prev_space = false;
    for ch in text.chars() {
        match ch {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\n' => s.push_str("<br>"),
            '\r' => {}
            '\t' => s.push_str("&nbsp;&nbsp;&nbsp;&nbsp;"),
            ' ' if prev_space => s.push_str("&nbsp;"),
            c => s.push(c),
        }
        prev_space = ch == ' ';
    }
    s
}

fn html_spans(spans: &[Span]) -> String {
    let mut out = String::new();
    for s in spans {
        if s.texte.is_empty() {
            continue;
        }
        let t = html_escape(&s.texte);
        if s.is_plain() {
            out.push_str(&t);
            continue;
        }
        let mut style = String::new();
        if s.g {
            style.push_str("font-weight:bold;");
        }
        if s.i {
            style.push_str("font-style:italic;");
        }
        match (s.s, s.b) {
            (true, true) => style.push_str("text-decoration:underline line-through;"),
            (true, false) => style.push_str("text-decoration:underline;"),
            (false, true) => style.push_str("text-decoration:line-through;"),
            _ => {}
        }
        if let Some(t) = s.taille {
            style.push_str(&format!("font-size:{}pt;", t));
        }
        if let Some(c) = s.couleur {
            style.push_str(&format!("color:#{:06x};", c & 0xFFFFFF));
        }
        if let Some(c) = s.surlignage {
            style.push_str(&format!("background-color:#{:06x};", c & 0xFFFFFF));
        }
        // Balises sémantiques en plus du style : mieux conservées par certains éditeurs
        let (mut open, mut close) = (String::new(), String::new());
        if s.g {
            open.push_str("<b>");
            close.insert_str(0, "</b>");
        }
        if s.i {
            open.push_str("<i>");
            close.insert_str(0, "</i>");
        }
        if s.s {
            open.push_str("<u>");
            close.insert_str(0, "</u>");
        }
        if s.b {
            open.push_str("<s>");
            close.insert_str(0, "</s>");
        }
        out.push_str(&format!("<span style=\"{}\">{}{}{}</span>", style, open, t, close));
    }
    out
}

fn css_font(name: &str) -> String {
    let n: String = name.chars().filter(|c| !matches!(c, '\'' | '"' | '<' | '>' | ';' | '&')).collect();
    let n = n.trim();
    if n.is_empty() { "Calibri".into() } else { n.to_string() }
}

/// Fragment HTML : texte mis en forme (+ balise image : fichier local ou data URI).
pub fn build_html_fragment(spans: &[Span], img: Option<(&ImageData, &str)>, image_first: bool, font: &Font) -> String {
    let body = html_spans(spans);
    let text = plain_text(spans);
    let content = match img {
        None => body,
        Some((img, src)) => {
            let tag = format!(
                "<img src=\"{}\" width=\"{}\" height=\"{}\" alt=\"\" style=\"width:{}px;height:{}px\">",
                src, img.largeur, img.hauteur, img.largeur, img.hauteur
            );
            match (text.is_empty(), image_first) {
                (true, _) => tag,
                (false, true) => format!("{}<br>{}", tag, body),
                (false, false) => {
                    let sep = if text.ends_with('\n') { "" } else { "<br>" };
                    format!("{}{}{}", body, sep, tag)
                }
            }
        }
    };
    format!(
        "<div style=\"font-family:'{}',Arial,sans-serif;font-size:{}pt\">{}</div>",
        css_font(&font.nom),
        font.taille.clamp(6, 96),
        content
    )
}

// ---------------------------------------------------------------- Lecture d'un HTML collé (navigateurs, Teams, Outlook web…)

/// Couleur CSS -> 0xRRGGBB. None : couleur absente, automatique ou non reconnue.
fn css_color(v: &str) -> Option<u32> {
    let v = v.trim().trim_end_matches("!important").trim().to_ascii_lowercase();
    if let Some(h) = v.strip_prefix('#') {
        let h: String = h.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        return match h.len() {
            3 => {
                let n = u32::from_str_radix(&h, 16).ok()?;
                let (r, g, b) = ((n >> 8) & 0xF, (n >> 4) & 0xF, n & 0xF);
                Some(((r * 17) << 16) | ((g * 17) << 8) | (b * 17))
            }
            6 | 8 => u32::from_str_radix(&h[..6], 16).ok(),
            _ => None,
        };
    }
    if let Some(inner) = v.strip_prefix("rgba(").or_else(|| v.strip_prefix("rgb(")) {
        let parts: Vec<&str> = inner.trim_end_matches(')').split([',', ' ', '/']).filter(|p| !p.is_empty()).collect();
        if parts.len() >= 3 {
            if parts.len() >= 4 {
                let a: f32 = parts[3].trim_end_matches('%').parse().unwrap_or(1.0);
                if a == 0.0 {
                    return None; // transparent
                }
            }
            let c = |s: &str| -> u32 {
                if let Some(p) = s.strip_suffix('%') {
                    (p.parse::<f32>().unwrap_or(0.0) * 2.55).round().clamp(0.0, 255.0) as u32
                } else {
                    s.parse::<f32>().unwrap_or(0.0).round().clamp(0.0, 255.0) as u32
                }
            };
            return Some(c(parts[0]) << 16 | c(parts[1]) << 8 | c(parts[2]));
        }
        return None;
    }
    let named = [
        ("red", 0xFF0000), ("darkred", 0x8B0000), ("maroon", 0x800000), ("green", 0x008000), ("darkgreen", 0x006400),
        ("lime", 0x00FF00), ("blue", 0x0000FF), ("navy", 0x000080), ("darkblue", 0x00008B), ("yellow", 0xFFFF00),
        ("orange", 0xFFA500), ("purple", 0x800080), ("fuchsia", 0xFF00FF), ("magenta", 0xFF00FF), ("aqua", 0x00FFFF),
        ("cyan", 0x00FFFF), ("teal", 0x008080), ("olive", 0x808000), ("gray", 0x808080), ("grey", 0x808080),
        ("silver", 0xC0C0C0), ("lightgray", 0xD3D3D3), ("lightgrey", 0xD3D3D3), ("pink", 0xFFC0CB), ("brown", 0xA52A2A),
        ("white", 0xFFFFFF), ("black", 0x000000),
    ];
    named.iter().find(|(n, _)| *n == v).map(|(_, c)| *c)
}

/// Taille CSS -> points.
fn css_size(v: &str) -> Option<u16> {
    let v = v.trim().to_ascii_lowercase();
    let num = |s: &str| s.trim().parse::<f32>().ok();
    let pt = if let Some(p) = v.strip_suffix("pt") {
        num(p)?
    } else if let Some(p) = v.strip_suffix("px") {
        num(p)? * 0.75
    } else if let Some(p) = v.strip_suffix("rem").or_else(|| v.strip_suffix("em")) {
        num(p)? * 12.0
    } else {
        match v.as_str() {
            "xx-small" => 7.0,
            "x-small" => 7.5,
            "small" => 10.0,
            "medium" => 12.0,
            "large" => 13.5,
            "x-large" => 18.0,
            "xx-large" => 24.0,
            _ => return None,
        }
    };
    if pt <= 0.0 {
        return None;
    }
    Some((pt.round() as u16).clamp(6, 72))
}

/// <font size="1..7"> -> points.
fn font_tag_size(v: &str) -> Option<u16> {
    match v.trim() {
        "1" => Some(8),
        "2" => Some(10),
        "3" => Some(12),
        "4" => Some(14),
        "5" => Some(18),
        "6" => Some(24),
        "7" => Some(36),
        _ => None,
    }
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        rest = &rest[p..];
        let end = rest[1..].find(|c: char| c == ';' || c == '&' || c.is_whitespace()).map(|e| e + 1);
        match end {
            Some(e) if rest.as_bytes().get(e) == Some(&b';') && e <= 12 => {
                let name = &rest[1..e];
                let ch: Option<String> = if let Some(n) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                    u32::from_str_radix(n, 16).ok().and_then(char::from_u32).map(|c| c.to_string())
                } else if let Some(n) = name.strip_prefix('#') {
                    n.parse::<u32>().ok().and_then(char::from_u32).map(|c| c.to_string())
                } else {
                    let t = match name {
                        "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", "nbsp" => "\u{a0}",
                        "eacute" => "é", "egrave" => "è", "ecirc" => "ê", "euml" => "ë", "agrave" => "à", "acirc" => "â",
                        "ccedil" => "ç", "ocirc" => "ô", "ouml" => "ö", "ucirc" => "û", "ugrave" => "ù", "uuml" => "ü",
                        "icirc" => "î", "iuml" => "ï", "Eacute" => "É", "Egrave" => "È", "Agrave" => "À", "Ccedil" => "Ç",
                        "laquo" => "«", "raquo" => "»", "hellip" => "…", "ndash" => "–", "mdash" => "—", "rsquo" => "’",
                        "lsquo" => "‘", "ldquo" => "“", "rdquo" => "”", "euro" => "€", "deg" => "°", "copy" => "©",
                        "reg" => "®", "middot" => "·", "bull" => "•", "oelig" => "œ", "OElig" => "Œ", "aelig" => "æ",
                        "thinsp" => "\u{2009}", "ensp" => " ", "emsp" => " ",
                        _ => "",
                    };
                    if t.is_empty() { None } else { Some(t.to_string()) }
                };
                match ch {
                    Some(c) => {
                        out.push_str(&c);
                        rest = &rest[e + 1..];
                    }
                    None => {
                        out.push('&');
                        rest = &rest[1..];
                    }
                }
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Valeur d'un attribut dans le texte d'une balise ouvrante.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(p) = lower[from..].find(name) {
        let i = from + p;
        let before_ok = i == 0 || lower.as_bytes()[i - 1].is_ascii_whitespace();
        let after = lower[i + name.len()..].trim_start();
        if before_ok && after.starts_with('=') {
            let start = tag.len() - after.len() + 1;
            let v = tag[start..].trim_start();
            let (val, _) = match v.chars().next() {
                Some(q @ '"') | Some(q @ '\'') => {
                    let body = &v[1..];
                    let e = body.find(q).unwrap_or(body.len());
                    (&body[..e], 0)
                }
                _ => {
                    let e = v.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(v.len());
                    (&v[..e], 0)
                }
            };
            return Some(decode_entities(val));
        }
        from = i + name.len();
    }
    None
}

/// Applique une déclaration style="…" à un style.
fn apply_css(st: &mut Span, css: &str) {
    for decl in css.split(';') {
        let mut kv = decl.splitn(2, ':');
        let (k, v) = match (kv.next(), kv.next()) {
            (Some(k), Some(v)) => (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase()),
            _ => continue,
        };
        let v = v.trim_end_matches("!important").trim().to_string();
        match k.as_str() {
            "font-weight" => {
                st.g = match v.as_str() {
                    "bold" | "bolder" => true,
                    "normal" | "lighter" => false,
                    n => n.parse::<u32>().map(|w| w >= 600).unwrap_or(st.g),
                }
            }
            "font-style" => st.i = v.starts_with("italic") || v.starts_with("oblique"),
            "text-decoration" | "text-decoration-line" => {
                if v.contains("none") {
                    st.s = false;
                    st.b = false;
                }
                if v.contains("underline") {
                    st.s = true;
                }
                if v.contains("line-through") {
                    st.b = true;
                }
            }
            "color" => {
                if let Some(c) = css_color(&v) {
                    st.couleur = if c == 0 { None } else { Some(c) };
                }
            }
            "background-color" | "background" | "mso-highlight" => {
                let first = v.split_whitespace().next().unwrap_or("");
                match css_color(first) {
                    Some(0xFFFFFF) => st.surlignage = None,
                    Some(c) => st.surlignage = Some(c),
                    None if first == "transparent" || first == "none" || first == "initial" => st.surlignage = None,
                    None => {}
                }
            }
            "font-size" => {
                if let Some(s) = css_size(&v) {
                    st.taille = Some(s);
                }
            }
            _ => {}
        }
    }
}

/// Convertit un fragment HTML (presse-papiers « HTML Format ») en segments mis en forme.
/// Seuls les attributs restituables sont gardés ; listes en « • », cellules séparées par une tabulation.
pub fn spans_from_html(html: &str) -> Vec<Span> {
    // Partie utile : entre les marqueurs du presse-papiers, sinon le corps du document
    let frag = if let (Some(a), Some(b)) = (html.find("<!--StartFragment-->"), html.find("<!--EndFragment-->")) {
        if a < b { &html[a + 20..b] } else { html }
    } else if let Some(a) = html.to_ascii_lowercase().find("<body") {
        let rest = &html[a..];
        let s = rest.find('>').map(|p| p + 1).unwrap_or(0);
        let body = &rest[s..];
        let e = body.to_ascii_lowercase().find("</body>").unwrap_or(body.len());
        &body[..e]
    } else {
        html
    };

    let mut out: Vec<Span> = Vec::new();
    let mut stack: Vec<(String, Span)> = vec![(String::new(), Span::default())];
    let mut skip_depth: Option<String> = None;
    let mut list_num: Vec<Option<u32>> = Vec::new();

    fn last_char(out: &[Span]) -> Option<char> {
        out.iter().rev().find_map(|s| s.texte.chars().last())
    }
    fn push(out: &mut Vec<Span>, st: &Span, t: &str) {
        if t.is_empty() {
            return;
        }
        match out.last_mut() {
            Some(l) if l.same_style(st) => l.texte.push_str(t),
            _ => out.push(Span { texte: t.to_string(), ..st.clone() }),
        }
    }
    fn newline(out: &mut Vec<Span>, st: &Span) {
        if !matches!(last_char(out), None | Some('\n')) {
            push(out, st, "\n");
        }
    }

    let mut i = 0;
    let bytes = frag.as_bytes();
    while i < frag.len() {
        if bytes[i] == b'<' {
            // Commentaire
            if frag[i..].starts_with("<!--") {
                i = frag[i..].find("-->").map(|e| i + e + 3).unwrap_or(frag.len());
                continue;
            }
            let end = match frag[i..].find('>') {
                Some(e) => i + e,
                None => break,
            };
            let raw = &frag[i + 1..end];
            i = end + 1;
            let closing = raw.starts_with('/');
            let body = raw.trim_start_matches('/');
            let name: String = body
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == ':')
                .collect::<String>()
                .to_ascii_lowercase();
            if name.is_empty() {
                continue;
            }
            if let Some(sk) = &skip_depth {
                if closing && &name == sk {
                    skip_depth = None;
                }
                continue;
            }
            if !closing && matches!(name.as_str(), "style" | "script" | "head" | "title" | "xml") {
                skip_depth = Some(name);
                continue;
            }
            let top = stack.last().map(|s| s.1.clone()).unwrap_or_default();
            let block = matches!(
                name.as_str(),
                "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "tr" | "ul" | "ol" | "blockquote" | "pre" | "table" | "dl" | "dt" | "dd"
            );
            if closing {
                if name == "tr" {
                    if let Some(l) = out.last_mut() {
                        while l.texte.ends_with('\t') {
                            l.texte.pop();
                        }
                    }
                }
                if block {
                    newline(&mut out, &top);
                }
                if name == "td" || name == "th" {
                    push(&mut out, &top, "\t");
                }
                if name == "ul" || name == "ol" {
                    list_num.pop();
                }
                if let Some(pos) = stack.iter().rposition(|(n, _)| *n == name) {
                    if pos > 0 {
                        stack.truncate(pos);
                    }
                }
                continue;
            }
            // Balises sans contenu
            match name.as_str() {
                "br" => {
                    push(&mut out, &top, "\n");
                    continue;
                }
                "hr" => {
                    newline(&mut out, &top);
                    continue;
                }
                "img" | "meta" | "link" | "input" | "wbr" | "col" | "base" | "area" | "source" => continue,
                _ => {}
            }
            let mut st = top.clone();
            match name.as_str() {
                "b" | "strong" => st.g = true,
                "i" | "em" | "cite" | "dfn" | "var" => st.i = true,
                "u" | "ins" => st.s = true,
                "s" | "strike" | "del" => st.b = true,
                "mark" => st.surlignage = Some(0xFFFF00),
                "h1" => { st.g = true; st.taille = Some(24); }
                "h2" => { st.g = true; st.taille = Some(18); }
                "h3" => { st.g = true; st.taille = Some(14); }
                "h4" | "h5" | "h6" | "th" => st.g = true,
                _ => {}
            }
            if name == "font" {
                if let Some(c) = attr(body, "color").and_then(|c| css_color(&c)) {
                    st.couleur = if c == 0 { None } else { Some(c) };
                }
                if let Some(s) = attr(body, "size").and_then(|s| font_tag_size(&s)) {
                    st.taille = Some(s);
                }
            }
            if let Some(css) = attr(body, "style") {
                apply_css(&mut st, &css);
            }
            if block {
                newline(&mut out, &top);
            }
            match name.as_str() {
                "ul" => list_num.push(None),
                "ol" => list_num.push(Some(0)),
                "li" => {
                    let marker = match list_num.last_mut() {
                        Some(Some(n)) => {
                            *n += 1;
                            format!("{}. ", n)
                        }
                        _ => "• ".to_string(),
                    };
                    push(&mut out, &Span { texte: String::new(), ..top.clone() }, &marker);
                }
                _ => {}
            }
            let self_closing = body.trim_end().ends_with('/');
            if !self_closing {
                stack.push((name, st));
            }
        } else {
            let next = frag[i..].find('<').map(|p| i + p).unwrap_or(frag.len());
            if skip_depth.is_none() {
                let raw = &frag[i..next];
                let st = stack.last().map(|s| s.1.clone()).unwrap_or_default();
                let mut t = String::with_capacity(raw.len());
                let mut prev_space = matches!(last_char(&out), None | Some('\n') | Some(' ') | Some('\t'));
                for c in decode_entities(raw).chars() {
                    let c = if c == '\r' || c == '\n' || c == '\t' { ' ' } else { c };
                    if c == ' ' {
                        if !prev_space {
                            t.push(' ');
                        }
                        prev_space = true;
                    } else {
                        t.push(if c == '\u{a0}' { ' ' } else { c });
                        prev_space = false;
                    }
                }
                push(&mut out, &st, &t);
            }
            i = next;
        }
    }
    // Espaces de fin de ligne et lignes vides finales
    let mut v = normalize(out);
    for s in v.iter_mut() {
        while s.texte.contains(" \n") {
            s.texte = s.texte.replace(" \n", "\n");
        }
    }
    while let Some(last) = v.last_mut() {
        let t = last.texte.trim_end_matches(['\n', ' ']).to_string();
        if t.is_empty() {
            v.pop();
        } else {
            last.texte = t;
            break;
        }
    }
    normalize(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f() -> Font {
        Font::default()
    }

    #[test]
    fn extraction_selection() {
        let v = vec![Span::plain("Bonjour "), Span { texte: "été".into(), g: true, ..Default::default() }, Span::plain(" !")];
        let x = slice_spans(&v, 4, 10);
        assert_eq!(plain_text(&x), "our ét");
        assert!(x[1].g && x[1].texte == "ét");
        assert!(slice_spans(&v, 3, 3).is_empty());
        assert_eq!(plain_text(&slice_spans(&v, 0, 999)), "Bonjour été !");
    }

    #[test]
    fn fusion_segments() {
        let v = normalize(vec![
            Span::plain("Bon"),
            Span::plain("jour"),
            Span { texte: "".into(), g: true, ..Default::default() },
            Span { texte: " Paul".into(), g: true, ..Default::default() },
        ]);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].texte, "Bonjour");
        assert!(v[1].g);
        assert!(is_formatted(&v));
        assert!(!is_formatted(&[Span::plain("x")]));
    }

    #[test]
    fn rtf_mise_en_forme() {
        let spans = vec![
            Span::plain("Été "),
            Span { texte: "gras".into(), g: true, couleur: Some(0xC00000), ..Default::default() },
            Span { texte: " fluo".into(), surlignage: Some(0xFFFF00), taille: Some(14), s: true, ..Default::default() },
        ];
        let r = build_rtf(&spans, None, false, &Font { nom: "Arial".into(), taille: 12 });
        assert!(r.starts_with("{\\rtf1"));
        assert!(r.contains("Arial;"));
        assert!(r.contains("\\fs24 "));
        assert!(r.contains("{\\colortbl ;\\red192\\green0\\blue0;\\red255\\green255\\blue0;}"));
        assert!(r.contains("{\\b\\cf1 gras}"));
        assert!(r.contains("{\\ul\\fs28\\highlight2  fluo}"));
        assert!(r.contains("\\u201?t\\u233? "));
        assert_eq!(r.matches('{').count() - r.matches("\\{").count(), r.matches('}').count() - r.matches("\\}").count());
    }

    #[test]
    fn rtf_avec_image() {
        let img = ImageData { png: vec![0x89, 0x50], largeur: 10, hauteur: 5 };
        let r = build_rtf(&[Span::plain("a")], Some(&img), true, &f());
        assert!(r.contains("\\pngblip"));
        assert!(r.find("\\pngblip").unwrap() < r.rfind("a}").unwrap());
        assert!(r.contains("Calibri;"));
        assert!(r.contains("\\fs22 "));
    }

    #[test]
    fn html_mise_en_forme() {
        let spans = vec![
            Span::plain("a < b "),
            Span { texte: "x".into(), i: true, b: true, couleur: Some(0x0070C0), ..Default::default() },
        ];
        let h = build_html_fragment(&spans, None, false, &Font { nom: "Times New Roman".into(), taille: 12 });
        assert!(h.contains("font-family:'Times New Roman'"));
        assert!(h.contains("font-size:12pt"));
        assert!(h.contains("a &lt; b "));
        assert!(h.contains("font-style:italic;text-decoration:line-through;color:#0070c0;"));
        assert!(h.contains("<i><s>x</s></i>"));
    }

    #[test]
    fn serialisation_compacte() {
        let s = Span { texte: "x".into(), g: true, ..Default::default() };
        let j = serde_json::to_string(&s).unwrap();
        assert_eq!(j, r#"{"t":"x","gras":true}"#);
        let back: Span = serde_json::from_str(&j).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    fn variables_conservent_le_style() {
        let v = map_text(&[Span { texte: "{x}".into(), g: true, ..Default::default() }], |t| t.replace("{x}", "42"));
        assert_eq!(v[0].texte, "42");
        assert!(v[0].g);
    }

    #[test]
    fn html_colle_navigateur() {
        let h = "Version:0.9\r\n<html><body><!--StartFragment--><p>Bonjour <b>Paul</b>, <span style=\"color:rgb(192, 0, 0); background-color:#ffff00\">urgent</span>&nbsp;!</p><ul><li>un</li><li><i>deux</i></li></ul><!--EndFragment--></body></html>";
        let v = spans_from_html(h);
        assert_eq!(plain_text(&v), "Bonjour Paul, urgent !\n• un\n• deux");
        assert!(v.iter().any(|s| s.texte == "Paul" && s.g));
        assert!(v.iter().any(|s| s.texte == "urgent" && s.couleur == Some(0xC00000) && s.surlignage == Some(0xFFFF00)));
        assert!(v.iter().any(|s| s.texte == "deux" && s.i));
    }

    #[test]
    fn html_word_et_entites() {
        let h = "<html><head><style>p{color:red}</style></head><body><!--[if gte mso 9]><xml>x</xml><![endif]--><p class=MsoNormal><span style='font-size:14.0pt;font-family:Calibri'>Caf&eacute; <u>soulign&#233;</u><o:p></o:p></span></p><p>Fin&amp;co</p></body></html>";
        let v = spans_from_html(h);
        assert_eq!(plain_text(&v), "Café souligné\nFin&co");
        assert!(v.iter().any(|s| s.texte == "souligné" && s.s && s.taille == Some(14)));
        assert!(!plain_text(&v).contains("color"));
    }

    #[test]
    fn html_liste_numerotee_et_tableau() {
        let v = spans_from_html("<ol><li>a</li><li>b</li></ol><table><tr><td>x</td><td>y</td></tr></table><font color=\"#00f\" size=5>z</font>");
        assert_eq!(plain_text(&v), "1. a\n2. b\nx\ty\nz");
        assert!(v.iter().any(|s| s.texte == "z" && s.couleur == Some(0x0000FF) && s.taille == Some(18)));
    }
}
