//! What the shell of Windows does for us, each time on a thread of its own: it handles messages meanwhile. On the thread
//! of the windows they would come back into GPUI in the middle of an update, which ends the program.

use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize},
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{HSTRING, PCWSTR, w},
};

fn in_background(work: impl FnOnce() + Send + 'static) {
    let started = std::thread::Builder::new().name("shell".into()).spawn(move || {
        // SAFETY: balanced below, on the same thread.
        let entered = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.is_ok();
        work();
        if entered {
            // SAFETY: after the last use of COM on this thread.
            unsafe { CoUninitialize() };
        }
    });
    if let Err(error) = started {
        log::warn!("no thread for the shell: {error}");
    }
}

/// The caller has checked the address.
pub(crate) fn open(address: String) {
    in_background(move || execute(w!("open"), &HSTRING::from(address)));
}

fn execute(verb: PCWSTR, target: &HSTRING) {
    // SAFETY: every string ends with a NUL and outlives the call.
    let result = unsafe { ShellExecuteW(None, verb, target, None, None, SW_SHOWNORMAL) };
    // Windows says so.
    if result.0 as usize <= 32 {
        log::warn!("Windows does not open it: {}", result.0 as usize);
    }
}
