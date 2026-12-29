//! The windows and the icon near the clock. The program goes on without a window, until the user quits.

use std::{path::PathBuf, rc::Rc, time::Duration, time::Instant};

use gpui_kit::*;
use ui::{Condition, MainView, Model, ModelEvent, Panel, PanelEvent, UpdateEvent, UpdateState, preset_name, theme};
use win::{
    i18n::tr,
    startup,
    tray::{Event, Item, Tray},
    window,
};

use crate::{
    NAME, PROGRAM,
    arguments::{Arguments, Demo},
    mailbox::Mailbox,
};

/// What the user asks for outside of the windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    OpenWindow,
    /// The setup needs the file of this program.
    Quit,
    TogglePanel,
    /// A place in the menu of the icon.
    Pick(usize),
}

/// What an entry of the menu does.
#[derive(Clone)]
enum Action {
    Open,
    Mute,
    Preset(String),
    Startup,
    /// To the new version, or to its page.
    Update,
    CheckForUpdates,
    AutomaticUpdates,
    Floating,
    Quit,
    Nothing,
}

const WINDOW: Size<Pixels> = size(px(1060.), px(790.));
/// Between the panel and the edges of the screen.
const GAP: f32 = 12.;
/// A click on the icon takes the focus from the panel, which closes it, before the click arrives here.
const SAME_CLICK: Duration = Duration::from_millis(400);

struct Desk {
    model: Entity<Model>,
    tray: Option<Rc<Tray>>,
    actions: Vec<Action>,
    main: Option<AnyWindowHandle>,
    panel: Option<AnyWindowHandle>,
    panel_closed: Option<Instant>,
    panel_events: Option<Subscription>,
    /// The end of the program closes the windows too.
    is_leaving: bool,
    _events: Vec<Subscription>,
}

pub fn run(arguments: &Arguments, folder: PathBuf, orders: Mailbox<Order>) {
    let (demo, is_quiet) = (arguments.demo, arguments.is_quiet);
    let application = gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .with_quit_mode(if demo.is_some() {
            QuitMode::LastWindowClosed
        } else {
            QuitMode::Explicit
        });
    application.run(move |cx| {
        theme::dress(cx);
        let model = cx.new(|cx| match demo {
            Some(_) => Model::demo(cx),
            None => Model::new(folder, Some(crate::version()), cx),
        });
        let updates = model.read(cx).updates.clone();
        updates.update(cx, |updates, cx| {
            if demo == Some(Demo::Update) {
                updates.show_demo(cx);
            }
            updates.follow(cx);
        });
        let tray = demo.is_none().then(|| {
            let sender = orders.clone();
            Tray::new(NAME, move |event| {
                sender.send(match event {
                    Event::Clicked => Order::TogglePanel,
                    Event::Picked(place) => Order::Pick(place),
                });
            })
        });
        let tray = tray.flatten().map(Rc::new);
        // Without the icon, nothing would be left to open the window with.
        let is_quiet = is_quiet && tray.is_some();
        let desk = cx.new(|cx| Desk::new(model.clone(), tray, cx));
        desk.update(cx, |desk, cx| match demo {
            Some(Demo::Panel) => desk.open_panel(true, cx),
            _ if is_quiet => desk.stay_in_the_corner(cx),
            _ => desk.open_window(cx),
        });
        cx.on_app_quit(move |cx| {
            model.update(cx, |model, _| model.save_now());
            async {}
        })
        .detach();
        cx.spawn(async move |cx| {
            loop {
                let order = orders.next().await;
                desk.update(cx, |desk, cx| desk.take(order, cx));
            }
        })
        .detach();
    });
}

impl Desk {
    fn new(model: Entity<Model>, tray: Option<Rc<Tray>>, cx: &mut Context<Self>) -> Self {
        let updates = model.read(cx).updates.clone();
        let events = vec![
            cx.observe(&model, |this, _, cx| this.tell_tray(cx)),
            cx.observe(&updates, |this, _, cx| this.tell_tray(cx)),
            cx.on_window_closed({
                let this = cx.weak_entity();
                move |cx, closed| {
                    _ = this.update(cx, |this, cx| {
                        if this.main.is_some_and(|main| main.window_id() == closed) {
                            this.main = None;
                            this.stay_in_the_corner(cx);
                        }
                    });
                }
            }),
            cx.subscribe(&updates, |this, _, event, cx| match event {
                UpdateEvent::Restart(program) => {
                    let has_window = this.main.is_some_and(|main| main.update(cx, |_, _, _| ()).is_ok());
                    crate::go_on_with(program.clone(), !has_window);
                    this.quit(cx);
                }
                UpdateEvent::Says(_) => {}
            }),
            cx.subscribe(&model, |this, _, event, cx| {
                // The question needs the large window. It reads what was asked when it opens.
                if matches!(event, ModelEvent::AsksFor(_)) {
                    this.open_window(cx);
                }
            }),
        ];
        let mut desk = Self {
            model,
            tray,
            actions: vec![],
            main: None,
            panel: None,
            panel_closed: None,
            panel_events: None,
            is_leaving: false,
            _events: events,
        };
        desk.tell_tray(cx);
        desk
    }

    fn take(&mut self, order: Order, cx: &mut Context<Self>) {
        match order {
            Order::OpenWindow => self.open_window(cx),
            Order::Quit => self.quit(cx),
            Order::TogglePanel => self.toggle_panel(cx),
            Order::Pick(place) => match self.actions.get(place).cloned().unwrap_or(Action::Nothing) {
                Action::Open => self.open_window(cx),
                Action::Mute => self.model.update(cx, |model, cx| model.set_muted(!model.is_muted, cx)),
                Action::Preset(name) => self.model.update(cx, |model, cx| model.ask_for_preset(name, cx)),
                Action::Startup => {
                    if let Err(error) = startup::set(PROGRAM, "--tray", !startup::is_on(PROGRAM)) {
                        log::error!("the start with Windows does not change: {error}");
                    }
                    self.tell_tray(cx);
                }
                Action::Update => {
                    let updates = self.model.read(cx).updates.clone();
                    updates.update(cx, |updates, cx| updates.go_on(cx));
                }
                Action::CheckForUpdates => {
                    // The answer shows in the window.
                    self.open_window(cx);
                    let updates = self.model.read(cx).updates.clone();
                    updates.update(cx, |updates, cx| updates.check(true, cx));
                }
                Action::AutomaticUpdates => self.model.update(cx, |model, cx| {
                    let is_on = model.updates.read(cx).is_automatic;
                    model.set_automatic_updates(!is_on, cx);
                }),
                Action::Floating => {
                    let is_on = !self.model.read(cx).is_floating();
                    self.model.update(cx, |model, cx| model.set_floating(is_on, cx));
                    if is_on {
                        self.stay_in_the_corner(cx);
                    } else {
                        self.close_panel(cx);
                    }
                }
                Action::Quit => self.quit(cx),
                Action::Nothing => {}
            },
        }
    }

    /// The menu and the words of the icon.
    fn tell_tray(&mut self, cx: &mut Context<Self>) {
        let Some(tray) = &self.tray else { return };
        let model = self.model.read(cx);
        let entry = |text: String, is_checked: bool| Item::Entry {
            text,
            is_checked,
            is_enabled: true,
        };
        let mut lines = vec![
            (
                entry(tr("Ouvrir Rusty Mic", "Open Rusty Mic").into(), false),
                Action::Open,
            ),
            (
                entry(tr("Couper le micro", "Mute the microphone").into(), model.is_muted),
                Action::Mute,
            ),
            (Item::Line, Action::Nothing),
        ];
        let mine = model.presets.iter().map(|preset| preset.name.clone());
        for name in ui::built_in_names().into_iter().chain(mine) {
            let is_current = name == model.preset();
            lines.push((entry(preset_name(&name), is_current), Action::Preset(name)));
        }
        lines.push((Item::Line, Action::Nothing));
        let starts = startup::is_on(PROGRAM);
        lines.push((
            entry(tr("Démarrer avec Windows", "Start with Windows").into(), starts),
            Action::Startup,
        ));
        lines.push((
            entry(
                tr("Mini-fenêtre toujours visible", "Small window always visible").into(),
                model.is_floating(),
            ),
            Action::Floating,
        ));
        let updates = model.updates.read(cx);
        lines.push((
            entry(
                tr("Mises à jour automatiques", "Automatic updates").into(),
                updates.is_automatic,
            ),
            Action::AutomaticUpdates,
        ));
        let (text, action) = match (updates.state(), updates.in_words()) {
            (UpdateState::Ready(_), Some(text)) => {
                (format!("{text} : {}", tr("redémarrer", "restart")), Action::Update)
            }
            (UpdateState::Available(_), Some(text)) => (text, Action::Update),
            (UpdateState::Downloading { .. }, Some(text)) => (text, Action::Nothing),
            _ => (
                tr("Rechercher une mise à jour", "Check for updates").to_owned(),
                Action::CheckForUpdates,
            ),
        };
        lines.push((entry(text, false), action));
        lines.push((Item::Line, Action::Nothing));
        lines.push((entry(tr("Quitter", "Quit").into(), false), Action::Quit));
        let (items, actions) = lines.into_iter().unzip();
        tray.set_menu(items);
        self.actions = actions;
        let state = match model.condition() {
            _ if model.is_muted => tr("micro coupé", "muted"),
            Condition::Works | Condition::Demo => tr("actif", "active"),
            Condition::Starting => tr("démarrage", "starting"),
            Condition::NoMicrophone => tr("micro introuvable", "no microphone"),
            Condition::NoCable => tr("micro virtuel absent", "no virtual microphone"),
            Condition::Waits(_) => tr("en attente du micro", "waiting for the microphone"),
        };
        tray.set_tip(&format!("{NAME} : {state}\n{}", preset_name(model.preset())));
    }

    fn open_window(&mut self, cx: &mut Context<Self>) {
        self.close_panel(cx);
        if let Some(main) = self.main {
            let hwnd = main.update(cx, |_, window, _| window::hwnd(window));
            if let Ok(hwnd) = hwnd {
                // Windows calls GPUI back in this: no update may be running.
                cx.spawn(async move |_, _| window::bring_to_front(hwnd)).detach();
                return;
            }
        }
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, WINDOW, cx)),
            titlebar: Some(TitlebarOptions {
                title: Some(format!("{NAME} {}", crate::version()).into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(900.), px(600.))),
            app_id: Some("rusty-mic".into()),
            ..Default::default()
        };
        let is_demo = self.model.read(cx).condition() == Condition::Demo;
        let model = self.model.clone();
        let opened = open_window(options, cx, move |window, cx| {
            cx.new(|cx| MainView::new(model, window, cx))
        });
        cx.spawn(async move |this, cx| match opened.await {
            Ok((window, view)) => {
                if is_demo {
                    // One with settings, for the pictures.
                    let filters = view.read_with(cx, |view, _| view.filter_list().clone());
                    filters.update(cx, |filters, cx| filters.select(3, cx));
                }
                _ = this.update(cx, |this, _| this.main = Some(window));
                if let Ok(hwnd) = window.update(cx, |_, window, _| window::hwnd(window)) {
                    window::set_app_icon(hwnd);
                    window::set_dark_title(hwnd, true);
                    window::bring_to_front(hwnd);
                }
            }
            Err(error) => log::error!("the window does not open: {error:#}"),
        })
        .detach();
    }

    fn quit(&mut self, cx: &mut Context<Self>) {
        self.is_leaving = true;
        cx.quit();
    }

    /// The small window takes the place of the large one, unless the user does not want it.
    fn stay_in_the_corner(&mut self, cx: &mut Context<Self>) {
        let has_panel = self.panel.is_some();
        if self.tray.is_some() && !self.is_leaving && !has_panel && self.model.read(cx).is_floating() {
            self.open_panel(false, cx);
        }
    }

    fn close_panel(&mut self, cx: &mut Context<Self>) {
        if let Some(panel) = self.panel.take() {
            self.panel_closed = Some(Instant::now());
            // It may be the one that runs now.
            cx.defer(move |cx| _ = panel.update(cx, |_, window, _| window.remove_window()));
        }
    }

    fn toggle_panel(&mut self, cx: &mut Context<Self>) {
        if self.panel.is_some() {
            self.close_panel(cx);
            return;
        }
        if self.panel_closed.is_some_and(|closed| closed.elapsed() < SAME_CLICK) {
            return;
        }
        self.open_panel(true, cx);
    }

    /// `is_asked`: by a click. It else must not take the keyboard from the program the user works in.
    fn open_panel(&mut self, is_asked: bool, cx: &mut Context<Self>) {
        let [_, _, right, bottom] = window::work_area().unwrap_or([0., 0., 1280., 720.]);
        let place = point(
            px(right - GAP) - Panel::SIZE.width,
            px(bottom - GAP) - Panel::SIZE.height,
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(place, Panel::SIZE))),
            titlebar: None,
            kind: WindowKind::PopUp,
            focus: is_asked,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        };
        let model = self.model.clone();
        let opened = open_window(options, cx, move |window, cx| {
            cx.new(|cx| Panel::new(model, window, cx))
        });
        cx.spawn(async move |this, cx| {
            let (panel, view) = match opened.await {
                Ok(opened) => opened,
                Err(error) => return log::error!("the panel does not open: {error:#}"),
            };
            _ = this.update(cx, |this, cx| {
                this.panel = Some(panel);
                let events = cx.subscribe(&view, |this, _, event, cx| match event {
                    PanelEvent::WantsWindow => this.open_window(cx),
                    PanelEvent::Left if this.model.read(cx).is_floating() => {}
                    PanelEvent::Left | PanelEvent::Hides => this.close_panel(cx),
                });
                this.panel_events = Some(events);
            });
            let hwnd = panel.update(cx, |_, window, _| window::hwnd(window));
            if let Ok(hwnd) = hwnd {
                window::set_round_corners(hwnd);
                if is_asked {
                    window::bring_to_front(hwnd);
                }
            }
        })
        .detach();
    }
}
