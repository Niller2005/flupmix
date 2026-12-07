use crate::{
    app::{MixerModel, Target},
    settings_model::SettingsModel,
    theme,
    widgets::{drag_gain, slider_thumb, wheel_delta},
};
use flupmix_core::{db, settings::MeterStyle, EngineHandle};
use gpui::{
    canvas, div, prelude::*, px, relative, rgb, Bounds, Context, Div, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Render, Window,
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

pub(crate) struct Fader {
    model: gpui::Entity<MixerModel>,
    settings: gpui::Entity<SettingsModel>,
    target: Target,
    engine: EngineHandle,
    slot: usize,
    destination: bool,
    gain: f32,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    dragging: bool,
    levels: [f32; 2],
    current_level: f32,
    holds: [f32; 2],
    hold_since: [Instant; 2],
    last: Instant,
    ticking: bool,
    visible: Rc<Cell<bool>>,
}

impl Fader {
    pub(crate) fn new(
        model: gpui::Entity<MixerModel>,
        target: Target,
        slot: usize,
        destination: bool,
        gain: f32,
        visible: Rc<Cell<bool>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let engine = model.read(cx).engine.clone();
        let settings = model.read(cx).settings.clone();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        let now = Instant::now();
        Self {
            model,
            settings,
            target,
            engine,
            slot,
            destination,
            gain,
            bounds: Rc::new(Cell::new(Bounds::default())),
            dragging: false,
            levels: [-60.; 2],
            current_level: db::MIN_DB,
            holds: [-60.; 2],
            hold_since: [now; 2],
            last: now,
            ticking: false,
            visible,
        }
    }

    fn set(&mut self, gain: f32, cx: &mut Context<Self>) {
        self.gain = gain.clamp(db::MIN_DB, db::MAX_DB);
        self.model.update(cx, |model, cx| {
            model.change(cx, |state| self.target.set_gain(state, self.gain))
        });
        cx.notify();
    }

    fn at(&mut self, y: Pixels, cx: &mut Context<Self>) {
        let snap = self.settings.read(cx).values.snap_to_zero;
        self.set(drag_gain(gain_at_y(y, self.bounds.get()), snap), cx);
    }

    fn sample(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let preferences = self.settings.read(cx).values;
        let dt = now.duration_since(self.last).as_secs_f32().min(0.1);
        self.last = now;
        let pair = if self.destination {
            self.engine.shared.meters.dests[self.slot].take()
        } else {
            self.engine.shared.meters.strips[self.slot].take()
        };
        let current_level = stereo_level_db(pair);
        let mut changed = current_level != self.current_level;
        self.current_level = current_level;
        for (i, sample) in [pair.0, pair.1].into_iter().enumerate() {
            let peak = db::gain_to_db(sample).min(12.);
            let level = peak.max(self.levels[i] - preferences.meter_fall_db_per_sec * dt);
            if (level - self.levels[i]).abs() > 0.01 {
                changed = true;
            }
            self.levels[i] = level;
            let previous = self.holds[i];
            if peak >= self.holds[i] {
                self.holds[i] = peak;
                self.hold_since[i] = now;
            } else if now.duration_since(self.hold_since[i]).as_secs_f32()
                >= preferences.peak_hold_secs
            {
                self.holds[i] = self.holds[i].max(level) - preferences.meter_fall_db_per_sec * dt;
                self.holds[i] = self.holds[i].max(level);
            }
            changed |= (previous - self.holds[i]).abs() > 0.01;
        }
        if changed {
            cx.notify();
        }
    }
}

impl Render for Fader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.ticking {
            self.ticking = true;
            let mut hz = self.settings.read(cx).values.meter_hz;
            cx.spawn_in(window, async move |this, cx| loop {
                cx.background_executor()
                    .timer(Duration::from_secs_f64(1. / f64::from(hz)))
                    .await;
                let rate = cx
                    .update(|window, cx| {
                        this.update(cx, |this, cx| {
                            if window.is_visible() && this.visible.get() {
                                this.sample(cx);
                            }
                            this.settings.read(cx).values.meter_hz
                        })
                        .ok()
                    })
                    .ok()
                    .flatten();
                if let Some(rate) = rate {
                    hz = rate;
                } else {
                    break;
                }
            })
            .detach();
        }
        let state = &self.model.read(cx).state;
        let (gain, muted) = match self.target {
            Target::Strip(id) => state.strip(id).map(|s| (s.gain_db, s.mute)),
            Target::Bus(id) => state
                .buses
                .iter()
                .find(|b| b.id == id)
                .map(|b| (b.gain_db, b.mute)),
            Target::Hardware => Some((state.hw.gain_db, state.hw.mute)),
        }
        .unwrap_or((self.gain, false));
        self.gain = gain;
        let bounds = self.bounds.clone();
        let weak_move = cx.weak_entity();
        let weak_up = cx.weak_entity();
        let thumb_y = (1. - db::pos_from_db(gain)) * METER_HEIGHT;
        let clip = self
            .holds
            .iter()
            .any(|p| *p > self.settings.read(cx).values.clip_db);
        let led = self.settings.read(cx).values.meter_style == MeterStyle::Led;
        let colors = theme::colors();
        div()
            .flex_1()
            .min_h(px(440.))
            .flex()
            .flex_col()
            .items_center()
            .justify_start()
            .gap(px(theme::SPACE_2))
            .child(
                div()
                    .h(px(16.))
                    .font_family(theme::FONT_SANS)
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(rgb(if clip {
                        colors.destructive
                    } else {
                        colors.muted_foreground
                    }))
                    .child(if clip { "■ Clip" } else { "■ Peak" }),
            )
            .child(
                div()
                    .relative()
                    .w(px(128.))
                    .h(px(416.))
                    .flex_none()
                    .child(
                        div()
                            .id("fader")
                            .group("gain-fader")
                            .relative()
                            .w(px(56.))
                            .h(px(METER_HEIGHT))
                            .top(px(18.))
                            .cursor_pointer()
                            .child(
                                canvas(
                                    move |b, _, _| bounds.set(b),
                                    move |_, _, window, _| {
                                        window.on_mouse_event(
                                            move |event: &MouseMoveEvent, phase, _, cx| {
                                                if phase.bubble() {
                                                    let _ = weak_move.update(cx, |this, cx| {
                                                        if this.dragging && event.dragging() {
                                                            this.at(event.position.y, cx);
                                                        }
                                                    });
                                                }
                                            },
                                        );
                                        window.on_mouse_event(
                                            move |_: &MouseUpEvent, phase, _, cx| {
                                                if phase.bubble() {
                                                    let _ = weak_up.update(cx, |this, cx| {
                                                        this.dragging = false;
                                                        cx.notify();
                                                    });
                                                }
                                            },
                                        );
                                    },
                                )
                                .absolute()
                                .inset_0(),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(38.))
                                    .w(px(4.))
                                    .h_full()
                                    .rounded_full()
                                    .bg(rgb(colors.muted))
                                    .child(
                                        div()
                                            .absolute()
                                            .bottom_0()
                                            .w_full()
                                            .h(relative(db::pos_from_db(gain)))
                                            .rounded_full()
                                            .bg(rgb(if muted {
                                                colors.muted_foreground
                                            } else {
                                                colors.primary
                                            })),
                                    ),
                            )
                            .children(
                                [
                                    (12., "+12"),
                                    (6., "+6"),
                                    (0., "0"),
                                    (-6., "-6"),
                                    (-20., "-20"),
                                    (-40., "-40"),
                                    (-60., "-60"),
                                ]
                                .into_iter()
                                .map(|(tick, label)| {
                                    div()
                                        .absolute()
                                        .left_0()
                                        .w(px(22.))
                                        .h(px(16.))
                                        .top(relative(1. - db::pos_from_db(tick)))
                                        .mt(px(-8.))
                                        .font_family(theme::FONT_MONO)
                                        .text_size(px(12.))
                                        .line_height(px(16.))
                                        .text_right()
                                        .text_color(rgb(if tick == 0. {
                                            colors.primary
                                        } else {
                                            colors.muted_foreground
                                        }))
                                        .child(label)
                                        .child(
                                            div()
                                                .absolute()
                                                .left(px(28.))
                                                .top(px(8.))
                                                .w(px(4.))
                                                .h(px(1.))
                                                .bg(rgb(if tick == 0. {
                                                    colors.primary
                                                } else {
                                                    colors.muted_foreground
                                                })),
                                        )
                                }),
                            )
                            .child(div().absolute().left(px(26.)).top(px(thumb_y - 14.)).child(
                                slider_thumb(20., muted, Some("M"), self.dragging, "gain-fader"),
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &gpui::MouseDownEvent, _, cx| {
                                    this.dragging = true;
                                    if ev.click_count == 2 {
                                        this.set(this.settings.read(cx).values.reset_db, cx);
                                        this.dragging = false;
                                    } else {
                                        this.at(ev.position.y, cx);
                                    }
                                    cx.stop_propagation();
                                }),
                            )
                            .on_scroll(cx.listener(|this, ev: &gpui::ScrollEvent, _, cx| {
                                let delta =
                                    wheel_delta(ev.delta.pixel_delta(px(20.)), ev.modifiers.shift);
                                if delta != 0. {
                                    let settings = this.settings.read(cx).values;
                                    let step = if ev.modifiers.shift {
                                        settings.wheel_fine_step_db
                                    } else {
                                        settings.wheel_step_db
                                    };
                                    this.set(this.gain + delta.signum() * step, cx);
                                }
                                cx.stop_propagation();
                            })),
                    )
                    .children((0..2).map(|i| {
                        let position = meter_position(self.levels[i]);
                        let peak = meter_position(self.holds[i]);
                        div()
                            .absolute()
                            .left(px(66. + i as f32 * 16.))
                            .top(px(18.))
                            .w(px(8.))
                            .h(px(METER_HEIGHT))
                            .rounded_full()
                            .overflow_hidden()
                            .when(!led, |track| track.bg(rgb(colors.muted)))
                            .children(if led {
                                led_segments(position)
                            } else {
                                bar_segments(position)
                            })
                            .when(peak > 0., |track| {
                                track.child(
                                    div()
                                        .absolute()
                                        .bottom(px((peak * (METER_HEIGHT - 2.)).round()))
                                        .w_full()
                                        .h(px(2.))
                                        .bg(rgb(if peak <= position {
                                            colors.background
                                        } else {
                                            colors.foreground
                                        })),
                                )
                            })
                    }))
                    .children([(64., "L"), (80., "R")].into_iter().map(|(x, label)| {
                        div()
                            .absolute()
                            .left(px(x))
                            .top_0()
                            .w(px(12.))
                            .h(px(16.))
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_center()
                            .font_family(theme::FONT_MONO)
                            .text_color(rgb(colors.muted_foreground))
                            .child(label)
                    }))
                    .children([0., 0.5, 0.75, 1.].into_iter().map(|position| {
                        div()
                            .absolute()
                            .left(px(96.))
                            .w(px(32.))
                            .h(px(16.))
                            .top(px(18. + (1. - position) * METER_HEIGHT - 8.))
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_center()
                            .font_family(theme::FONT_MONO)
                            .text_color(rgb(colors.muted_foreground))
                            .child(format!("{:.0}%", position * 100.))
                    }))
                    // Eight glyphs at 12px (e.g. −59.7 dB) exceed 56px; keep the same centre.
                    .child(
                        div()
                            .absolute()
                            .left(px(-4.))
                            .top(px(392.))
                            .w(px(64.))
                            .h(px(16.))
                            .font_family(theme::FONT_MONO)
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_center()
                            .whitespace_nowrap()
                            .text_color(rgb(colors.foreground))
                            .child(gain_label(gain)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(64.))
                            .top(px(392.))
                            .w(px(64.))
                            .h(px(16.))
                            .font_family(theme::FONT_MONO)
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_center()
                            .whitespace_nowrap()
                            .text_color(rgb(colors.foreground))
                            .child(gain_label(self.current_level)),
                    ),
            )
    }
}

const LED_SEGMENTS: usize = 36;
const METER_HEIGHT: f32 = 356.;

fn gain_at_y(y: Pixels, bounds: Bounds<Pixels>) -> f32 {
    let position = 1. - f32::from(y - bounds.origin.y) / f32::from(bounds.size.height).max(1.);
    db::db_from_pos(position)
}

fn stereo_level_db(pair: (f32, f32)) -> f32 {
    db::gain_to_db(pair.0.max(pair.1))
}

// The engine supplies linear peaks; retain dB decay/hold timing, then display
// normalized amplitude (not the gain fader's logarithmic position).
fn meter_position(level_db: f32) -> f32 {
    db::db_to_gain(level_db).clamp(0., 1.)
}

fn gain_label(gain: f32) -> String {
    if gain <= db::MIN_DB {
        "-inf dB".into()
    } else {
        format!("{gain:.1} dB")
    }
}

fn zone_color(position: f32) -> u32 {
    let colors = theme::colors();
    if position > 0.9 {
        colors.destructive
    } else if position >= 0.75 {
        colors.warning
    } else {
        colors.primary
    }
}

fn bar_segments(level: f32) -> Vec<Div> {
    [(0., 0.75), (0.75, 0.9), (0.9, 1.)]
        .into_iter()
        .map(|(low, high)| {
            div()
                .absolute()
                .bottom(relative(low))
                .w_full()
                .h(relative(level.clamp(low, high) - low))
                .bg(rgb(zone_color((low + high) / 2.)))
        })
        .collect()
}

fn led_segments(level: f32) -> Vec<Div> {
    (0..LED_SEGMENTS)
        .map(|k| {
            let top = (k + 1) as f32 / LED_SEGMENTS as f32;
            let color = if level >= top {
                zone_color(top)
            } else {
                theme::colors().muted
            };
            div()
                .absolute()
                .bottom(px(k as f32 * 10.))
                .w_full()
                .h(px(6.))
                .rounded(px(2.))
                .bg(rgb(color))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fader_pointer_keeps_full_track_travel_and_endpoints() {
        use gpui::{point, size};
        let bounds = Bounds::new(point(px(17.), px(135.)), size(px(56.), px(METER_HEIGHT)));
        assert_eq!(gain_at_y(px(135.), bounds), db::MAX_DB);
        assert_eq!(gain_at_y(px(491.), bounds), db::MIN_DB);
        assert_eq!(gain_at_y(px(100.), bounds), db::MAX_DB);
        assert_eq!(gain_at_y(px(520.), bounds), db::MIN_DB);
        let unity = bounds.origin.y + bounds.size.height * (1. - db::pos_from_db(0.));
        assert!(gain_at_y(unity, bounds).abs() < 0.001);
    }

    #[test]
    fn current_level_reads_louder_channel_without_gain_taper_or_peak_hold() {
        assert_eq!(gain_label(stereo_level_db((0., 0.))), "-inf dB");
        assert_eq!(gain_label(stereo_level_db((0.33, 0.75))), "-2.5 dB");
        assert_eq!(gain_label(stereo_level_db((0.95, 0.33))), "-0.4 dB");
        assert_eq!(gain_label(stereo_level_db((1., 0.))), "0.0 dB");
        assert!(stereo_level_db((0., 5.)) > 12.);
    }

    #[test]
    fn meter_uses_linear_engine_peak_not_fader_taper() {
        assert!((meter_position(db::gain_to_db(0.75)) - 0.75).abs() < 0.0001);
        assert_eq!(meter_position(db::MIN_DB), 0.);
        assert_eq!(meter_position(6.), 1.);
    }

    #[test]
    fn gain_readout_shows_silence_and_unity() {
        assert_eq!(gain_label(db::MIN_DB), "-inf dB");
        assert_eq!(gain_label(0.), "0.0 dB");
    }
}
