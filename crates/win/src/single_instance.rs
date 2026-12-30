//! One program for the microphone: a second start gives its command line to the first one, and ends.
//!
//! The first has a hidden window that takes the message. Windows lets only programs of the same desktop reach it, and
//! none with fewer rights: whoever can send a command line here could as well start the program with it.

use std::{cell::RefCell, rc::Rc, time::Duration};

use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, WAIT_ABANDONED, WAIT_OBJECT_0, WPARAM},
        System::{
            DataExchange::COPYDATASTRUCT,
            Threading::{CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, ReleaseMutex, WaitForSingleObject},
        },
        UI::WindowsAndMessaging::{
            AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW, GetWindowTextW,
            GetWindowThreadProcessId, HWND_MESSAGE, RegisterClassW, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
            WINDOW_EX_STYLE, WINDOW_STYLE, WM_COPYDATA, WNDCLASSW,
        },
    },
    core::{HSTRING, PCWSTR},
};

/// Of the message. Another number for another format.
const FORMAT: usize = 0x524D_4901;
/// Far more than Windows allows for a command line.
const MAX_BYTES: u32 = 256 * 1024;
const PATIENCE: u32 = 5000;

type Received = Rc<dyn Fn(Vec<String>)>;

thread_local! {
    static RECEIVED: RefCell<Option<Received>> = RefCell::default();
}

pub enum Start {
    /// Another program does it.
    Sent,
    /// This is the first one, or the other does not answer. `None`: the next starts will be on their own.
    Alone(Option<Receiver>),
}

/// Takes the command lines of later starts until it is dropped.
pub struct Receiver(HWND);

impl Drop for Receiver {
    fn drop(&mut self) {
        // SAFETY: created by this thread.
        _ = unsafe { DestroyWindow(self.0) };
        RECEIVED.set(None);
    }
}

/// `name`: of the program, `version`: for [`running_version`]. `arguments`: with whole paths, because the other program runs in another folder. `received` runs
/// in the message loop of this thread, and must not use GPUI.
pub fn start(
    name: &str,
    version: &str,
    arguments: &[String],
    received: impl Fn(Vec<String>) + Send + 'static,
) -> Start {
    // Two starts at the same moment: the second waits until the first has its window.
    let _turn = Turn::wait(name);
    if send(name, arguments) {
        Start::Sent
    } else {
        Start::Alone(receive(name, version, received))
    }
}

struct Turn(HANDLE);

impl Turn {
    fn wait(name: &str) -> Option<Self> {
        let name = HSTRING::from(format!("Local\\{name}-start"));
        // SAFETY: the name ends with a NUL. The handle is closed by `drop`.
        unsafe {
            let mutex = CreateMutexW(None, false, &name).ok()?;
            let turn = WaitForSingleObject(mutex, PATIENCE);
            if turn == WAIT_OBJECT_0 || turn == WAIT_ABANDONED {
                return Some(Self(mutex));
            }
            _ = CloseHandle(mutex);
        }
        None
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        // SAFETY: owned by this thread since `wait`.
        unsafe {
            _ = ReleaseMutex(self.0);
            _ = CloseHandle(self.0);
        }
    }
}

/// How [`stop`] ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Nobody was there.
    Absent,
    Ended,
    /// It does not know the word, does not answer, or belongs to an administrator.
    StillRuns,
}

/// Gives the running program this command line, which asks it to quit, and waits for its end. It is never ended by
/// force: it may be writing the settings of the user. Not on the thread of the windows.
pub fn stop(name: &str, arguments: &[String], patience: Duration) -> Stop {
    // One that starts at this moment has its window after its turn.
    let turn = Turn::wait(name);
    let Some(first) = find(name) else {
        return Stop::Absent;
    };
    let mut process = 0;
    // SAFETY: plain queries. The handle is closed below. It is opened before the message: afterwards, the number could
    // already belong to another program.
    let process = unsafe {
        GetWindowThreadProcessId(first, Some(&mut process));
        OpenProcess(PROCESS_SYNCHRONIZE, false, process)
    };
    let Ok(process) = process else {
        return if find(name).is_some() {
            Stop::StillRuns
        } else {
            Stop::Absent
        };
    };
    send_to(first, arguments);
    drop(turn);
    let patience = u32::try_from(patience.as_millis()).unwrap_or(u32::MAX - 1);
    // SAFETY: the handle is ours, and closed once.
    let end = unsafe {
        let end = WaitForSingleObject(process, patience);
        _ = CloseHandle(process);
        end
    };
    if end == WAIT_OBJECT_0 {
        Stop::Ended
    } else {
        Stop::StillRuns
    }
}

/// Of the program that runs. Empty before 0.3.1, which did not say it.
pub fn running_version(name: &str) -> Option<String> {
    let first = find(name)?;
    let mut text = [0; 64];
    // SAFETY: the length goes with the buffer. Windows answers for the other program, which is not asked.
    let length = unsafe { GetWindowTextW(first, &mut text) };
    Some(String::from_utf16_lossy(&text[..usize::try_from(length).unwrap_or(0)]))
}

fn send(name: &str, arguments: &[String]) -> bool {
    find(name).is_some_and(|first| send_to(first, arguments))
}

/// The hidden window of the program that runs.
fn find(name: &str) -> Option<HWND> {
    // SAFETY: the class name ends with a NUL.
    unsafe { FindWindowExW(Some(HWND_MESSAGE), None, &HSTRING::from(name), PCWSTR::null()) }.ok()
}

fn send_to(first: HWND, arguments: &[String]) -> bool {
    // No argument contains a NUL.
    let text: Vec<u16> = arguments
        .iter()
        .flat_map(|argument| argument.encode_utf16().chain([0]))
        .collect();
    let data = COPYDATASTRUCT {
        dwData: FORMAT,
        cbData: size_of_val(&text[..]) as u32,
        lpData: text.as_ptr().cast_mut().cast(),
    };
    let mut answer = 0;
    // SAFETY: `data` and the text it points to live until the call returns; Windows copies them for the other program.
    unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(first, Some(&mut process));
        // The user started this one: the first may come to the front in its place.
        _ = AllowSetForegroundWindow(process);
        SendMessageTimeoutW(
            first,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&raw const data as isize),
            SMTO_ABORTIFHUNG,
            PATIENCE,
            Some(&mut answer),
        );
    }
    answer == FORMAT
}

fn receive(name: &str, version: &str, received: impl Fn(Vec<String>) + Send + 'static) -> Option<Receiver> {
    let class = HSTRING::from(name);
    // SAFETY: the name lives during both calls, and the procedure as long as the process. Registering twice only fails.
    let window = unsafe {
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(procedure),
            lpszClassName: PCWSTR(class.as_ptr()),
            ..Default::default()
        });
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            &class,
            &HSTRING::from(version),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
    };
    let window = window.ok()?;
    RECEIVED.set(Some(Rc::new(received)));
    Some(Receiver(window))
}

unsafe extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message != WM_COPYDATA {
        // SAFETY: forwards the message as received.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    }
    // SAFETY: Windows gives a valid structure with this message, or null from a program that posts nonsense.
    let Some(data) = (unsafe { (lparam.0 as *const COPYDATASTRUCT).as_ref() }) else {
        return LRESULT(0);
    };
    let received = RECEIVED.try_with(|received| received.borrow().clone()).ok().flatten();
    let (Some(received), FORMAT, 0..=MAX_BYTES) = (received, data.dwData, data.cbData) else {
        return LRESULT(0);
    };
    let bytes = if data.lpData.is_null() {
        &[]
    } else {
        // SAFETY: Windows copied `cbData` bytes there, valid during this call.
        unsafe { std::slice::from_raw_parts(data.lpData.cast::<u8>(), data.cbData as usize) }
    };
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .collect();
    let mut arguments: Vec<String> = units.split(|unit| *unit == 0).map(String::from_utf16_lossy).collect();
    // After the last NUL.
    arguments.pop();
    received(arguments);
    LRESULT(FORMAT as isize)
}

#[cfg(test)]
mod tests {
    use std::{sync::mpsc, thread, time::Duration};

    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};

    use super::*;

    /// Of the program that `a_program_is_asked_to_quit` starts.
    const CHILD: &str = "RUSTY_MIC_TEST_CHILD";

    /// Not a test of its own: a program that quits when it is told to.
    #[test]
    fn child() {
        let Ok(name) = std::env::var(CHILD) else { return };
        let (sender, received) = mpsc::channel();
        let Start::Alone(Some(_receiver)) = start(&name, "1.2.3", &[], move |line| sender.send(line).unwrap()) else {
            panic!("somebody else answers");
        };
        let mut message = MSG::default();
        let begin = std::time::Instant::now();
        // It ends by itself if the test forgets it.
        while begin.elapsed() < Duration::from_secs(20) && received.try_recv() != Ok(vec!["--quit".to_owned()]) {
            // SAFETY: plain message loop.
            unsafe {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn a_program_is_asked_to_quit() {
        let name = format!("RustyMicTest-quit-{}", std::process::id());
        let ask = |word: &str, patience| stop(&name, &[word.to_owned()], Duration::from_millis(patience));
        assert_eq!(ask("--quit", 100), Stop::Absent);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "single_instance::tests::child"])
            .env(CHILD, &name)
            .spawn()
            .unwrap();
        let begin = std::time::Instant::now();
        while find(&name).is_none() && begin.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(5));
        }
        // An older one that does not know the word.
        assert_eq!(ask("--what", 200), Stop::StillRuns);
        assert_eq!(ask("--quit", 10_000), Stop::Ended);
        assert!(child.wait().unwrap().success());
        assert_eq!(ask("--quit", 100), Stop::Absent);
    }

    #[test]
    fn a_second_start_gives_its_command_line_to_the_first() {
        let name = format!("RustyMicTest-{}", std::process::id());
        let (sender, received) = mpsc::channel();
        let (stop, stopped) = mpsc::channel::<()>();
        let (ready, is_ready) = mpsc::channel();
        let first = thread::spawn({
            let name = name.clone();
            move || {
                let Start::Alone(Some(receiver)) = start(&name, "1.2.3", &[], move |line| sender.send(line).unwrap())
                else {
                    panic!("somebody else answers");
                };
                ready.send(()).unwrap();
                let mut message = MSG::default();
                while stopped.try_recv().is_err() {
                    // SAFETY: plain message loop.
                    unsafe {
                        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                            DispatchMessageW(&message);
                        }
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                drop(receiver);
            }
        });
        is_ready.recv().unwrap();
        assert_eq!(running_version(&name).as_deref(), Some("1.2.3"));
        for line in [
            vec![],
            vec!["C:\\dossier é\\a.md".to_owned(), String::new(), "--demo".to_owned()],
        ] {
            assert!(matches!(start(&name, "", &line, |_| {}), Start::Sent));
            assert_eq!(received.recv().unwrap(), line);
        }
        stop.send(()).unwrap();
        first.join().unwrap();
        // Nobody is there any more.
        assert_eq!(running_version(&name), None);
        assert!(matches!(start(&name, "1.2.3", &[], |_| {}), Start::Alone(Some(_))));
    }
}
