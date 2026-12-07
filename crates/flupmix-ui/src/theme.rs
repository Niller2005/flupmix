//! flup brand theme: generated tokens in `flup.rs` (dark default, light derived).
//! Fix colours in the flup-brand `tokens.json` and regenerate; never edit `flup.rs`.

use std::{
    borrow::Cow,
    sync::atomic::{AtomicU8, Ordering},
};

use flupmix_core::settings::Palette;
use gpui::{rgb, rgba, App, Rgba};

#[allow(dead_code)]
mod flup;

pub(crate) use flup::Colors;
pub use flup::{
    FONT_MONO, FONT_SANS, RADIUS, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5, SPACE_6,
};

pub(crate) const RADIUS_XL: f32 = RADIUS * 1.4;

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

fn is_dark() -> bool {
    ACTIVE_PALETTE.load(Ordering::Relaxed) as usize == palette_index(Palette::Dark)
}

/// Black modal scrim: 60% in dark mode, 40% in light mode.
pub(crate) fn overlay() -> Rgba {
    rgba(if is_dark() { 0x99 } else { 0x66 })
}

/// Slider and off-switch thumb: light ink in dark mode, white in light mode.
pub(crate) fn switch_thumb() -> u32 {
    let colors = colors();
    if is_dark() {
        colors.foreground
    } else {
        colors.background
    }
}

/// Hover paints the next surface step: `popover` in dark, `secondary` in light.
pub(crate) fn hover() -> u32 {
    let colors = colors();
    if is_dark() {
        colors.popover
    } else {
        colors.secondary
    }
}

/// Soft status/selection fill: the token colour mixed over the surface, 10% dark and 5% light.
pub(crate) fn soft(color: u32) -> Rgba {
    let base = colors().card;
    let percent: u32 = if is_dark() { 10 } else { 5 };
    let channel = |shift: u32| -> u32 {
        ((((color >> shift) & 255) * percent + ((base >> shift) & 255) * (100 - percent) + 50)
            / 100)
            << shift
    };
    rgb(channel(16) | channel(8) | channel(0))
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
