//! The app's interface font stack: the craft faces it embeds (Japanese, Georgian, Devanagari,
//! Gujarati), JetBrains Mono for monospace, and the framework's loader for every other script.
//! The stack is installed once by the shell (`embed::install`).

use std::sync::Arc;

use craft::ui::fonts::{Family, I18nScripts, SEMIBOLD, UiFonts};

/// The interface fonts configuration. Characters no face covers are looked up in the installed
/// system fonts on native; the web build has the faces its server offers instead.
pub fn ui_fonts() -> UiFonts<'static> {
    let fonts =
        UiFonts::new(&I18nScripts).craft_faces(vectorcraft_text::CRAFT_FONTS).family(Family::monospace()).family(Family::named(SEMIBOLD).weight(600));
    #[cfg(all(target_os = "macos", feature = "interface-fonts"))]
    let fonts = studio_faces(fonts);
    // The shared subset omits macOS keyboard symbols. Dialogs must render on the
    // first frame, before an on-demand system face has been discovered.
    #[cfg(all(target_os = "macos", feature = "interface-fonts"))]
    let fonts = fonts.app_face(
        "Vivid Inter",
        egui::FontData::from_static(include_bytes!("../../../assets/fonts/Inter-Regular.ttf")),
        &[craft::ui::fonts::FontRef::proportional()],
    );
    #[cfg(not(target_arch = "wasm32"))]
    {
        fonts.on_demand(Arc::new(craft::ui::fonts::SystemCandidates))
    }
    #[cfg(target_arch = "wasm32")]
    {
        // The fetcher (`BrowserFetcher`) lives in the web app and is added by the web shell's install.
        fonts.on_demand(Arc::new(craft::ui::fonts::NoCandidates)).served_faces(vectorcraft_text::SERVED_FONTS)
    }
}

/// Use the Mac's own grotesk faces. Resolve names because collection order can vary by OS release.
#[cfg(all(target_os = "macos", feature = "interface-fonts"))]
fn studio_faces(mut fonts: UiFonts<'static>) -> UiFonts<'static> {
    use craft::ui::fonts::FontRef;
    use skrifa::{MetadataProvider, raw::FileRef, string::StringId};
    use std::sync::LazyLock;

    static COLLECTION: LazyLock<Option<Vec<u8>>> = LazyLock::new(|| std::fs::read("/System/Library/Fonts/HelveticaNeue.ttc").ok());
    let Some(bytes) = COLLECTION.as_deref() else { return fonts };
    let Ok(FileRef::Collection(collection)) = FileRef::new(bytes) else { return fonts };
    for (index, face) in (0..collection.len()).filter_map(|i| Some((i, collection.get(i).ok()?))) {
        let Some(name) = face.localized_strings(StringId::POSTSCRIPT_NAME).english_or_first() else { continue };
        let name = name.to_string();
        let family = match name.as_str() {
            "HelveticaNeue" => FontRef::proportional(),
            "HelveticaNeue-Bold" => FontRef::named(SEMIBOLD),
            _ => continue,
        };
        let mut data = egui::FontData::from_static(bytes);
        data.index = index;
        fonts = fonts.app_face(&name, data, &[family]);
    }
    fonts
}

#[cfg(test)]
mod tests {
    use craft::ui::fonts::{FontRef, Sample, UiFonts, assert_covers, missing_glyphs};

    use super::*;

    const HINDI: &str = "हिन्दी क्षि त्रि क्रि प्रिंट फ़ाइल लेयर RGB 123";
    const JAPANESE: &str = "日本語の文字";

    fn embeds(script: &str) -> bool {
        vectorcraft_text::CRAFT_FONTS.iter().any(|f| f.has_script(script))
    }

    #[test]
    fn hindi_ui_covers_devanagari_from_the_craft_faces() {
        if !embeds("Deva") {
            eprintln!("skipped: built without craft-fonts (set CRAFT_FONTS_DIR to a craft-fonts checkout to run it)");
            return;
        }
        assert_covers(&ui_fonts().stack(), [Sample::new("hi", "hindi", HINDI)]);
    }

    #[test]
    fn japanese_renders_with_the_craft_fonts_without_installed_fonts() {
        if !embeds("Jpan") {
            eprintln!("skipped: built without craft-fonts (set CRAFT_FONTS_DIR to a craft-fonts checkout to run it)");
            return;
        }
        assert_covers(&ui_fonts().stack(), [Sample::new("ja", "japanese", JAPANESE)]);
    }

    #[test]
    fn the_ui_works_without_the_craft_fonts() {
        let stack = UiFonts::new(&I18nScripts).stack();
        let family = FontRef::proportional();
        assert!(missing_glyphs(&stack, &family, [Sample::new("en", "latin", "Layer 1")], false).is_empty());
        assert!(!missing_glyphs(&stack, &family, [Sample::new("ja", "japanese", JAPANESE)], false).is_empty());
    }
}
