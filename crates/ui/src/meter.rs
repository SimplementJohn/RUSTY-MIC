//! How loud the sound is, before and after the filters, from -60 to 0 dB.

use std::time::{Duration, Instant};

use audio::Levels;
use gpui_kit::{prelude::*, *};
use win::i18n::tr;

use crate::{Model, theme};

const LOWEST: f32 = -60.;
/// Decibels in a second. Slow enough to be read.
const FALL: f32 = 30.;
const FRAME: Duration = Duration::from_millis(33);
/// Where the colours change: green, yellow, red.
type Zone = (f32, f32, fn() -> Rgba);
const ZONES: [Zone; 3] = [
    (LOWEST, -18., theme::good),
    (-18., -6., theme::warning),
    (-6., 0., theme::danger),
];

pub struct Meters {
    model: Entity<Model>,
    /// Decibels: before, after.
    shown: [f32; 2],
    is_wide: bool,
    last: Instant,
    _follow: Task<()>,
}

impl Meters {
    /// `is_wide`: bars from left to right, without numbers.
    pub fn new(model: Entity<Model>, is_wide: bool, cx: &mut Context<Self>) -> Self {
        // It ends with this view: without a window nothing asks for the levels.
        let follow = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FRAME).await;
                if this.update(cx, Self::follow).is_err() {
                    return;
                }
            }
        });
        Self {
            model,
            shown: [LOWEST; 2],
            is_wide,
            last: Instant::now(),
            _follow: follow,
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let Levels { before, after } = self.model.read(cx).levels();
        let fall = self.last.elapsed().as_secs_f32() * FALL;
        self.last = Instant::now();
        let next = [(before, self.shown[0]), (after, self.shown[1])]
            .map(|(level, shown)| dsp::decibels(level).max(shown - fall).clamp(LOWEST, 0.));
        if next != self.shown {
            self.shown = next;
            cx.notify();
        }
    }
}

/// From 0 to 1.
fn share(db: f32) -> f32 {
    ((db - LOWEST) / -LOWEST).clamp(0., 1.)
}

fn bar(level: f32, is_wide: bool) -> Div {
    let track = div()
        .relative()
        .overflow_hidden()
        .rounded(px(3.))
        .bg(theme::meter_off());
    let track = if is_wide {
        track.w_full().h(px(6.))
    } else {
        track.w(px(14.)).h_full()
    };
    track.children(ZONES.map(|(from, to, colour)| {
        let (start, end) = (share(from), share(level.min(to)));
        let part = div().absolute().bg(colour());
        let length = relative((end - start).max(0.));
        if is_wide {
            part.top_0().bottom_0().left(relative(start)).w(length)
        } else {
            part.left_0().right_0().bottom(relative(start)).h(length)
        }
    }))
}

impl Render for Meters {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let [before, after] = self.shown;
        if self.is_wide {
            return div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(bar(before, true))
                .child(bar(after, true));
        }
        let column = |name: &'static str, level: f32| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
                .w(px(44.))
                .h_full()
                .child(div().text_size(px(12.)).text_color(theme::faint()).child(name))
                .child(div().flex_1().min_h_0().child(bar(level, false)))
                .child(div().text_size(px(12.)).child(if level <= LOWEST {
                    "-∞".to_owned()
                } else {
                    format!("{level:.0}")
                }))
        };
        let scale = div()
            .relative()
            .w(px(24.))
            .h_full()
            // Beside the bars, not beside their names and numbers.
            .child(
                div()
                    .absolute()
                    .top(px(24.))
                    .bottom(px(24.))
                    .right_0()
                    .w_full()
                    .children((0..=6).map(|step| {
                        let db = 0. - 10. * step as f32;
                        div()
                            .absolute()
                            .right_0()
                            .top(relative(1. - share(db)))
                            .mt(px(-8.))
                            .text_size(px(11.))
                            .text_color(theme::faint())
                            .child(format!("{db:.0}"))
                    })),
            );
        div()
            .flex()
            .h_full()
            .child(column(tr("Avant", "Before"), before))
            .child(scale)
            .child(column(tr("Après", "After"), after))
    }
}
