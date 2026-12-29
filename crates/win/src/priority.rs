//! Threads that must not wait for the others.

use std::marker::PhantomData;

use windows::{
    Win32::{
        Foundation::HANDLE,
        System::Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW},
    },
    core::w,
};

/// While this lives, Windows runs the current thread as one of professional sound. It belongs to that thread.
pub struct ProAudio(HANDLE, PhantomData<*const ()>);

impl ProAudio {
    /// `None` when Windows refuses: the sound works, with a higher risk of crackles.
    pub fn new() -> Option<Self> {
        let mut task = 0;
        // SAFETY: the name ends with a NUL, and `task` outlives the call.
        let handle = unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task) };
        handle.ok().map(|handle| Self(handle, PhantomData))
    }
}

impl Drop for ProAudio {
    fn drop(&mut self) {
        // SAFETY: the handle comes from `new`, on this thread.
        _ = unsafe { AvRevertMmThreadCharacteristics(self.0) };
    }
}
