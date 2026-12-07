//! GPUI's own log (a window that cannot draw, a missing GPU feature), printed to stderr when
//! Nimbra is started with `NIMBRA_LOG` set: `NIMBRA_LOG=1` for warnings and errors,
//! `NIMBRA_LOG=debug` for everything. Off by default. Never mail content: GPUI logs about
//! windows, input and drawing only.
//!
//! What Nimbra prints also goes to a file of its own, `nimbra.log` (`keep_in_file`): a
//! release build started from the Finder, the Start menu or a launcher has nowhere else to
//! print (a Windows app has no console at all). Settings › Diagnostics reads it, for a
//! report of a problem, and shows the file (`reveal`). It holds what the app says of what it does (a mailbox listed, a
//! server that was slow), never mail, passwords or tokens. Kept to about `KEEP` bytes:
//! the one before is kept as `nimbra.old.log`.

use std::path::PathBuf;

/// How large the log grows before it starts again (the one before kept beside it).
const KEEP: u64 = 2 * 1024 * 1024;

struct Stderr;

impl log::Log for Stderr {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!(
                "nimbra [{} {}] {}",
                record.level(),
                record.target(),
                record.args()
            );
        }
    }

    fn flush(&self) {}
}

/// Starts printing the log when asked to (see the module). First thing in `main`.
pub fn install() {
    let Some(asked) = std::env::var_os("NIMBRA_LOG") else {
        return;
    };
    let level = match asked.to_str() {
        Some("debug") => log::LevelFilter::Debug,
        Some("info") => log::LevelFilter::Info,
        _ => log::LevelFilter::Warn,
    };
    static LOGGER: Stderr = Stderr;
    if log::set_logger(&LOGGER).is_ok() {
        log::set_max_level(level);
    }
}

/// The debug log's file.
pub fn file() -> Option<PathBuf> {
    crate::folders::logs().map(|dir| dir.join("nimbra.log"))
}

/// Sends what Nimbra prints to its log file. A release build with no terminal (started
/// from the Finder or a launcher) writes only there; one run in a terminal, a development
/// build say, prints there as before and writes the file too (`tee`, not on Windows).
pub fn keep_in_file() {
    use std::io::IsTerminal as _;
    let Some(path) = file() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(&path).is_ok_and(|kept| kept.len() > KEEP) {
        let _ = std::fs::rename(&path, path.with_extension("old.log"));
    }
    let Ok(log) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    else {
        return;
    };
    let terminal = std::io::stderr().is_terminal() || cfg!(debug_assertions);
    let kept = if terminal { tee(log) } else { redirect(log) };
    if kept {
        eprintln!(
            "nimbra {} started ({} {})",
            env!("CARGO_PKG_VERSION"),
            crate::usage::system_name(),
            crate::usage::system_version()
        );
    }
}

/// Points stderr at a pipe whose lines a thread of its own writes to `log` and to where
/// stderr went before (the terminal). A panic waits a moment for its message to be copied
/// before the process ends.
#[cfg(unix)]
fn tee(log: std::fs::File) -> bool {
    use std::io::{Read as _, Write as _};
    use std::os::fd::FromRawFd as _;
    let mut ends = [0; 2];
    // SAFETY: plain calls on descriptors this function owns; `before` is a copy of stderr
    // made before it is replaced, and each descriptor is handed to one `File` only.
    let (mut reader, mut before) = unsafe {
        let before = libc::dup(libc::STDERR_FILENO);
        if before == -1 || libc::pipe(ends.as_mut_ptr()) == -1 {
            return false;
        }
        if libc::dup2(ends[1], libc::STDERR_FILENO) == -1 {
            return false;
        }
        libc::close(ends[1]);
        (
            std::fs::File::from_raw_fd(ends[0]),
            std::fs::File::from_raw_fd(before),
        )
    };
    let mut log = log;
    let copied = std::thread::Builder::new()
        .name("nimbra-log".into())
        .spawn(move || {
            let mut buffer = [0u8; 8192];
            while let Ok(read) = reader.read(&mut buffer) {
                if read == 0 {
                    break;
                }
                let _ = before.write_all(&buffer[..read]);
                let _ = log.write_all(&buffer[..read]);
            }
        })
        .is_ok();
    if copied {
        let shown = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            shown(info);
            std::thread::sleep(std::time::Duration::from_millis(200));
        }));
    }
    copied
}

/// Windows prints to a console only from a development build: it keeps printing there.
#[cfg(not(unix))]
fn tee(_: std::fs::File) -> bool {
    false
}

/// Points the process's stderr at `log`.
#[cfg(unix)]
fn redirect(log: std::fs::File) -> bool {
    use std::os::fd::AsRawFd as _;
    // SAFETY: both are open file descriptors; 2 then refers to the log, which stays open
    // after `log` closes its own descriptor.
    unsafe { libc::dup2(log.as_raw_fd(), libc::STDERR_FILENO) != -1 }
}

/// Points the process's stderr at `log`. The standard library looks the handle up for each
/// write, so `eprintln!` reaches the file from then on.
#[cfg(windows)]
fn redirect(log: std::fs::File) -> bool {
    use std::os::windows::io::IntoRawHandle as _;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};
    // SAFETY: an open file handle, handed over for as long as the process lasts.
    unsafe { SetStdHandle(STD_ERROR_HANDLE, HANDLE(log.into_raw_handle())).is_ok() }
}

#[cfg(not(any(unix, windows)))]
fn redirect(_: std::fs::File) -> bool {
    false
}

/// Settings › About › Debug log: the log file shown in the Finder or Explorer (its folder
/// elsewhere), to attach to a report. Made empty first if there is none yet.
pub fn reveal() {
    let Some(path) = file() else {
        return;
    };
    if !path.exists() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::File::create(&path);
    }
    #[cfg(target_os = "macos")]
    let opened = std::process::Command::new("/usr/bin/open")
        .arg("-R")
        .arg(&path)
        .spawn();
    #[cfg(target_os = "windows")]
    let opened = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let opened = std::process::Command::new("xdg-open")
        .arg(path.parent().unwrap_or(&path))
        .spawn();
    if let Err(error) = opened {
        eprintln!("nimbra: the debug log could not be shown ({error})");
    }
}
