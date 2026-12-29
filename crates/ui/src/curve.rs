//! The sound of the last seconds as a curve, green, yellow and red as it gets louder, from -60 to 0 dB.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use audio::Levels;
use gpui_kit::{prelude::*, *};
use win::i18n::tr;

use crate::{Condition, Model, icons, info, theme};

const LOWEST: f32 = -60.;
/// Decibels in a second. Slow enough to be read.
const FALL: f32 = 45.;
/// How long the loudest sound counts for the advice.
const REMEMBER: Duration = Duration::from_secs(4);
const FRAME: Duration = Duration::from_millis(33);
/// About eight seconds.
const LENGTH: usize = 240;
/// Where the colours change: green, yellow, red.
type Zone = (f32, f32, fn() -> Rgba);
const ZONES: [Zone; 3] = [
    (LOWEST, -18., theme::good),
    (-18., -6., theme::warning),
    (-6., 0., theme::danger),
];

/// Decibels: before the filters, after them.
type Point2 = [f32; 2];

pub struct Curve {
    model: Entity<Model>,
    /// The newest last. Always `LENGTH` of them.
    past: VecDeque<Point2>,
    is_small: bool,
    /// Of the microphone, for the advice.
    loudest: (f32, Instant),
    last: Instant,
    _follow: Task<()>,
}

/// Made up, like somebody who speaks: for the pictures.
fn speech(step: usize) -> Point2 {
    let time = step as f32 * 0.21;
    let word = (time * 0.37).sin() * 0.6 + (time * 0.113 + 1.).sin() * 0.5;
    let voice = (time * 1.9).sin() * 5. + (time * 3.1).cos() * 3.;
    let before = if word > -0.25 {
        -14. + word * 9. + voice
    } else {
        -47. + voice * 0.3
    };
    let after = if word > -0.25 {
        (before - 1.).min(-7. + voice * 0.1)
    } else {
        -58.
    };
    [before, after].map(|level| level.clamp(LOWEST, 0.))
}

impl Curve {
    /// `is_small`: for the small window, without the scale and the words.
    pub fn new(model: Entity<Model>, is_small: bool, cx: &mut Context<Self>) -> Self {
        // It ends with this view: without a window nothing asks for the levels.
        let follow = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FRAME).await;
                if this.update(cx, Self::follow).is_err() {
                    return;
                }
            }
        });
        let is_demo = model.read(cx).condition() == Condition::Demo;
        let past = (0..LENGTH).map(|step| if is_demo { speech(step) } else { [LOWEST; 2] });
        Self {
            model,
            past: past.collect(),
            is_small,
            loudest: (if is_demo { -9. } else { LOWEST }, Instant::now()),
            last: Instant::now(),
            _follow: follow,
        }
    }

    fn shown(&self) -> Point2 {
        self.past.back().copied().unwrap_or([LOWEST; 2])
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if model.condition() == Condition::Demo {
            return;
        }
        let Levels { before, after } = model.levels();
        let fall = self.last.elapsed().as_secs_f32() * FALL;
        self.last = Instant::now();
        let shown = self.shown();
        let next = [(before, shown[0]), (after, shown[1])]
            .map(|(level, shown)| dsp::decibels(level).max(shown - fall).clamp(LOWEST, 0.));
        if next[0] >= self.loudest.0 || self.loudest.1.elapsed() > REMEMBER {
            self.loudest = (next[0], Instant::now());
        }
        // A flat line does not move: nothing to draw again.
        let was_flat = self.past.iter().all(|point| *point == next);
        self.past.pop_front();
        self.past.push_back(next);
        if !was_flat {
            cx.notify();
        }
    }

    fn drawing(&self) -> impl IntoElement + use<> {
        let past: Vec<Point2> = self.past.iter().copied().collect();
        canvas(|_, _, _| (), move |bounds, (), window, _| paint(&past, bounds, window)).size_full()
    }
}

/// The line through the points, and with `closes` the area below it.
fn path(past: &[Point2], which: usize, bounds: Bounds<Pixels>, closes: bool) -> Option<Path> {
    let step = bounds.size.width / (past.len().max(2) - 1) as f32;
    let place = |index: usize| {
        let height = bounds.size.height * share(past[index][which]);
        point(bounds.left() + step * index as f32, bounds.bottom() - height)
    };
    let mut builder = if closes {
        PathBuilder::fill()
    } else {
        PathBuilder::stroke(px(1.6))
    };
    if closes {
        builder.move_to(point(bounds.left(), bounds.bottom()));
        builder.line_to(place(0));
    } else {
        builder.move_to(place(0));
    }
    for index in 1..past.len() {
        builder.line_to(place(index));
    }
    if closes {
        builder.line_to(point(bounds.right(), bounds.bottom()));
        builder.close();
    }
    builder.build().ok()
}

fn paint(past: &[Point2], bounds: Bounds<Pixels>, window: &mut Window) {
    let faded = |colour: Rgba, share: f32| Rgba { a: share, ..colour };
    // Behind: the microphone as it is.
    if let Some(before) = path(past, 0, bounds, true) {
        window.paint_path(before, faded(theme::faint(), 0.16));
    }
    let (Some(area), Some(line)) = (path(past, 1, bounds, true), path(past, 1, bounds, false)) else {
        return;
    };
    // The same drawing three times, each time through a slit of one colour.
    for (from, to, colour) in ZONES {
        let top = bounds.bottom() - bounds.size.height * share(to);
        let bottom = bounds.bottom() - bounds.size.height * share(from);
        let slit = Bounds::from_corners(point(bounds.left(), top), point(bounds.right(), bottom));
        window.with_content_mask(Some(ContentMask { bounds: slit }), |window| {
            window.paint_path(area.clone(), faded(colour(), 0.38));
            window.paint_path(line.clone(), colour());
        });
    }
}

fn colour_of(level: f32) -> Rgba {
    let zone = ZONES.iter().find(|(_, to, _)| level <= *to);
    zone.map_or_else(theme::danger, |(_, _, colour)| colour())
}

fn written(level: f32) -> String {
    if level <= LOWEST {
        "-∞".to_owned()
    } else {
        // No "-0".
        format!("{:.0}", level.round() + 0.)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Advice {
    Speak,
    Low,
    Good,
    Loud,
}

/// Of the loudest sound of the last seconds, in decibels.
fn advice(loudest: f32) -> Advice {
    match loudest {
        db if db > -3. => Advice::Loud,
        db if db > -30. => Advice::Good,
        db if db > -42. => Advice::Low,
        _ => Advice::Speak,
    }
}

impl Advice {
    /// A word, its colour, and what to do.
    fn in_words(self) -> (&'static str, Rgba, &'static str) {
        match self {
            Self::Speak => (
                tr("Parlez…", "Speak…"),
                theme::faint(),
                tr("Parlez pour vérifier le niveau", "Speak to check the level"),
            ),
            Self::Low => (
                tr("Trop bas", "Too low"),
                theme::warning(),
                tr(
                    "Rapprochez-vous, ou montez le micro dans les paramètres de son de Windows",
                    "Come closer, or turn the microphone up in the sound settings of Windows",
                ),
            ),
            Self::Good => (
                tr("Bon niveau", "Good level"),
                theme::good(),
                tr("Rien à changer", "Nothing to change"),
            ),
            Self::Loud => (
                tr("Trop fort", "Too loud"),
                theme::danger(),
                tr(
                    "Éloignez-vous, ou baissez le micro dans les paramètres de son de Windows",
                    "Move away, or turn the microphone down in the sound settings of Windows",
                ),
            ),
        }
    }
}

/// From 0 to 1.
fn share(db: f32) -> f32 {
    ((db - LOWEST) / -LOWEST).clamp(0., 1.)
}

impl Render for Curve {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let [before, after] = self.shown();
        let line = |db: f32| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(relative(1. - share(db)))
                .h(px(1.))
                .bg(theme::card_border())
        };
        let graph = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .rounded(px(6.))
            .bg(theme::field())
            .children([-6., -18., -40.].map(line))
            .child(div().absolute().inset_0().child(self.drawing()));
        let number = |level: f32, size: f32| {
            div()
                .flex()
                .items_baseline()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(size))
                        .line_height(px(size * 1.15))
                        .font_weight(FontWeight::BOLD)
                        .text_color(colour_of(level))
                        .child(written(level)),
                )
                .child(div().text_size(px(12.)).text_color(theme::faint()).child("dB"))
        };
        if self.is_small {
            return div().flex().items_center().gap(px(10.)).h(px(58.)).child(graph).child(
                div()
                    .flex()
                    .flex_none()
                    .justify_end()
                    .w(px(56.))
                    .child(number(after, 22.)),
            );
        }
        let scale = div()
            .relative()
            .flex_none()
            .w(px(26.))
            .h_full()
            .children([0., -6., -18., -40., -60.].map(|db: f32| {
                // Inside, also at both ends.
                let shift = -14. * (1. - share(db));
                div()
                    .absolute()
                    .right_0()
                    .top(relative(1. - share(db)))
                    .mt(px(shift))
                    .text_size(px(10.))
                    .line_height(px(14.))
                    .text_color(theme::faint())
                    .child(format!("{db:.0}"))
            }));
        let (word, colour, tip) = advice(self.loudest.0).in_words();
        let side = div()
            .flex()
            .flex_col()
            .flex_none()
            .justify_between()
            .w(px(150.))
            .h_full()
            .child(
                div()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .text_size(px(12.))
                            .text_color(theme::faint())
                            .child(tr("Votre voix filtrée", "Your filtered voice"))
                            .child(info(
                                "about-curve",
                                tr(
                                    "La courbe montre les 8 dernières secondes. Vert : bien. Jaune : fort. Rouge : trop \
                                     fort. En gris derrière : votre micro avant les filtres.",
                                    "The curve shows the last 8 seconds. Green: good. Yellow: loud. Red: too loud. In \
                                     grey behind it: your microphone before the filters.",
                                ),
                            )),
                    )
                    .child(number(after, 34.)),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme::faint())
                    .child(format!("{} : {} dB", tr("Micro brut", "Microphone"), written(before))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_color(colour)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(icons::gauge())
                    .child(word)
                    .child(info("about-level", tip)),
            );
        div()
            .flex()
            .gap(px(8.))
            .h(px(118.))
            .child(scale)
            .child(graph)
            .child(div().w(px(6.)))
            .child(side)
    }
}

#[cfg(test)]
mod tests {
    // Not the one of GPUI.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn the_advice_follows_the_loudest_sound() {
        let all = [-60., -35., -12., -1.].map(advice);
        assert_eq!(all, [Advice::Speak, Advice::Low, Advice::Good, Advice::Loud]);
    }

    #[test]
    fn the_colour_and_the_number_follow_the_level() {
        assert_eq!(
            [-30., -10., -2.].map(colour_of),
            [theme::good(), theme::warning(), theme::danger()]
        );
        assert_eq!([-60., -14.4, -0.2].map(written), ["-∞", "-14", "0"]);
    }
}
