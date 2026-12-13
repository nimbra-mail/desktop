//! Memory the app has freed, handed back to the system. The allocator keeps freed pages
//! for the next allocation, and Activity Monitor counts them as the app's own until the
//! system runs short and asks for them: after a burst (an email's picture decoded, a large
//! mailbox listed) Nimbra would look as large as it was at its busiest. Measured on a Mac:
//! 269 MB down to 117 MB after reading a few emails.

#[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
mod settling {
    use std::sync::{Condvar, Mutex};
    use std::time::{Duration, Instant};

    /// How long things stay quiet after the last `settle` before the memory is handed
    /// back: a burst (pictures decoded one after another, a mailbox listed) is let finish.
    const QUIET: Duration = Duration::from_secs(2);
    /// Nothing is handed back sooner after the app starts: launching is left alone.
    const LAUNCHING: Duration = Duration::from_secs(5);

    /// When `settle` was last asked, while a give-back is due.
    static ASKED: Mutex<Option<Instant>> = Mutex::new(None);
    static WAKE: Condvar = Condvar::new();

    pub fn settle() {
        *ASKED.lock().unwrap() = Some(Instant::now());
        WAKE.notify_one();
    }

    /// The thread: asleep until asked (no timer, so an idle app is never woken), then
    /// once things have been quiet for `QUIET`, and not while launching, hands back.
    pub fn run() {
        let started = Instant::now();
        let mut asked = ASKED.lock().unwrap();
        loop {
            let Some(at) = *asked else {
                asked = WAKE.wait(asked).unwrap();
                continue;
            };
            let due = (at + QUIET).max(started + LAUNCHING);
            let now = Instant::now();
            if now < due {
                asked = WAKE.wait_timeout(asked, due - now).unwrap().0;
                continue;
            }
            *asked = None;
            drop(asked);
            super::give_back();
            asked = ASKED.lock().unwrap();
        }
    }
}

/// Starts the thread that hands freed memory back after activity (`settle`).
pub fn install() {
    #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
    let _ = std::thread::Builder::new()
        .name("nimbra-memory".into())
        .spawn(settling::run);
}

/// Memory was let go (an email's picture decoded, a conversation closed, a mailbox listed,
/// the app sent to the background): it is handed back once things are quiet. Cheap: call
/// it as often as it happens.
pub fn settle() {
    #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
    settling::settle();
}

/// Hands back what the allocator holds freed, now.
#[cfg(target_os = "macos")]
fn give_back() {
    unsafe extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
    }
    // SAFETY: a null zone asks every malloc zone; a goal of 0 frees all it can. The call
    // takes the zones' own locks, so it is safe while other threads allocate.
    unsafe {
        malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
    }
}

/// Hands back what the allocator holds freed, now.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn give_back() {
    // SAFETY: glibc's malloc_trim takes the arenas' locks; 0 keeps no padding at the top.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Calls `on`, on a thread of the system's, each time the system says memory is running
/// short (macOS's memory pressure, warning or critical), so that what is kept only to be
/// quick can go before the system starts swapping or ends processes. Elsewhere never.
pub fn on_pressure(on: impl Fn() + Send + Sync + 'static) {
    #[cfg(target_os = "macos")]
    pressure::watch(Box::new(on));
    #[cfg(not(target_os = "macos"))]
    let _ = on;
}

#[cfg(target_os = "macos")]
mod pressure {
    use std::ffi::c_void;

    type Handler = Box<dyn Fn() + Send + Sync>;

    // libdispatch (in libSystem), its plain-function API: no blocks.
    unsafe extern "C" {
        #[allow(non_upper_case_globals)]
        static _dispatch_source_type_memorypressure: u8;
        fn dispatch_get_global_queue(identifier: isize, flags: usize) -> *mut c_void;
        fn dispatch_source_create(
            kind: *const c_void,
            handle: usize,
            mask: usize,
            queue: *mut c_void,
        ) -> *mut c_void;
        fn dispatch_set_context(object: *mut c_void, context: *mut c_void);
        fn dispatch_source_set_event_handler_f(
            source: *mut c_void,
            handler: extern "C" fn(*mut c_void),
        );
        fn dispatch_resume(object: *mut c_void);
    }

    const WARN: usize = 0x02;
    const CRITICAL: usize = 0x04;
    /// QOS_CLASS_UTILITY: the handler only sends a message.
    const UTILITY: isize = 0x11;

    extern "C" fn handle(context: *mut c_void) {
        // SAFETY: the context is the `Handler` `watch` leaked for the source's life.
        let on = unsafe { &*context.cast::<Handler>() };
        on();
    }

    /// Starts watching, for the app's life. False if the system would not.
    pub fn watch(on: Handler) -> bool {
        // SAFETY: libdispatch's documented calls; the source and its context are never
        // released, so the context outlives every call of `handle`.
        unsafe {
            let queue = dispatch_get_global_queue(UTILITY, 0);
            let kind = (&raw const _dispatch_source_type_memorypressure).cast::<c_void>();
            let source = dispatch_source_create(kind, 0, WARN | CRITICAL, queue);
            if source.is_null() {
                return false;
            }
            dispatch_set_context(source, Box::into_raw(Box::new(on)).cast());
            dispatch_source_set_event_handler_f(source, handle);
            dispatch_resume(source);
        }
        true
    }

    #[test]
    fn the_system_takes_the_watch() {
        assert!(watch(Box::new(|| {})));
    }
}
