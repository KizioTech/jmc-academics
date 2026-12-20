//! Static assets embedded into the `jmc` binary so a downloaded release can
//! build a site without a checkout of the app repository.

pub const BASE_TEMPLATE: &str = include_str!("../../../../templates/base.html");
pub const NOTE_TEMPLATE: &str = include_str!("../../../../templates/note.html");
pub const HOME_TEMPLATE: &str = include_str!("../../../../templates/home.html");
pub const LIBRARY_TEMPLATE: &str = include_str!("../../../../templates/library.html");
pub const SEARCH_TEMPLATE: &str = include_str!("../../../../templates/search.html");
pub const PAGE_TEMPLATE: &str = include_str!("../../../../templates/page.html");
pub const NOT_FOUND_TEMPLATE: &str = include_str!("../../../../templates/404.html");

pub const SITE_CSS: &str = include_str!("../../../../assets/site.css");
pub const SITE_JS: &str = include_str!("../../../../assets/site.js");
pub const OG_IMAGE: &[u8] = include_bytes!("../../../../assets/og-image.jpg");
pub const LOGO_MARK_SVG: &str = include_str!("../../../../assets/logo-mark.svg");
pub const KATEX_CSS: &str = include_str!("../../../../assets/katex/katex.min.css");
pub const REDIRECTS: &str = include_str!("../../../../assets/_redirects");

macro_rules! katex_font {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!("../../../../assets/katex/fonts/", $name)) as &[u8],
        )
    };
}

/// KaTeX font files (woff2 only: modern browsers pick woff2 first, and the CSS
/// lists it ahead of the woff/ttf fallbacks).
pub const KATEX_FONTS: &[(&str, &[u8])] = &[
    katex_font!("KaTeX_AMS-Regular.woff2"),
    katex_font!("KaTeX_Caligraphic-Bold.woff2"),
    katex_font!("KaTeX_Caligraphic-Regular.woff2"),
    katex_font!("KaTeX_Fraktur-Bold.woff2"),
    katex_font!("KaTeX_Fraktur-Regular.woff2"),
    katex_font!("KaTeX_Main-Bold.woff2"),
    katex_font!("KaTeX_Main-BoldItalic.woff2"),
    katex_font!("KaTeX_Main-Italic.woff2"),
    katex_font!("KaTeX_Main-Regular.woff2"),
    katex_font!("KaTeX_Math-BoldItalic.woff2"),
    katex_font!("KaTeX_Math-Italic.woff2"),
    katex_font!("KaTeX_SansSerif-Bold.woff2"),
    katex_font!("KaTeX_SansSerif-Italic.woff2"),
    katex_font!("KaTeX_SansSerif-Regular.woff2"),
    katex_font!("KaTeX_Script-Regular.woff2"),
    katex_font!("KaTeX_Size1-Regular.woff2"),
    katex_font!("KaTeX_Size2-Regular.woff2"),
    katex_font!("KaTeX_Size3-Regular.woff2"),
    katex_font!("KaTeX_Size4-Regular.woff2"),
    katex_font!("KaTeX_Typewriter-Regular.woff2"),
];
