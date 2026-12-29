//! French and English stay next to the widget that shows them: `tr("Ouvrir", "Open")`.

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// 0: not asked yet, 1: French, 2: English.
static LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub fn is_french() -> bool {
    if LANGUAGE.load(Relaxed) == 0 {
        // SAFETY: a plain query. The lower ten bits are the language, whatever the country is.
        let language = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
        choose(language == 0x0c);
    }
    LANGUAGE.load(Relaxed) == 1
}

/// Instead of the language of Windows.
pub fn choose(is_french: bool) {
    LANGUAGE.store(if is_french { 1 } else { 2 }, Relaxed);
}

pub fn tr<'a>(french: &'a str, english: &'a str) -> &'a str {
    if is_french() { french } else { english }
}
