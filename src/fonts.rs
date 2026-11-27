use gpui::{App, Font, FontFeatures, FontStyle, FontWeight, SharedString};
use std::borrow::Cow;
use std::path::Path;

pub const DEFAULT_EDITOR_FONT: &str = "Courier New";
pub const UI_FONT_FAMILY: &str = "Segoe UI";

/// Metadata for an installed system font usable as the editor typeface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemFontOption {
    pub name: String,
    pub regular_path: String,
    pub bold_path: Option<String>,
    pub italic_path: Option<String>,
    pub bold_italic_path: Option<String>,
    pub is_monospace: bool,
}

struct FontCandidate {
    name: &'static str,
    regular: &'static str,
    bold: Option<&'static str>,
    italic: Option<&'static str>,
    bold_italic: Option<&'static str>,
    is_monospace: bool,
}

const FONT_CANDIDATES: &[FontCandidate] = &[
    FontCandidate {
        name: "Courier New",
        regular: r"C:\Windows\Fonts\cour.ttf",
        bold: Some(r"C:\Windows\Fonts\courbd.ttf"),
        italic: Some(r"C:\Windows\Fonts\couri.ttf"),
        bold_italic: Some(r"C:\Windows\Fonts\courbi.ttf"),
        is_monospace: true,
    },
    FontCandidate {
        name: "Consolas",
        regular: r"C:\Windows\Fonts\consola.ttf",
        bold: Some(r"C:\Windows\Fonts\consolab.ttf"),
        italic: Some(r"C:\Windows\Fonts\consolai.ttf"),
        bold_italic: Some(r"C:\Windows\Fonts\consolaz.ttf"),
        is_monospace: true,
    },
    FontCandidate {
        name: "Cascadia Mono",
        regular: r"C:\Windows\Fonts\CascadiaMono.ttf",
        bold: None,
        italic: None,
        bold_italic: None,
        is_monospace: true,
    },
    FontCandidate {
        name: "Cascadia Code",
        regular: r"C:\Windows\Fonts\CascadiaCode.ttf",
        bold: None,
        italic: None,
        bold_italic: None,
        is_monospace: true,
    },
    FontCandidate {
        name: "Lucida Console",
        regular: r"C:\Windows\Fonts\lucon.ttf",
        bold: None,
        italic: None,
        bold_italic: None,
        is_monospace: true,
    },
    FontCandidate {
        name: "Segoe UI",
        regular: r"C:\Windows\Fonts\segoeui.ttf",
        bold: Some(r"C:\Windows\Fonts\segoeuib.ttf"),
        italic: Some(r"C:\Windows\Fonts\segoeuii.ttf"),
        bold_italic: Some(r"C:\Windows\Fonts\segoeuiz.ttf"),
        is_monospace: false,
    },
    FontCandidate {
        name: "Arial",
        regular: r"C:\Windows\Fonts\arial.ttf",
        bold: Some(r"C:\Windows\Fonts\arialbd.ttf"),
        italic: Some(r"C:\Windows\Fonts\ariali.ttf"),
        bold_italic: Some(r"C:\Windows\Fonts\arialbi.ttf"),
        is_monospace: false,
    },
    FontCandidate {
        name: "Georgia",
        regular: r"C:\Windows\Fonts\georgia.ttf",
        bold: Some(r"C:\Windows\Fonts\georgiab.ttf"),
        italic: Some(r"C:\Windows\Fonts\georgiai.ttf"),
        bold_italic: Some(r"C:\Windows\Fonts\georgiaz.ttf"),
        is_monospace: false,
    },
    FontCandidate {
        name: "Calibri",
        regular: r"C:\Windows\Fonts\calibri.ttf",
        bold: Some(r"C:\Windows\Fonts\calibrib.ttf"),
        italic: Some(r"C:\Windows\Fonts\calibrii.ttf"),
        bold_italic: Some(r"C:\Windows\Fonts\calibriz.ttf"),
        is_monospace: false,
    },
];

fn existing_path(path: Option<&'static str>) -> Option<String> {
    path.filter(|p| Path::new(p).is_file())
        .map(ToOwned::to_owned)
}

/// Discovers installed system fonts suitable for glass UI and editor typography.
pub fn discover_installed_fonts() -> Vec<SystemFontOption> {
    FONT_CANDIDATES
        .iter()
        .filter(|c| Path::new(c.regular).is_file())
        .map(|c| SystemFontOption {
            name: c.name.to_owned(),
            regular_path: c.regular.to_owned(),
            bold_path: existing_path(c.bold),
            italic_path: existing_path(c.italic),
            bold_italic_path: existing_path(c.bold_italic),
            is_monospace: c.is_monospace,
        })
        .collect()
}

/// Registers UI and editor font files into GPUI's `TextSystem`, returning the resolved editor font family name.
pub fn register_glass_fonts(cx: &App, editor_font_name: &str) -> String {
    let installed = discover_installed_fonts();
    let chosen = installed
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case(editor_font_name.trim()))
        .or_else(|| {
            installed
                .iter()
                .find(|f| f.name.eq_ignore_ascii_case(DEFAULT_EDITOR_FONT))
        })
        .or_else(|| installed.iter().find(|f| f.is_monospace))
        .or_else(|| installed.first())
        .cloned();

    let mut font_bytes: Vec<Cow<'static, [u8]>> = Vec::new();
    for ui_path in [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\segoeuib.ttf",
        r"C:\Windows\Fonts\arial.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(ui_path) {
            font_bytes.push(Cow::Owned(bytes));
        }
    }

    let resolved_name = if let Some(opt) = chosen {
        for path in [
            Some(opt.regular_path.as_str()),
            opt.bold_path.as_deref(),
            opt.italic_path.as_deref(),
            opt.bold_italic_path.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if let Ok(bytes) = std::fs::read(path) {
                font_bytes.push(Cow::Owned(bytes));
            }
        }
        opt.name
    } else {
        UI_FONT_FAMILY.to_owned()
    };

    if !font_bytes.is_empty() {
        let _ = cx.text_system().add_fonts(font_bytes);
    }

    resolved_name
}

pub fn ui_font(bold: bool) -> Font {
    Font {
        family: SharedString::from(UI_FONT_FAMILY),
        features: FontFeatures::default(),
        fallbacks: None,
        weight: if bold { FontWeight::SEMIBOLD } else { FontWeight::NORMAL },
        style: FontStyle::Normal,
    }
}

pub fn editor_font(family: &str, bold: bool, italic: bool) -> Font {
    Font {
        family: SharedString::from(family.to_owned()),
        features: FontFeatures::default(),
        fallbacks: None,
        weight: if bold { FontWeight::BOLD } else { FontWeight::NORMAL },
        style: if italic { FontStyle::Italic } else { FontStyle::Normal },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discover_installed_fonts_windows() {
        let fonts = discover_installed_fonts();
        if cfg!(windows) {
            assert!(!fonts.is_empty());
            assert!(fonts.iter().any(|f| f.name == DEFAULT_EDITOR_FONT));
        }
    }
}
