//! Finding a new version and putting it in place. The program never restarts by itself: somebody may be speaking.

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};

use gpui_kit::*;
use updater::{Paths, Release};
use win::{
    i18n::tr,
    install::{self, Installation},
};

const FIRST_CHECK: Duration = Duration::from_secs(5);
const EVERY: Duration = Duration::from_secs(4 * 60 * 60);
const PROGRESS_EVERY: Duration = Duration::from_millis(200);
/// The server has not said how large the file is.
const UNKNOWN: u8 = u8::MAX;

/// The texts are version numbers.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Nothing,
    Downloading {
        version: String,
        percent: Option<u8>,
    },
    /// There is a new version, that this program cannot install.
    Available(String),
    /// In place: the next start runs it.
    Ready(String),
}

impl State {
    fn version(&self) -> Option<&str> {
        match self {
            Self::Nothing => None,
            Self::Downloading { version, .. } | Self::Available(version) | Self::Ready(version) => Some(version),
        }
    }
}

pub enum UpdateEvent {
    /// The answer to somebody who asked for a check.
    Says(&'static str),
    /// Start this program in the place of the running one.
    Restart(PathBuf),
}

pub struct Updates {
    /// `None`: a demonstration or a test, which never uses the network.
    running: Option<&'static str>,
    state: State,
    is_working: bool,
    /// The strip of this version was sent away. A newer one shows it again.
    postponed: Option<String>,
    /// Without being asked.
    pub is_automatic: bool,
}

impl EventEmitter<UpdateEvent> for Updates {}

impl Updates {
    pub fn new(running: Option<&'static str>, is_automatic: bool) -> Self {
        Self {
            running,
            state: State::Nothing,
            is_working: false,
            postponed: None,
            is_automatic,
        }
    }

    /// What the strip of the window tells.
    pub fn strip(&self) -> Option<&State> {
        let is_postponed = self.postponed.is_some() && self.postponed.as_deref() == self.state.version();
        (self.state != State::Nothing && !is_postponed).then_some(&self.state)
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// In a few words, for the strip and the menu of the icon.
    pub fn in_words(&self) -> Option<String> {
        let version = self.state.version()?;
        let text = match self.state {
            State::Ready(_) => tr("La version {} est prête", "Version {} is ready"),
            State::Downloading { .. } => tr("Téléchargement de la version {}", "Downloading version {}"),
            _ => tr("La version {} est disponible", "Version {} is available"),
        };
        Some(text.replace("{}", version))
    }

    pub fn postpone(&mut self, cx: &mut Context<Self>) {
        self.postponed = self.state.version().map(Into::into);
        cx.notify();
    }

    /// A made-up version, for the pictures.
    pub fn show_demo(&mut self, cx: &mut Context<Self>) {
        self.state = State::Ready("9.9.9".into());
        cx.notify();
    }

    /// Cleans up after the last update, then looks for a new version now and then. Once, at the start of the program.
    pub fn follow(&self, cx: &mut Context<Self>) {
        let Some(running) = self.running else { return };
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move {
                    if let Ok(program) = program() {
                        updater::clean_up(&Paths::beside(&program));
                    }
                    let Ok(installation) = Installation::for_user() else {
                        return;
                    };
                    if installation.is_running()
                        && let Err(error) = installation.refresh(running)
                    {
                        log::warn!("the installation is not refreshed: {error}");
                    }
                })
                .await;
            cx.background_executor().timer(FIRST_CHECK).await;
            loop {
                let alive = this.update(cx, |this, cx| {
                    if this.is_automatic {
                        this.check(false, cx);
                    }
                });
                if alive.is_err() {
                    break;
                }
                cx.background_executor().timer(EVERY).await;
            }
        })
        .detach();
    }

    /// `asked`: by the user, who wants an answer in any case.
    pub fn check(&mut self, asked: bool, cx: &mut Context<Self>) {
        let Some(running) = self.running else { return };
        if asked {
            // The answer may be there already.
            self.postponed = None;
            cx.notify();
        }
        if self.is_working || matches!(self.state, State::Ready(_)) {
            return;
        }
        self.is_working = true;
        // The output of a compiler is not ours to change.
        let is_ours =
            updater::is_official() || Installation::for_user().is_ok_and(|installation| installation.is_running());
        let can_install = updater::has_key() && is_ours && program().is_ok();
        cx.spawn(async move |this, cx| {
            let work = cx.background_executor().spawn(async move { updater::check(running) });
            let found = match work.await {
                Ok(Some(release)) if can_install => Ok(put_in_place(release, &this, cx).await),
                Ok(Some(release)) => Ok(State::Available(release.version.to_string())),
                Ok(None) => Ok(State::Nothing),
                Err(error) => Err(error),
            };
            _ = this.update(cx, |this, cx| {
                this.is_working = false;
                match found {
                    Ok(state) => {
                        if asked && state == State::Nothing {
                            cx.emit(UpdateEvent::Says(tr(
                                "C'est la dernière version.",
                                "This is the latest version.",
                            )));
                        }
                        this.state = state;
                    }
                    // What the strip offers stays there.
                    Err(error) => {
                        log::warn!("updates cannot be checked: {error}");
                        if asked {
                            cx.emit(UpdateEvent::Says(tr(
                                "GitHub ne répond pas.",
                                "GitHub does not answer.",
                            )));
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// What the button does: starts the new version, or opens its page when this copy cannot install it.
    pub fn go_on(&self, cx: &mut Context<Self>) {
        // The page of a made-up version does not exist.
        if self.running.is_none() {
            return;
        }
        match &self.state {
            State::Ready(_) => match program() {
                Ok(program) => cx.emit(UpdateEvent::Restart(program)),
                Err(error) => log::error!("the new version does not start: {error}"),
            },
            State::Available(_) => self.open_page(),
            State::Nothing | State::Downloading { .. } => {}
        }
    }

    pub fn open_page(&self) {
        if let Some(version) = self.state.version().filter(|_| self.running.is_some()) {
            win::window::open_url(&updater::page_of(version));
        }
    }
}

fn program() -> std::io::Result<PathBuf> {
    install::updatable().ok_or_else(|| std::io::ErrorKind::Unsupported.into())
}

fn install(release: &Release, percent: &AtomicU8) -> Result<(), updater::Error> {
    let bytes = updater::download(release, &|received, total| {
        percent.store(share(received, total), Ordering::Relaxed);
    })?;
    Ok(updater::install(&Paths::beside(&program()?), &bytes)?)
}

fn share(received: u64, total: Option<u64>) -> u8 {
    match total {
        Some(total) if total > 0 => (received.saturating_mul(100) / total).min(100) as u8,
        _ => UNKNOWN,
    }
}

/// Downloads, checks and puts in place, while the strip shows how much arrived.
async fn put_in_place(release: Release, this: &WeakEntity<Updates>, cx: &mut AsyncApp) -> State {
    let version = release.version.to_string();
    let percent = Arc::new(AtomicU8::new(UNKNOWN));
    let work = cx.background_executor().spawn({
        let percent = percent.clone();
        async move { install(&release, &percent) }
    });
    // Stops when it goes, before the next state is shown.
    let _shown = {
        let (this, version) = (this.clone(), version.clone());
        cx.spawn(async move |cx| {
            loop {
                let percent = Some(percent.load(Ordering::Relaxed)).filter(|percent| *percent != UNKNOWN);
                let state = State::Downloading {
                    version: version.clone(),
                    percent,
                };
                let shown = this.update(cx, |this, cx| {
                    if this.state != state {
                        this.state = state;
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    break;
                }
                cx.background_executor().timer(PROGRESS_EVERY).await;
            }
        })
    };
    match work.await {
        Ok(()) => State::Ready(version),
        Err(error) => {
            log::warn!("version {version} is not installed: {error}");
            State::Available(version)
        }
    }
}

#[cfg(test)]
mod tests {
    // Not the one of GPUI.
    use core::prelude::v1::test;

    use super::*;

    #[gpui_kit::test]
    fn a_version_sent_away_stays_away_until_the_next_one(cx: &mut TestAppContext) {
        let updates = cx.new(|_| Updates::new(None, true));
        updates.update(cx, |updates, cx| {
            updates.postpone(cx);
            assert!(updates.strip().is_none() && updates.in_words().is_none());
            updates.state = State::Available("1.2.3".into());
            assert!(updates.strip().is_some());
            assert!(updates.in_words().is_some_and(|text| text.contains("1.2.3")));
            updates.postpone(cx);
            // The menu of the icon still tells it.
            assert!(updates.strip().is_none() && updates.in_words().is_some());
            // The same version, once it is in place.
            updates.state = State::Ready("1.2.3".into());
            assert!(updates.strip().is_none());
            updates.state = State::Ready("1.3.0".into());
            assert!(updates.strip().is_some());
        });
    }

    #[test]
    fn the_share_of_a_download_is_a_percentage() {
        assert_eq!(share(0, Some(200)), 0);
        assert_eq!(share(50, Some(200)), 25);
        assert_eq!(share(500, Some(200)), 100);
        assert_eq!(share(5, None), UNKNOWN);
        assert_eq!(share(5, Some(0)), UNKNOWN);
    }
}
