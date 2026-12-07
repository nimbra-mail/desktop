//! Memory the app has freed, handed back to the system. The allocator keeps freed pages
//! for the next allocation, and Activity Monitor counts them as the app's own until the
//! system runs short and asks for them: after a burst (an email's picture decoded, a large
//! mailbox listed) Nimbra would look as large as it was at its busiest. Measured on a Mac:
//! 269 MB down to 117 MB after reading a few emails.

/// How often the freed pages are handed back, whatever freed them.
#[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
const EVERY: std::time::Duration = std::time::Duration::from_secs(10);

/// Starts handing freed memory back, every `EVERY`, on a thread of its own.
pub fn install() {
    #[cfg(any(target_os = "macos", all(target_os = "linux", target_env = "gnu")))]
    let _ = std::thread::Builder::new()
        .name("nimbra-memory".into())
        .spawn(|| {
            loop {
                std::thread::sleep(EVERY);
                give_back();
            }
        });
}

/// Hands back what the allocator holds freed, now: after a large block is let go.
#[cfg(target_os = "macos")]
pub fn give_back() {
    unsafe extern "C" {
        fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
    }
    // SAFETY: a null zone asks every malloc zone; a goal of 0 frees all it can. The call
    // takes the zones' own locks, so it is safe while other threads allocate.
    unsafe {
        malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
    }
}

/// Hands back what the allocator holds freed, now: after a large block is let go.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn give_back() {
    // SAFETY: glibc's malloc_trim takes the arenas' locks; 0 keeps no padding at the top.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Elsewhere the allocator decides alone.
#[cfg(not(any(target_os = "macos", all(target_os = "linux", target_env = "gnu"))))]
pub fn give_back() {}
