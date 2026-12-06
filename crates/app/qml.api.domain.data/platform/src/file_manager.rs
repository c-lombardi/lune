//! Shows a file selected in its folder in the system file manager, behind
//! [`FileManager`] so callers don't depend on the platform.

use std::io;
use std::path::Path;
#[cfg(any(windows, test))]
use std::path::PathBuf;
use std::process::Command;

mod contracts;
#[cfg(target_os = "linux")]
mod linux;
mod system;

pub use contracts::FileManager;
use system::System;

pub fn system() -> impl FileManager {
    System
}

/// `open -R`, never `open` on the folder: opening a folder named like a
/// bundle (`Foo.app`) launches it.
#[cfg(target_os = "macos")]
impl FileManager for System {
    fn reveal(&self, path: &Path) -> io::Result<()> {
        let status = Command::new("/usr/bin/open").arg("-R").arg(path).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!("open -R {status}")))
        }
    }
}

#[cfg(windows)]
impl FileManager for System {
    fn reveal(&self, path: &Path) -> io::Result<()> {
        use std::os::windows::process::CommandExt;
        // By full path: a bare name is looked for in the app's folder first.
        let explorer = windows_directory()?.join("explorer.exe");
        // Explorer parses its command line itself, not by the C runtime's
        // quoting rules. A Windows path can't hold `"`.
        let mut select = std::ffi::OsString::from("/select,\"");
        select.push(explorer_path(path));
        select.push("\"");
        // Explorer's exit code means nothing, even on success.
        Command::new(explorer).raw_arg(select).status().map(drop)
    }
}

#[cfg(windows)]
#[expect(unsafe_code, reason = "finding the Windows folder is a Win32 call")]
fn windows_directory() -> io::Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;
    // MAX_PATH; the call says how much it needs when that is too short.
    let mut buffer = vec![0u16; 260];
    loop {
        // SAFETY: the buffer is live and writable for the length the call
        // is given with it.
        let len = unsafe { GetWindowsDirectoryW(Some(&mut buffer)) } as usize;
        match len {
            0 => return Err(io::Error::last_os_error()),
            // The length without the terminating NUL.
            len if len < buffer.len() => {
                buffer.truncate(len);
                return Ok(std::ffi::OsString::from_wide(&buffer).into());
            }
            // The size needed, NUL included.
            len => buffer.resize(len, 0),
        }
    }
}

/// `path` without the verbatim prefix (`\\?\`) `canonicalize` gives library
/// paths, which Explorer doesn't understand. Other verbatim paths, such as
/// `\\?\Volume{…}`, are left as they are.
#[cfg(any(windows, test))]
fn explorer_path(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{share}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) if starts_with_drive(rest) => PathBuf::from(rest),
        _ => path.to_path_buf(),
    }
}

#[cfg(any(windows, test))]
fn starts_with_drive(path: &str) -> bool {
    match path.as_bytes() {
        [letter, b':'] => letter.is_ascii_alphabetic(),
        [letter, b':', b'\\', ..] => letter.is_ascii_alphabetic(),
        _ => false,
    }
}

#[cfg(target_os = "linux")]
impl FileManager for System {
    fn reveal(&self, path: &Path) -> io::Result<()> {
        // Opening a FIFO would block until something writes to it.
        if !std::fs::metadata(path)?.is_file() {
            return Err(io::Error::other("it is not a regular file"));
        }
        let file = std::fs::File::open(path)?;
        linux::first_that_works(&[
            ("the OpenURI portal", &|| linux::open_directory(&file)),
            ("the file manager", &|| linux::show_items(path)),
            ("xdg-open", &|| linux::open_folder(path)),
        ])
    }
}

#[cfg(test)]
#[path = "file_manager_test.rs"]
mod tests;
