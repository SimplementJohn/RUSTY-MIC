//! The name of a sound device, as the sound settings of Windows change it. It takes the rights of an administrator.

use std::{
    fs, io,
    mem::ManuallyDrop,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};

use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_CANCELLED, PROPERTYKEY},
        Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator},
        Storage::FileSystem::GetDriveTypeW,
        System::{
            Com::{
                CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, STGM_READWRITE,
                StructuredStorage::{PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0},
            },
            Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
            Variant::VT_LPWSTR,
        },
        UI::{
            Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, SHStrDupW, ShellExecuteExW},
            WindowsAndMessaging::SW_HIDE,
        },
    },
    core::{GUID, HSTRING, PCWSTR, w},
};

/// `PKEY_Device_DeviceDesc`: the part of the name before the brackets.
const DESCRIPTION: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 2,
};

/// As Windows keeps names. `PROPVARIANT::from` makes a `VT_BSTR`, which it stores as bytes: the device then has no name.
fn text(value: &str) -> windows::core::Result<PROPVARIANT> {
    // SAFETY: the copy is made as `PropVariantClear` frees it, when the value is dropped.
    let copy = unsafe { SHStrDupW(&HSTRING::from(value))? };
    Ok(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_LPWSTR,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 { pwszVal: copy },
            }),
        },
    })
}

/// Fails without the rights of an administrator.
pub fn rename(device: &str, name: &str) -> io::Result<()> {
    // SAFETY: COM is left again on the same thread, after the last use of it. The strings outlive the calls.
    unsafe {
        let entered = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let renamed = (|| {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let store = devices
                .GetDevice(&HSTRING::from(device))?
                .OpenPropertyStore(STGM_READWRITE)?;
            store.SetValue(&DESCRIPTION, &text(name)?)?;
            store.Commit()
        })();
        if entered {
            CoUninitialize();
        }
        Ok(renamed?)
    }
}

/// An administrator does not see the network drives of the user: from there, a copy on this computer is started.
fn copy_from_network(program: &Path) -> io::Result<Option<PathBuf>> {
    const REMOTE: u32 = 4;
    let root = program.ancestors().last().unwrap_or(program);
    // SAFETY: the string outlives the call.
    if unsafe { GetDriveTypeW(&HSTRING::from(root)) } != REMOTE {
        return Ok(None);
    }
    let copy = std::env::temp_dir().join(format!("rusty-mic-{}.exe", std::process::id()));
    fs::copy(program, &copy)?;
    Ok(Some(copy))
}

/// Starts this program again as administrator, which Windows asks the user about, and waits for its end. `Ok(false)`: the
/// user said no. Never on the thread of the windows.
pub fn run_as_administrator(arguments: &[&str]) -> io::Result<bool> {
    let program = std::env::current_exe()?;
    let copy = copy_from_network(&program)?;
    let result = run(copy.as_deref().unwrap_or(&program), arguments);
    if let Some(copy) = copy {
        _ = fs::remove_file(copy);
    }
    result
}

fn run(program: &Path, arguments: &[&str]) -> io::Result<bool> {
    let mut program: Vec<u16> = program.as_os_str().encode_wide().collect();
    program.push(0);
    let arguments = HSTRING::from(
        arguments
            .iter()
            .map(|argument| quoted(argument))
            .collect::<Vec<_>>()
            .join(" "),
    );
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(program.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: every string ends with a NUL and outlives the call. The handle of the process is ours to close.
    unsafe {
        if let Err(error) = ShellExecuteExW(&mut info) {
            return if error.code() == ERROR_CANCELLED.to_hresult() {
                Ok(false)
            } else {
                Err(error.into())
            };
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1;
        let read = GetExitCodeProcess(info.hProcess, &mut code);
        _ = CloseHandle(info.hProcess);
        read?;
        if code == 0 {
            Ok(true)
        } else {
            Err(io::Error::other(format!("the other program ended with {code}")))
        }
    }
}

/// As programs of Windows take their command line apart.
fn quoted(argument: &str) -> String {
    let mut text = String::from("\"");
    let mut slashes = 0;
    for letter in argument.chars() {
        if letter == '"' {
            text.push_str(&"\\".repeat(slashes + 1));
        }
        slashes = if letter == '\\' { slashes + 1 } else { 0 };
        text.push(letter);
    }
    text.push_str(&"\\".repeat(slashes));
    text.push('"');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_stay_in_one_piece() {
        assert_eq!(quoted("Rusty Studio One"), r#""Rusty Studio One""#);
        assert_eq!(quoted(r#"a "b" c"#), r#""a \"b\" c""#);
        assert_eq!(quoted(r"end\"), r#""end\\""#);
        assert_eq!(quoted(r#"\""#), r#""\\\"""#);
    }

    #[test]
    fn a_name_is_kept_as_text() {
        let value = text("Rusty - Studio One").unwrap();
        assert_eq!(value.vt(), VT_LPWSTR);
        assert_eq!(value.to_string(), "Rusty - Studio One");
    }

    #[test]
    fn a_device_that_is_not_there_is_an_error() {
        assert!(rename("nowhere", "Rusty").is_err());
    }
}
