//! The icon near the clock, and its menu.

use std::{cell::RefCell, rc::Rc};

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        UI::{
            Shell::{
                NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
                NIN_SELECT, NOTIFY_ICON_DATA_FLAGS, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
                GetCursorPos, GetSystemMetrics, HICON, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING, PostMessageW,
                RegisterClassW, RegisterWindowMessageW, SM_CXSMICON, SetForegroundWindow, TPM_BOTTOMALIGN,
                TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WINDOW_EX_STYLE, WM_APP, WM_CONTEXTMENU,
                WM_NULL, WNDCLASSW, WS_POPUP,
            },
        },
    },
    core::{HSTRING, PCWSTR, w},
};

use crate::window::app_icon;

/// What the icon tells us, as a message to its window.
const CALLED: u32 = WM_APP + 1;
/// With Enter or Space on the icon.
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Line,
    Entry {
        text: String,
        is_checked: bool,
        is_enabled: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Clicked,
    /// The place of an entry in the menu.
    Picked(usize),
}

struct Inside {
    menu: Vec<Item>,
    tip: String,
    told: Rc<dyn Fn(Event)>,
}

thread_local! {
    static INSIDE: RefCell<Option<Inside>> = const { RefCell::new(None) };
}

/// The icon goes away with this.
pub struct Tray(HWND);

impl Tray {
    /// One for each program. `told` runs in the message loop of this thread, and must not use GPUI.
    pub fn new(tip: &str, told: impl Fn(Event) + 'static) -> Option<Self> {
        let class = w!("RustyMicTray");
        // SAFETY: the class and its procedure live as long as the program. Registering twice only fails. The window is never
        // shown, but is no message window: these do not hear that the taskbar has started again.
        let window = unsafe {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(procedure),
                lpszClassName: class,
                ..Default::default()
            });
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                PCWSTR::null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
        };
        let window = window.ok()?;
        INSIDE.set(Some(Inside {
            menu: vec![],
            tip: tip.to_owned(),
            told: Rc::new(told),
        }));
        // Without a taskbar yet, as at the start of Windows, it says so later.
        add(window);
        Some(Self(window))
    }

    pub fn set_menu(&self, menu: Vec<Item>) {
        INSIDE.with_borrow_mut(|inside| {
            if let Some(inside) = inside {
                inside.menu = menu;
            }
        });
    }

    /// What it says while the mouse rests on it.
    pub fn set_tip(&self, tip: &str) {
        let is_new = INSIDE.with_borrow_mut(|inside| match inside {
            Some(inside) if inside.tip != tip => {
                tip.clone_into(&mut inside.tip);
                true
            }
            _ => false,
        });
        if is_new {
            // SAFETY: the structure is complete and outlives the call.
            _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data(self.0, NIF_TIP | NIF_SHOWTIP)) };
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // SAFETY: the window belongs to this thread.
        unsafe {
            _ = Shell_NotifyIconW(NIM_DELETE, &data(self.0, NOTIFY_ICON_DATA_FLAGS(0)));
            _ = DestroyWindow(self.0);
        }
        INSIDE.set(None);
    }
}

fn data(window: HWND, flags: NOTIFY_ICON_DATA_FLAGS) -> NOTIFYICONDATAW {
    // SAFETY: a plain query.
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: flags,
        uCallbackMessage: CALLED,
        hIcon: HICON(app_icon(size).unwrap_or_default() as *mut _),
        ..Default::default()
    };
    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    let tip = INSIDE.with_borrow(|inside| inside.as_ref().map(|inside| inside.tip.clone()));
    // The last unit stays a NUL.
    let room = data.szTip.len() - 1;
    for (to, unit) in data.szTip[..room]
        .iter_mut()
        .zip(tip.unwrap_or_default().encode_utf16())
    {
        *to = unit;
    }
    data
}

fn add(window: HWND) {
    let data = data(window, NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP);
    // SAFETY: the structure is complete and outlives the calls.
    unsafe {
        if Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
            _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
    }
}

fn tell(event: Event) {
    // Not under the borrow: the listener may change the menu.
    let told = INSIDE.with_borrow(|inside| inside.as_ref().map(|inside| inside.told.clone()));
    if let Some(told) = told {
        told(event);
    }
}

fn show_menu(window: HWND) {
    let items = INSIDE.with_borrow(|inside| inside.as_ref().map(|inside| inside.menu.clone()));
    let items = items.unwrap_or_default();
    if items.is_empty() {
        return;
    }
    // SAFETY: the menu is destroyed below, and the texts are copied by Windows.
    let picked = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        for (index, item) in items.iter().enumerate() {
            _ = match item {
                Item::Line => AppendMenuW(menu, MF_SEPARATOR, 0, None),
                Item::Entry {
                    text,
                    is_checked,
                    is_enabled,
                } => {
                    let mut flags = MF_STRING;
                    if *is_checked {
                        flags |= MF_CHECKED;
                    }
                    if !is_enabled {
                        flags |= MF_GRAYED;
                    }
                    // A single `&` would underline the next letter. 0 stands for no choice.
                    AppendMenuW(menu, flags, index + 1, &HSTRING::from(text.replace('&', "&&")))
                }
            };
        }
        let mut place = POINT::default();
        _ = GetCursorPos(&mut place);
        // Else the menu would stay when the user clicks elsewhere.
        _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN;
        let picked = TrackPopupMenu(menu, flags, place.x, place.y, None, window, None);
        _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        _ = DestroyMenu(menu);
        picked.0
    };
    if let Some(index) = usize::try_from(picked).ok().and_then(|picked| picked.checked_sub(1)) {
        tell(Event::Picked(index));
    }
}

fn taskbar_started() -> u32 {
    thread_local! {
        // SAFETY: the name ends with a NUL.
        static MESSAGE: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    }
    MESSAGE.try_with(|message| *message).unwrap_or_default()
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == CALLED {
        match lparam.0 as u32 & 0xffff {
            NIN_SELECT | NIN_KEYSELECT => tell(Event::Clicked),
            WM_CONTEXTMENU => show_menu(window),
            _ => {}
        }
        return LRESULT(0);
    }
    if message != 0 && message == taskbar_started() {
        add(window);
        return LRESULT(0);
    }
    // SAFETY: forwards the message as received.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
