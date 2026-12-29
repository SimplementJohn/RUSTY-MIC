//! What the model keeps and asks, without a device.

use std::{cell::RefCell, rc::Rc, time::Duration};

use dsp::{Kind, built_in};
// Not everything: GPUI has a `test` of its own.
use gpui_kit::{AppContext as _, Entity, TestAppContext};

use crate::{Choice, Model, ModelEvent, Settings, filters::FilterList};

fn demo(cx: &mut TestAppContext) -> (Entity<Model>, Rc<RefCell<Vec<String>>>) {
    let model = cx.new(Model::demo);
    let asked = Rc::<RefCell<Vec<String>>>::default();
    let heard = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&model, move |_, event, _| {
            if let ModelEvent::AsksFor(name) = event {
                heard.borrow_mut().push(name.clone());
            }
        })
        .detach();
    });
    (model, asked)
}

#[gpui_kit::test]
fn changes_are_never_lost_without_a_question(cx: &mut TestAppContext) {
    let (model, asked) = demo(cx);
    model.update(cx, |model, cx| {
        assert!(!model.has_changes());
        model.ask_for_preset("Podcast".into(), cx);
        assert_eq!(model.preset(), "Podcast");
        let mut filter = model.filters()[2].filter;
        filter.set(0, 7.5);
        model.set_filter(2, filter, cx);
        assert!(model.has_changes());
        model.ask_for_preset("Naturel".into(), cx);
        assert_eq!(model.preset(), "Podcast");
        assert_eq!(model.filters()[2].filter, filter);
    });
    assert_eq!(*asked.borrow(), ["Naturel"]);
    model.update(cx, |model, cx| {
        model.use_preset("Naturel", cx);
        assert!(!model.has_changes() && model.asked.is_none());
    });
}

#[gpui_kit::test]
fn the_window_says_which_microphone_to_select(cx: &mut TestAppContext) {
    let (model, _) = demo(cx);
    model.update(cx, |model, _| {
        let name = ("Rusty - Studio One".to_owned(), "(VB-Audio Virtual Cable)".to_owned());
        assert_eq!((model.output_name(), model.wanted_name()), (Some(name), None));
        let output = |model: &mut Model, name: &str| {
            if let Some(cable) = &mut model.cable {
                cable.output.name = name.to_owned();
            }
        };
        output(model, "CABLE Output (VB-Audio Virtual Cable)");
        assert_eq!(model.wanted_name().as_deref(), Some("Rusty - Studio One"));
        // A device without a name gets one again.
        output(model, "");
        assert_eq!(model.output_name(), None);
        assert_eq!(model.wanted_name().as_deref(), Some("Rusty - Studio One"));
    });
}

#[gpui_kit::test]
fn a_new_filter_stays_before_the_limiter(cx: &mut TestAppContext) {
    let (model, _) = demo(cx);
    let list = cx.new(|cx| FilterList::new(model.clone(), cx));
    let kinds = |cx: &mut TestAppContext| -> Vec<Kind> {
        model.read_with(cx, |model, _| {
            model.filters().iter().map(|slot| slot.filter.kind()).collect()
        })
    };
    list.update(cx, |list, cx| list.add(Kind::Equalizer, cx));
    assert_eq!(kinds(cx)[4..], [Kind::Equalizer, Kind::Limiter]);
    list.update(cx, |list, cx| {
        assert_eq!(list.selected(cx), Some(4));
        list.shift(false, cx);
        list.shift(false, cx);
        assert_eq!(list.selected(cx), Some(5));
    });
    assert_eq!(kinds(cx)[4..], [Kind::Limiter, Kind::Equalizer]);
    for _ in 0..8 {
        list.update(cx, |list, cx| list.remove(cx));
    }
    assert_eq!(kinds(cx), []);
    list.update(cx, |list, cx| {
        assert_eq!(list.selected(cx), None);
        list.shift(true, cx);
        list.add(Kind::Noise, cx);
        list.toggle(0, cx);
    });
    model.read_with(cx, |model, _| assert!(!model.filters()[0].on));
}

#[test]
fn settings_come_back_and_broken_ones_are_kept_aside() {
    let folder = tempfile::tempdir().unwrap();
    assert_eq!(Settings::load(folder.path()), Settings::default());
    let mut settings = Settings {
        microphone: Some("{0.0.1}.{a}".into()),
        ..Default::default()
    };
    let podcast = built_in().swap_remove(4);
    let choice = Choice {
        preset: podcast.name,
        filters: podcast.filters,
    };
    settings.choices.insert("{0.0.1}.{a}".into(), choice);
    settings.save(folder.path()).unwrap();
    assert_eq!(Settings::load(folder.path()), settings);
    std::fs::write(folder.path().join("settings.json"), "{").unwrap();
    assert_eq!(Settings::load(folder.path()), Settings::default());
    assert!(folder.path().join("settings.unreadable.json").exists());
}

/// Uses the real list of devices, but no preset of the user.
#[gpui_kit::test]
fn a_preset_is_saved_renamed_and_deleted(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let model = cx.new(|cx| Model::new(folder.path().to_owned(), None, cx));
    model.update(cx, |model, cx| {
        model.edit_filters(|slots| slots.truncate(2), cx);
        model.save_preset_as(" Ma voix ".into(), cx);
        assert_eq!(model.preset(), "Ma voix");
        assert!(!model.has_changes() && !model.is_built_in());
        model.edit_filters(|slots| slots[0].on = false, cx);
        assert!(model.has_changes());
        model.save_preset(cx);
        assert!(!model.has_changes());
        model.rename_preset("Voix".into(), cx);
        assert_eq!((model.preset(), model.presets.len()), ("Voix", 1));
        // Taken: nothing changes.
        model.rename_preset("Podcast".into(), cx);
        model.save_preset_as("voix".into(), cx);
        assert_eq!((model.preset(), model.presets.len()), ("Voix", 1));
        model.delete_preset(cx);
        assert_eq!((model.preset(), model.presets.len()), ("Comme OBS", 0));
    });
    cx.executor().advance_clock(Duration::from_secs(1));
}
