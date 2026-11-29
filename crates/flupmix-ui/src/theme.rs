//! flup brand theme: generated tokens in `flup.rs` (dark default, light derived).
//! Fix colours in the flup-brand `tokens.json` and regenerate; never edit `flup.rs`.

use std::{
    borrow::Cow,
    sync::atomic::{AtomicU8, Ordering},
};

use flupmix_core::settings::Palette;
use gpui::App;

#[allow(dead_code)]
mod flup;

pub(crate) use flup::Colors;
pub use flup::{FONT_MONO, FONT_SANS, RADIUS};

static ACTIVE_PALETTE: AtomicU8 = AtomicU8::new(0);

static PALETTES: [Colors; 2] = [flup::DARK, flup::LIGHT];

const fn palette_index(palette: Palette) -> usize {
    match palette {
        Palette::Dark => 0,
        Palette::Light => 1,
    }
}

/// Reads the current palette without allocating or locking.
pub(crate) fn colors() -> &'static Colors {
    &PALETTES[ACTIVE_PALETTE.load(Ordering::Relaxed) as usize]
}

/// Selects a palette; the caller refreshes windows after a live change.
pub(crate) fn set_palette(palette: Palette) {
    // Only the index is shared; every palette is immutable and already initialized.
    ACTIVE_PALETTE.store(palette_index(palette) as u8, Ordering::Relaxed);
}

/// Registers the bundled Geist and Geist Mono fonts (OFL). Call once before opening a window.
pub fn load_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../../../assets/fonts/Geist-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../../../assets/fonts/Geist-SemiBold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../../../assets/fonts/Geist-Bold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../../../assets/fonts/GeistMono-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../../../assets/fonts/GeistMono-Bold.ttf").as_slice()),
    ];
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("flupmix: failed to load bundled fonts: {err:#}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_selects_matching_token_set() {
        assert_eq!(PALETTES[palette_index(Palette::Dark)], flup::DARK);
        assert_eq!(PALETTES[palette_index(Palette::Light)], flup::LIGHT);
        assert_eq!(flup::DARK.primary, 0x35ffdc);
    }
}
