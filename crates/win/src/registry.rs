//! The registry of the current user. Nothing here reaches the keys of the computer.

use std::io;

use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR},
        System::Registry::{
            HKEY_CURRENT_USER, REG_DWORD, REG_SZ, REG_VALUE_TYPE, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW,
            RegGetValueW, RegSetKeyValueW,
        },
    },
    core::HSTRING,
};

/// `None` when the key or value is missing, or is no text. The empty name is the default value of the key.
pub(crate) fn string(key: &str, name: &str) -> Option<String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut length = 0;
    // SAFETY: without a buffer, only the length is written.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut length),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let mut units = vec![0u16; (length as usize).div_ceil(2)];
    // SAFETY: the buffer has at least `length` bytes. A value that grew since fails with ERROR_MORE_DATA.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(units.as_mut_ptr().cast()),
            Some(&mut length),
        )
    };
    let end = units.iter().position(|unit| *unit == 0).unwrap_or(units.len());
    (status == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&units[..end]))
}

pub(crate) fn set_string(key: &str, name: &str, text: &str) -> io::Result<()> {
    let bytes: Vec<u8> = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    set(key, name, REG_SZ, &bytes)
}

pub(crate) fn set_number(key: &str, name: &str, number: u32) -> io::Result<()> {
    set(key, name, REG_DWORD, &number.to_le_bytes())
}

fn set(key: &str, name: &str, kind: REG_VALUE_TYPE, bytes: &[u8]) -> io::Result<()> {
    // SAFETY: the data has the length given.
    done(unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            kind.0,
            Some(bytes.as_ptr().cast()),
            bytes.len() as u32,
        )
    })
}

pub(crate) fn delete_value(key: &str, name: &str) -> io::Result<()> {
    // SAFETY: a plain call.
    done(unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)) })
}

/// With everything in it. For our own keys only.
pub(crate) fn delete_key(key: &str) -> io::Result<()> {
    // SAFETY: a plain call.
    done(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(key)) })
}

/// What is gone already needs no deleting.
fn done(status: WIN32_ERROR) -> io::Result<()> {
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    Ok(status.ok()?)
}
