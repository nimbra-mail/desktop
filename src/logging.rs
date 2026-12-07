//! GPUI's own log (a window that cannot draw, a missing GPU feature), printed to stderr when
//! Nimbra is started with `NIMBRA_LOG` set: `NIMBRA_LOG=1` for warnings and errors,
//! `NIMBRA_LOG=debug` for everything. Off by default. Never mail content: GPUI logs about
//! windows, input and drawing only.
//!
//! A release build started from the Finder, the Start menu or a launcher has nowhere to
//! print (a Windows app has no console at all), so what Nimbra prints goes to a file of its
//! own, `nimbra.log` (`keep_in_file`), which Settings › About shows (`reveal`), for a
//! report of a problem. It holds what the app says of what it does (a mailbox listed, a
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

/// Sends what Nimbra prints to its log file, in a release build that has no terminal to
/// print to. A development build, or one run in a terminal, keeps printing there.
pub fn keep_in_file() {
    use std::io::IsTerminal as _;
    if cfg!(debug_assertions) || std::io::stderr().is_terminal() {
        return;
    }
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
    if redirect(log) {
        eprintln!(
            "nimbra {} started ({} {})",
            env!("CARGO_PKG_VERSION"),
            crate::usage::system_name(),
            crate::usage::system_version()
        );
    }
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
