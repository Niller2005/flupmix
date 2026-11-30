//! Sidebar and header building blocks for the flup dashboard shell.

use crate::theme;
use gpui::{div, prelude::*, px, rgb, rgba, Div, ElementId, SharedString, Stateful};

/// Keyboard hint chip, e.g. `Ctrl 1`.
pub(crate) fn kbd(text: impl Into<SharedString>) -> Div {
    div()
        .px_1p5()
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(theme::colors().border))
        .bg(rgb(theme::colors().muted))
        .font_family(theme::FONT_MONO)
        .text_size(px(10.))
        .text_color(rgb(theme::colors().muted_foreground))
        .child(text.into())
}

/// Segmented tab: label plus keyboard hint. The active tab is a raised, bordered chip.
pub(crate) fn seg_tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    hint: &'static str,
    active: bool,
) -> Stateful<Div> {
    let colors = theme::colors();
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .h(px(32.))
        .px_3()
        .rounded(px(6.))
        .bg(if active {
            rgb(colors.secondary)
        } else {
            rgba(0)
        })
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(rgb(if active {
            colors.foreground
        } else {
            colors.muted_foreground
        }))
        .cursor_pointer()
        .hover(move |s| s.text_color(rgb(colors.foreground)))
        .child(label.into())
        .child(kbd(hint))
}
