//! The window that installs or uninstalls the program, page after page, as people know it from Windows.

use std::{
    io,
    process::{Command, ExitCode},
    time::Duration,
};

use gpui_kit::{prelude::*, *};
use ui::theme;
use win::{i18n::tr, install::Installation};

use crate::{NAME, setup, version};

const WIDTH: f32 = 640.;
const HEIGHT: f32 = 430.;
/// A page that only flashes looks like a fault.
const SHORTEST: Duration = Duration::from_millis(900);
const CABLE_PAGE: &str = "https://vb-audio.com/Cable/";

actions!(wizard, [NextSpot]);

const CONTEXT: &str = "Wizard";

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Welcome,
    Options,
    Installing,
    Installed {
        /// VB-CABLE is not there: no other program can hear the filtered sound.
        misses_cable: bool,
    },
    Remove,
    Removing,
    Removed {
        /// The name that the virtual microphone still has.
        kept_name: Option<String>,
    },
    Failed(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Check {
    Desktop,
    Startup,
    Launch,
}

/// What the keyboard reaches, before the button that goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Box(Check),
    CablePage,
}

struct Wizard {
    page: Page,
    /// Nothing is written: for the pictures.
    is_demo: bool,
    checked: Vec<Check>,
    at: Option<usize>,
    focus: FocusHandle,
}

/// Returns when the window is closed.
pub fn run(page: Page, is_demo: bool) -> ExitCode {
    let application = gpui_kit::application().with_quit_mode(QuitMode::LastWindowClosed);
    application.run(move |cx| {
        theme::dress(cx);
        // The root of the window takes this key for itself, before any view hears it.
        cx.bind_keys([KeyBinding::new("tab", NextSpot, Some(CONTEXT))]);
        let title = if page == Page::Remove {
            tr("Désinstallation de Rusty Mic", "Uninstall Rusty Mic")
        } else {
            tr("Installation de Rusty Mic", "Rusty Mic Setup")
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx)),
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                ..Default::default()
            }),
            is_resizable: false,
            app_id: Some("rusty-mic".into()),
            ..Default::default()
        };
        let opened = open_window(options, cx, move |window, cx| {
            let wizard = cx.new(|cx| Wizard::new(page, is_demo, cx));
            window.focus(&wizard.read(cx).focus.clone(), cx);
            let asked = wizard.clone();
            // Half an installation is worse than a second of waiting.
            window.on_window_should_close(cx, move |_, cx| !asked.read(cx).page.is_working());
            wizard
        });
        cx.spawn(async move |cx| match opened.await {
            Ok((window, _)) => {
                if let Ok(hwnd) = window.update(cx, |_, window, _| win::window::hwnd(window)) {
                    win::window::set_app_icon(hwnd);
                    win::window::set_dark_title(hwnd, true);
                }
            }
            Err(error) => {
                log::error!("the window does not open: {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    ExitCode::SUCCESS
}

impl Page {
    fn is_working(&self) -> bool {
        matches!(self, Self::Installing | Self::Removing)
    }

    fn spots(&self) -> Vec<Spot> {
        match self {
            Self::Options => vec![Spot::Box(Check::Desktop), Spot::Box(Check::Startup)],
            Self::Installed { misses_cable: true } => vec![Spot::CablePage, Spot::Box(Check::Launch)],
            Self::Installed { .. } => vec![Spot::Box(Check::Launch)],
            _ => vec![],
        }
    }

    fn title(&self) -> &'static str {
        match self {
            Self::Welcome => tr("Installer Rusty Mic", "Install Rusty Mic"),
            Self::Options => tr("Prêt à installer", "Ready to install"),
            Self::Installing => tr("Installation en cours", "Installing"),
            Self::Installed { .. } => tr("Rusty Mic est installé", "Rusty Mic is installed"),
            Self::Remove => tr("Désinstaller Rusty Mic", "Uninstall Rusty Mic"),
            Self::Removing => tr("Désinstallation en cours", "Uninstalling"),
            Self::Removed { .. } => tr("Rusty Mic est désinstallé", "Rusty Mic is uninstalled"),
            Self::Failed(_) => tr("Cela n'a pas pu se terminer", "This could not finish"),
        }
    }

    /// The button that goes on.
    fn next(&self) -> Option<&'static str> {
        Some(match self {
            Self::Welcome => tr("Suivant", "Next"),
            Self::Options => tr("Installer", "Install"),
            Self::Remove => tr("Désinstaller", "Uninstall"),
            Self::Installed { .. } | Self::Removed { .. } => tr("Terminer", "Finish"),
            Self::Failed(_) => tr("Fermer", "Close"),
            Self::Installing | Self::Removing => return None,
        })
    }

    fn texts(&self, is_demo: bool) -> Vec<String> {
        match self {
            Self::Welcome => vec![
                format!(
                    "{} {}.",
                    tr("Cet assistant installe Rusty Mic", "This wizard installs Rusty Mic"),
                    version()
                ),
                tr(
                    "Vos réglages et vos presets ne changent pas. Si Rusty Mic est déjà ouvert, il est fermé, et le micro \
                     virtuel est muet jusqu'à ce qu'il redémarre.",
                    "Your settings and your presets do not change. If Rusty Mic is open, it is closed, and the virtual \
                     microphone is silent until it starts again.",
                )
                .into(),
                tr("Cliquez sur Suivant pour continuer.", "Click Next to go on.").into(),
            ],
            Self::Options => vec![
                format!("{}\n{}", tr("Dossier :", "Folder:"), folder(is_demo)),
                tr(
                    "Pour votre compte seulement, sans droits d'administrateur. Rusty Mic sera dans le menu Démarrer et \
                     dans les applications installées de Windows, d'où vous pourrez le désinstaller.",
                    "For your account only, without administrator rights. Rusty Mic will be in the Start menu and in the \
                     installed apps of Windows, where you can uninstall it.",
                )
                .into(),
            ],
            Self::Installing => vec![
                tr(
                    "Rusty Mic est copié sur votre ordinateur...",
                    "Rusty Mic is copied to your computer...",
                )
                .into(),
            ],
            Self::Installed { misses_cable } => {
                let mut texts = vec![
                    tr(
                        "Il reste près de l'horloge, même sans fenêtre.",
                        "It stays near the clock, even without a window.",
                    )
                    .into(),
                ];
                if *misses_cable {
                    let missing = tr(
                        "Il manque le micro virtuel : VB-CABLE, un donationware de VB-Audio (www.vb-cable.com). \
                         Installez-le en administrateur, puis redémarrez Windows.",
                        "The virtual microphone is missing: VB-CABLE, a donationware by VB-Audio (www.vb-cable.com). \
                         Install it as administrator, then restart Windows.",
                    );
                    texts.push(missing.into());
                }
                texts
            }
            Self::Remove => vec![
                tr(
                    "Rusty Mic sera fermé et retiré de votre ordinateur.",
                    "Rusty Mic will be closed and removed from your computer.",
                )
                .into(),
                tr(
                    "Vos réglages et vos presets restent, dans %APPDATA%\\Rusty Mic. VB-CABLE reste installé.",
                    "Your settings and your presets stay, in %APPDATA%\\Rusty Mic. VB-CABLE stays installed.",
                )
                .into(),
                tr(
                    "Si le micro virtuel porte un nom « Rusty », Windows vous demandera votre accord pour lui rendre \
                     « CABLE Output ».",
                    "If the virtual microphone has a \"Rusty\" name, Windows will ask you before it gets \"CABLE Output\" \
                     back.",
                )
                .into(),
            ],
            Self::Removing => vec![tr("Rusty Mic est retiré...", "Rusty Mic is removed...").into()],
            Self::Removed { kept_name } => {
                let mut texts = vec![
                    tr(
                        "Vos réglages et vos presets sont toujours là, dans %APPDATA%\\Rusty Mic.",
                        "Your settings and your presets are still there, in %APPDATA%\\Rusty Mic.",
                    )
                    .into(),
                ];
                if let Some(name) = kept_name {
                    let text = tr(
                        "Le micro virtuel garde son nom « {} » : il n'a pas pu être renommé. Vous pouvez le changer dans \
                         les paramètres de son de Windows.",
                        "The virtual microphone keeps its name \"{}\": it could not be renamed. You can change it in the \
                         sound settings of Windows.",
                    );
                    texts.push(text.replace("{}", name));
                }
                texts
            }
            Self::Failed(error) => vec![error.clone()],
        }
    }
}

fn folder(is_demo: bool) -> String {
    let installed = Installation::for_user().ok().map(|installation| installation.program());
    match installed.as_deref().and_then(std::path::Path::parent) {
        Some(folder) if !is_demo => folder.display().to_string(),
        // The name of a real user is not for pictures.
        _ => r"C:\Users\Ada\AppData\Local\Programs\Rusty Mic".into(),
    }
}

impl Wizard {
    fn new(page: Page, is_demo: bool, cx: &mut Context<Self>) -> Self {
        let mut checked = vec![Check::Desktop, Check::Launch];
        // Off until the user asks for it, as somebody did who has it already.
        if !is_demo && Installation::for_user().is_ok_and(|installation| installation.starts_with_windows()) {
            checked.push(Check::Startup);
        }
        Self {
            page,
            is_demo,
            checked,
            at: None,
            focus: cx.focus_handle(),
        }
    }

    fn is_checked(&self, check: Check) -> bool {
        self.checked.contains(&check)
    }

    fn toggle(&mut self, check: Check, cx: &mut Context<Self>) {
        if self.is_checked(check) {
            self.checked.retain(|other| *other != check);
        } else {
            self.checked.push(check);
        }
        cx.notify();
    }

    fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.at = None;
        cx.notify();
    }

    fn next(&mut self, cx: &mut Context<Self>) {
        match self.page {
            Page::Welcome => self.go(Page::Options, cx),
            Page::Options => self.install(cx),
            Page::Remove => self.remove(cx),
            Page::Installed { .. } => self.finish(cx),
            Page::Removed { .. } | Page::Failed(_) => cx.quit(),
            Page::Installing | Page::Removing => {}
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if !self.page.is_working() {
            cx.quit();
        }
    }

    fn install(&mut self, cx: &mut Context<Self>) {
        self.go(Page::Installing, cx);
        let is_demo = self.is_demo;
        let (has_desktop, starts) = (self.is_checked(Check::Desktop), self.is_checked(Check::Startup));
        self.work(cx, move || {
            if is_demo {
                return Ok(Page::Installed { misses_cable: true });
            }
            setup::install_now()?;
            let installation = Installation::for_user()?;
            if has_desktop && let Err(error) = installation.add_to_desktop() {
                // The program is there all the same.
                log::warn!("no shortcut on the desktop: {error}");
            }
            installation.start_with_windows(starts)?;
            Ok(Page::Installed {
                misses_cable: matches!(audio::cable(), Ok(None)),
            })
        });
    }

    fn remove(&mut self, cx: &mut Context<Self>) {
        self.go(Page::Removing, cx);
        let is_demo = self.is_demo;
        self.work(cx, move || {
            let kept_name = if is_demo { None } else { setup::uninstall_now()? };
            Ok(Page::Removed { kept_name })
        });
    }

    fn work(&mut self, cx: &mut Context<Self>, work: impl FnOnce() -> io::Result<Page> + Send + 'static) {
        let work = cx.background_executor().spawn(async move { work() });
        let shown = cx.background_executor().timer(SHORTEST);
        cx.spawn(async move |this, cx| {
            let done = work.await;
            shown.await;
            _ = this.update(cx, |this, cx| {
                let page = done.unwrap_or_else(|error| {
                    log::error!("the setup failed: {error}");
                    Page::Failed(error.to_string())
                });
                this.go(page, cx);
            });
        })
        .detach();
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        if !self.is_demo && self.is_checked(Check::Launch) {
            let started =
                Installation::for_user().and_then(|installation| Command::new(installation.program()).spawn());
            if let Err(error) = started {
                let text = tr(
                    "Rusty Mic est installé, mais ne démarre pas :",
                    "Rusty Mic is installed, but does not start:",
                );
                return self.go(Page::Failed(format!("{text} {error}")), cx);
            }
        }
        cx.quit();
    }

    fn press(&mut self, spot: Spot, cx: &mut Context<Self>) {
        match spot {
            Spot::Box(check) => self.toggle(check, cx),
            Spot::CablePage => win::window::open_url(CABLE_PAGE),
        }
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let spots = self.page.spots();
        match event.keystroke.key.as_str() {
            "enter" => self.next(cx),
            "escape" => self.cancel(cx),
            "space" => match self.at.and_then(|at| spots.get(at)) {
                Some(spot) => self.press(*spot, cx),
                None => self.next(cx),
            },
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// After the last one, the button that goes on.
    fn next_spot(&mut self, _: &NextSpot, _: &mut Window, cx: &mut Context<Self>) {
        let next = self.at.map_or(0, |at| at + 1);
        self.at = (next < self.page.spots().len()).then_some(next);
        cx.notify();
    }

    fn spot(&self, index: usize, spot: Spot, cx: &mut Context<Self>) -> AnyElement {
        let has_keyboard = self.at == Some(index);
        let pressed = cx.listener(move |this, _: &ClickEvent, _, cx| this.press(spot, cx));
        let check = match spot {
            Spot::Box(check) => check,
            Spot::CablePage => {
                let label = tr("Ouvrir la page de VB-CABLE", "Open the page of VB-CABLE");
                let button = button("cable", label, false)
                    .when(has_keyboard, |button| button.border_color(theme::accent()))
                    .on_click(pressed);
                return div().flex().child(button).into_any_element();
            }
        };
        let label = match check {
            Check::Desktop => tr("Créer un raccourci sur le Bureau", "Make a shortcut on the desktop"),
            Check::Startup => tr(
                "Démarrer avec Windows, sans fenêtre",
                "Start with Windows, without a window",
            ),
            Check::Launch => tr("Lancer Rusty Mic", "Start Rusty Mic"),
        };
        let is_checked = self.is_checked(check);
        div()
            .id(("check", index))
            .flex()
            .gap(px(9.))
            .cursor_pointer()
            .child(
                div()
                    .flex_none()
                    .mt(px(1.))
                    .size(px(17.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(if has_keyboard {
                        theme::text()
                    } else if is_checked {
                        theme::accent()
                    } else {
                        theme::control_border()
                    })
                    .bg(if is_checked { theme::accent() } else { theme::field() })
                    .text_color(theme::accent_text())
                    .text_size(px(12.))
                    .children(is_checked.then_some("✓")),
            )
            .child(div().flex_1().min_w_0().child(label))
            .on_click(pressed)
            .into_any_element()
    }

    fn buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let back = (self.page == Page::Options).then(|| {
            button("back", tr("Précédent", "Back"), false)
                .on_click(cx.listener(|this, _, _, cx| this.go(Page::Welcome, cx)))
        });
        let has_cancel = matches!(self.page, Page::Welcome | Page::Options | Page::Remove);
        let cancel = has_cancel.then(|| {
            button("cancel", tr("Annuler", "Cancel"), false).on_click(cx.listener(|this, _, _, cx| this.cancel(cx)))
        });
        let next = self
            .page
            .next()
            .map(|label| button("next", label, true).on_click(cx.listener(|this, _, _, cx| this.next(cx))));
        div()
            .flex_none()
            .h(px(58.))
            .px(px(20.))
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.))
            .bg(theme::card())
            .border_t_1()
            .border_color(theme::card_border())
            .children(back)
            .children(next)
            .children(cancel)
    }
}

fn button(id: &'static str, label: &'static str, is_main: bool) -> Stateful<Div> {
    let (ground, hover, border, text) = if is_main {
        (
            theme::accent(),
            theme::accent_hover(),
            theme::accent(),
            theme::accent_text(),
        )
    } else {
        (
            theme::control(),
            theme::control_hover(),
            theme::control_border(),
            theme::text(),
        )
    };
    div()
        .id(id)
        .min_w(px(96.))
        .px(px(14.))
        .py(px(6.))
        .flex()
        .justify_center()
        .rounded(px(5.))
        .border_1()
        .border_color(border)
        .bg(ground)
        .text_color(text)
        .cursor_pointer()
        .hover(move |button| button.bg(hover))
        .child(label)
}

impl Render for Wizard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let side = div()
            .flex_none()
            .w(px(180.))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .bg(theme::card())
            .border_r_1()
            .border_color(theme::card_border())
            .child(img(crate::logo()).size(px(104.)))
            .child(div().text_size(px(17.)).font_weight(FontWeight::BOLD).child(NAME))
            .child(div().text_color(theme::faint()).child(format!("Version {}", version())));
        let spots: Vec<_> = self
            .page
            .spots()
            .into_iter()
            .enumerate()
            .map(|(index, spot)| self.spot(index, spot, cx))
            .collect();
        // How long it takes is not known, only that it goes on.
        let progress = self.page.is_working().then(|| {
            div()
                .relative()
                .w_full()
                .h(px(8.))
                .mt(px(8.))
                .rounded(px(4.))
                .overflow_hidden()
                .bg(theme::control())
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .h_full()
                        .w(relative(0.35))
                        .rounded(px(4.))
                        .bg(theme::accent())
                        .with_animation(
                            "progress",
                            Animation::new(Duration::from_millis(1800)).repeat(),
                            // There and back, never out of sight.
                            |bar, part| bar.left(relative(0.65 * (1. - (2. * part - 1.).abs()))),
                        ),
                )
        });
        let page = div()
            .flex_1()
            .min_w_0()
            .p(px(28.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .text_size(px(20.))
                    .line_height(px(27.))
                    .font_weight(FontWeight::BOLD)
                    .child(self.page.title()),
            )
            .children(self.page.texts(self.is_demo))
            .children(progress)
            .children(spots);
        div()
            .track_focus(&self.focus)
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::next_spot))
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::ground())
            .text_color(theme::text())
            .font_family(theme::FONT)
            .text_size(px(14.))
            .line_height(px(20.))
            .child(div().flex_1().min_h_0().flex().child(side).child(page))
            .child(self.buttons(cx))
    }
}

#[cfg(test)]
mod tests {
    // Not the one of GPUI.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn a_missing_cable_is_said_with_its_page() {
        let (with, without) = (
            Page::Installed { misses_cable: false },
            Page::Installed { misses_cable: true },
        );
        assert_eq!(with.spots(), [Spot::Box(Check::Launch)]);
        assert!(without.spots().contains(&Spot::CablePage));
        assert!(!with.texts(true).concat().contains("VB-CABLE"));
        assert!(without.texts(true).concat().contains("donationware"));
    }

    #[test]
    fn a_name_that_stays_is_said() {
        let page = |name: Option<&str>| {
            Page::Removed {
                kept_name: name.map(Into::into),
            }
            .texts(true)
            .concat()
        };
        assert!(page(Some("Rusty - Studio One")).contains("Rusty - Studio One"));
        assert!(!page(None).contains("Studio One") && page(None).contains("APPDATA"));
    }

    #[test]
    fn nothing_stops_it_halfway() {
        for page in [Page::Installing, Page::Removing] {
            assert!(page.is_working() && page.next().is_none() && page.spots().is_empty());
        }
    }
}
