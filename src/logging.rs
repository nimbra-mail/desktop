//! GPUI's own log (a window that cannot draw, a missing GPU feature), printed to stderr when
//! Nimbra is started with `NIMBRA_LOG` set: `NIMBRA_LOG=1` for warnings and errors,
//! `NIMBRA_LOG=debug` for everything. Off by default. Never mail content: GPUI logs about
//! windows, input and drawing only.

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
