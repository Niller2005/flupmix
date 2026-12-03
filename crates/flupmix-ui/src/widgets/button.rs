use crate::theme;
use gpui::{div, prelude::*, px, rgb, Div, ElementId, Stateful};

pub(crate) fn button(
    id: impl Into<ElementId>,
    label: impl Into<gpui::SharedString>,
    active: bool,
) -> Stateful<Div> {
    tone_button(id, label, active, theme::colors().primary)
}

pub(crate) fn tone_button(
    id: impl Into<ElementId>,
    label: impl Into<gpui::SharedString>,
    active: bool,
    color: u32,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h_8()
        .px(px(theme::SPACE_3))
        .rounded(px(theme::RADIUS))
        .border_1()
        .border_color(rgb(if active {
            color
        } else {
            theme::colors().border
        }))
        .bg(if active {
            theme::soft(color)
        } else {
            rgb(theme::colors().card)
        })
        .text_color(rgb(if active {
            color
        } else {
            theme::colors().foreground
        }))
        .text_xs()
        .font_family(theme::FONT_MONO)
        .cursor_pointer()
        .hover(move |s| {
            if active {
                s
            } else {
                s.bg(rgb(theme::hover()))
            }
        })
        .child(label.into())
}
