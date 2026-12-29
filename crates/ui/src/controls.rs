//! The settings of one filter: a slider and a number for each.

use dsp::{Detection, Filter, Param, Unit};
use gpui_kit::{
    component::{
        button::{Button, ButtonVariants as _},
        input::{InputEvent, InputState, NumberInput, NumberInputEvent, StepAction},
        menu::{DropdownMenu as _, PopupMenuItem},
        slider::{Slider, SliderEvent, SliderState},
    },
    prelude::*,
    *,
};
use win::i18n::tr;

use crate::{Model, ModelEvent, theme};

struct Control {
    param: Param,
    slider: Entity<SliderState>,
    number: Entity<InputState>,
    _events: [Subscription; 3],
}

/// Shows the filter at one place of the chain.
pub struct Controls {
    model: Entity<Model>,
    index: Option<usize>,
    controls: Vec<Control>,
    _replaced: Subscription,
}

/// As the user reads and types it. The unit stands beside it.
fn written(value: f32, unit: Unit) -> String {
    let text = match unit {
        Unit::Milliseconds => format!("{value:.0}"),
        Unit::Decibels | Unit::Ratio => format!("{value:.1}"),
    };
    // No "-0.0".
    let text = if text.trim_start_matches(['-', '0', '.']).is_empty() {
        text.replace('-', "")
    } else {
        text
    };
    if win::i18n::is_french() {
        text.replace('.', ",")
    } else {
        text
    }
}

fn read(text: &str) -> Option<f32> {
    text.trim().replace(',', ".").parse().ok()
}

fn unit_name(unit: Unit) -> &'static str {
    match unit {
        Unit::Decibels => "dB",
        Unit::Milliseconds => "ms",
        Unit::Ratio => ": 1",
    }
}

impl Controls {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let replaced = cx.subscribe_in(&model, window, |this, _, event, window, cx| {
            if matches!(event, ModelEvent::Replaced) {
                this.build(window, cx);
            }
        });
        Self {
            model,
            index: None,
            controls: vec![],
            _replaced: replaced,
        }
    }

    pub fn show(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.index != index {
            self.index = index;
            self.build(window, cx);
        }
    }

    fn filter(&self, cx: &App) -> Option<Filter> {
        let slot = self.model.read(cx).filters().get(self.index?)?;
        Some(slot.filter)
    }

    fn build(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.controls.clear();
        cx.notify();
        let Some(filter) = self.filter(cx) else { return };
        for (index, param) in filter.kind().params().iter().copied().enumerate() {
            let value = filter.get(index).unwrap_or_default();
            let slider = cx.new(|_| {
                SliderState::new()
                    .min(param.min)
                    .max(param.max)
                    .step(param.step)
                    .default_value(value)
            });
            let number = cx.new(|cx| InputState::new(window, cx).default_value(written(value, param.unit)));
            let events = [
                cx.subscribe_in(&slider, window, move |this, _, event, window, cx| {
                    if let SliderEvent::Change(value) = event {
                        this.set(index, value.start(), window, cx);
                    }
                }),
                cx.subscribe_in(&number, window, move |this, number, event, window, cx| {
                    if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                        // What is no number goes back to what it was.
                        let value = read(&number.read(cx).value()).or_else(|| this.filter(cx)?.get(index));
                        this.set(index, value.unwrap_or_default(), window, cx);
                    }
                }),
                cx.subscribe_in(&number, window, move |this, _, event, window, cx| {
                    let NumberInputEvent::Step(action) = event;
                    let step = match action {
                        StepAction::Increment => param.step,
                        StepAction::Decrement => -param.step,
                    };
                    let value = this.filter(cx).and_then(|filter| filter.get(index));
                    this.set(index, value.unwrap_or_default() + step, window, cx);
                }),
            ];
            self.controls.push(Control {
                param,
                slider,
                number,
                _events: events,
            });
        }
    }

    fn set(&mut self, index: usize, value: f32, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(mut filter), Some(place), Some(control)) = (self.filter(cx), self.index, self.controls.get(index))
        else {
            return;
        };
        // Steps of 0.1 add up to numbers such as -39.600002.
        let step = control.param.step;
        filter.set(index, (value / step).round() / (1. / step).round());
        let value = filter.get(index).unwrap_or_default();
        let text = written(value, control.param.unit);
        if control.slider.read(cx).value().start() != value {
            control
                .slider
                .update(cx, |slider, cx| slider.set_value(value, window, cx));
        }
        if control.number.read(cx).value() != text {
            control
                .number
                .update(cx, |number, cx| number.set_value(text, window, cx));
        }
        self.model.update(cx, |model, cx| model.set_filter(place, filter, cx));
    }

    fn detection(&self, filter: Filter, cx: &mut Context<Self>) -> Option<Div> {
        let Filter::Expander { detection, .. } = filter else {
            return None;
        };
        let name = |detection| match detection {
            Detection::Rms => "RMS",
            Detection::Peak => tr("Crête", "Peak"),
        };
        let this = cx.weak_entity();
        let list = Button::new("detection")
            .label(name(detection))
            .dropdown_caret(true)
            .dropdown_menu(move |mut menu, _, _| {
                for choice in [Detection::Rms, Detection::Peak] {
                    let this = this.clone();
                    let item =
                        PopupMenuItem::new(name(choice))
                            .checked(choice == detection)
                            .on_click(move |_, _, cx| {
                                _ = this.update(cx, |this, cx| {
                                    let (Some(place), Some(mut filter)) = (this.index, this.filter(cx)) else {
                                        return;
                                    };
                                    if let Filter::Expander { detection, .. } = &mut filter {
                                        *detection = choice;
                                    }
                                    this.model.update(cx, |model, cx| model.set_filter(place, filter, cx));
                                    cx.notify();
                                });
                            });
                    menu = menu.item(item);
                }
                menu
            });
        Some(row(tr("Détection", "Detection")).child(list))
    }
}

fn row(name: &'static str) -> Div {
    div().flex().items_center().gap(px(14.)).min_h(px(34.)).child(
        div()
            .w(px(104.))
            .flex_none()
            .text_right()
            .text_color(theme::faint())
            .child(name),
    )
}

fn explanation(filter: Filter) -> &'static str {
    match filter {
        Filter::Noise => tr(
            "Garde la voix et enlève le reste : ventilateur, souffle, clavier. RNNoise, sans réglage. Ajoute environ 20 ms.",
            "Keeps the voice and removes the rest: fan, hiss, keyboard. RNNoise, nothing to set. Adds about 20 ms.",
        ),
        Filter::Equalizer { .. } => tr(
            "Plus ou moins de graves, de médiums et d'aigus.",
            "More or less low, middle and high tones.",
        ),
        Filter::Compressor { .. } => tr(
            "Baisse ce qui dépasse le seuil : la voix reste au même niveau.",
            "Lowers what is above the threshold: the voice stays at one level.",
        ),
        Filter::Expander { .. } => tr(
            "Baisse encore ce qui est sous le seuil : le silence devient un vrai silence.",
            "Lowers what is below the threshold even more: silence becomes real silence.",
        ),
        Filter::Limiter { .. } => tr(
            "Rien ne sort plus fort que le seuil. À garder en dernier.",
            "Nothing leaves louder than the threshold. Best kept last.",
        ),
    }
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(filter) = self.filter(cx) else {
            return div().text_color(theme::faint()).child(tr(
                "Aucun filtre. Le micro passe tel quel. Choisissez un preset, ou cliquez « Ajouter ».",
                "No filter. The microphone passes as it is. Choose a preset, or click Add.",
            ));
        };
        let (french, english) = filter.kind().name();
        let detection = self.detection(filter, cx);
        let (model, place) = (self.model.clone(), self.index.unwrap_or_default());
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr(french, english)),
                    )
                    .when(!self.controls.is_empty(), |this| {
                        this.child(
                            Button::new("defaults")
                                .ghost()
                                .label(tr("Par défaut", "Defaults"))
                                .on_click(move |_, _, cx| {
                                    model.update(cx, |model, cx| {
                                        model.edit_filters(
                                            |slots| slots[place].filter = filter.kind().default_filter(),
                                            cx,
                                        );
                                    });
                                }),
                        )
                    }),
            )
            .child(div().pb(px(8.)).text_color(theme::faint()).child(explanation(filter)))
            .children(self.controls.iter().map(|control| {
                let name = tr(control.param.name.0, control.param.name.1);
                row(name)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(80.))
                            .child(Slider::new(&control.slider).accessibility_label(name)),
                    )
                    .child(
                        div().w(px(130.)).flex_none().child(
                            NumberInput::new(&control.number)
                                .accessibility_label(name)
                                .suffix(div().text_color(theme::faint()).child(unit_name(control.param.unit))),
                        ),
                    )
            }))
            .children(detection)
    }
}

#[cfg(test)]
mod tests {
    // Not the one of GPUI.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn numbers_are_read_as_they_are_written() {
        for is_french in [true, false] {
            win::i18n::choose(is_french);
            for (value, unit) in [(-39.6, Unit::Decibels), (100., Unit::Milliseconds), (3., Unit::Ratio)] {
                assert_eq!(read(&written(value, unit)), Some(value));
            }
        }
        assert_eq!(written(-0.04, Unit::Decibels), "0.0");
        assert_eq!(read(" -12,5 "), Some(-12.5));
        assert_eq!(read("fort"), None);
    }
}
