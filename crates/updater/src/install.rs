//! Windows lets a running program be renamed but not overwritten, so the new one takes its name.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// An antivirus reads a new program right away, and Windows does not rename what is being read.
const TRIES: u32 = 20;
const BETWEEN: Duration = Duration::from_millis(250);

pub struct Paths {
    program: PathBuf,
    previous: PathBuf,
    staged: PathBuf,
}

impl Paths {
    /// Same folder, because a rename cannot cross volumes.
    pub fn beside(program: &Path) -> Self {
        let named = |step: &str| program.with_extension(format!("{step}.exe"));
        Self {
            program: program.to_owned(),
            previous: named("old"),
            staged: named("new"),
        }
    }
}

/// Waits some seconds for a file that another program holds.
fn rename(from: &Path, to: &Path) -> io::Result<()> {
    // Access denied, and the two ways to say that somebody else uses it.
    let is_held = |error: &io::Error| matches!(error.raw_os_error(), Some(5 | 32 | 33));
    for _ in 1..TRIES {
        match fs::rename(from, to) {
            Err(error) if is_held(&error) => std::thread::sleep(BETWEEN),
            done => return done,
        }
    }
    fs::rename(from, to)
}

/// Puts a verified program in place of the running one, which goes on until it quits. May take some seconds.
pub fn install(paths: &Paths, program: &[u8]) -> io::Result<()> {
    let mut staged = fs::File::create(&paths.staged)?;
    staged
        .write_all(program)
        .and_then(|()| staged.sync_all())
        .inspect_err(|_| {
            let _ = fs::remove_file(&paths.staged);
        })?;
    drop(staged);
    if paths.previous.exists() {
        fs::remove_file(&paths.previous)?;
    }
    rename(&paths.program, &paths.previous).inspect_err(|_| {
        let _ = fs::remove_file(&paths.staged);
    })?;
    if let Err(error) = rename(&paths.staged, &paths.program) {
        // Never leave the folder without a program.
        rename(&paths.previous, &paths.program)?;
        let _ = fs::remove_file(&paths.staged);
        return Err(error);
    }
    Ok(())
}

/// At start: removes what the last update left. The old program may still be closing, then the next start does it.
pub fn clean_up(paths: &Paths) {
    let _ = fs::remove_file(&paths.previous);
    let _ = fs::remove_file(&paths.staged);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_new_program_takes_the_name_and_the_old_one_is_cleaned_up() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("rusty-mic.exe");
        fs::write(&program, "old").unwrap();
        let paths = Paths::beside(&program);
        install(&paths, b"new").unwrap();
        assert_eq!(fs::read(&program).unwrap(), b"new");
        assert_eq!(fs::read(&paths.previous).unwrap(), b"old");
        // A second update before the clean-up works too.
        install(&paths, b"newer").unwrap();
        clean_up(&paths);
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
        assert_eq!(fs::read(&program).unwrap(), b"newer");
    }

    #[test]
    fn waits_for_who_reads_the_program() {
        use std::os::windows::fs::OpenOptionsExt;

        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("rusty-mic.exe");
        fs::write(&program, "old").unwrap();
        // Others may read it too, but not rename it.
        let reader = fs::OpenOptions::new().read(true).share_mode(1).open(&program).unwrap();
        let reads = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            drop(reader);
        });
        install(&Paths::beside(&program), b"new").unwrap();
        reads.join().unwrap();
        assert_eq!(fs::read(&program).unwrap(), b"new");
    }

    #[test]
    fn a_failure_keeps_the_running_program() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("rusty-mic.exe");
        fs::write(&program, "old").unwrap();
        let paths = Paths::beside(&program);
        // A folder in the way: the previous program cannot be set aside.
        fs::create_dir(&paths.previous).unwrap();
        assert!(install(&paths, b"new").is_err());
        assert_eq!(fs::read(&program).unwrap(), b"old");
    }
}
