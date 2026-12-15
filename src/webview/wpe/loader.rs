//! Loads the C glue (`glue.c` and the other C files beside it), built by `build.rs` into one
//! shared library and embedded in the app.
//!
//! WebKitGTK (the fallback, `NIMBRA_WEBVIEW=gtk`, and what wry links) and WPE WebKit export
//! the same `webkit_*` symbols, unversioned: linked into one program, every call would go to
//! whichever loaded first. So the glue is opened with RTLD_LOCAL, which keeps its symbols out
//! of the program's, and RTLD_DEEPBIND, which binds its own calls to its own WPE first. The
//! app reaches it only through the functions in `Fns`, looked up by name.
//!
//! Both also register GObject types of the same names (WebKitWebView, WebKitSettings...), so
//! only one of them may be used in a process: `super::chosen` picks once.

use std::ffi::{CStr, c_char, c_double, c_int, c_uint, c_void};
use std::sync::OnceLock;

/// The library, as built (empty where there is no WPE).
static LIBRARY: &[u8] = include_bytes!(env!("NIMBRA_WPE_LIB"));

/// The glue's `NimbraWpeHost`: what WebKit's thread tells the app (`glue.c` says what each
/// is). Laid out as in C.
#[repr(C)]
pub struct Host {
    pub frame: extern "C" fn(
        ctx: *mut c_void,
        pixels: *const u8,
        size: usize,
        width: c_int,
        height: c_int,
        stride: c_int,
        damage: *const c_int,
        n_damage: c_int,
        tag: c_double,
    ),
    pub loaded: extern "C" fn(ctx: *mut c_void),
    pub ended: extern "C" fn(ctx: *mut c_void),
    pub hovered: extern "C" fn(ctx: *mut c_void, link: *const c_char),
    pub cursor: extern "C" fn(ctx: *mut c_void, name: *const c_char),
    pub decide: extern "C" fn(
        ctx: *mut c_void,
        uri: *const c_char,
        new_window: c_int,
        clicked: c_int,
    ) -> c_int,
    pub menu: extern "C" fn(ctx: *mut c_void, link: *const c_char, flags: c_int),
    pub copied: extern "C" fn(text: *const c_char),
    // The message editor's (`super::editor`).
    pub ipc: extern "C" fn(ctx: *mut c_void, message: *const c_char),
    pub caret: extern "C" fn(ctx: *mut c_void, x: c_int, y: c_int, width: c_int, height: c_int),
    pub editable: extern "C" fn(ctx: *mut c_void, editable: c_int),
    pub im_reset: extern "C" fn(ctx: *mut c_void),
    pub copied_html: extern "C" fn(html: *const c_char),
    pub guesses: extern "C" fn(ctx: *mut c_void, words: *const c_char),
}

/// A view of the glue's (`NimbraWpeView`), only ever touched on WebKit's thread.
pub type View = *mut c_void;

/// An answer to `nimbra_wpe_view_evaluate`: called once, with the data it was given.
pub type Answer = extern "C" fn(data: *mut c_void, result: *const c_char);

/// The glue's functions: one line each, as in C. Other phases add theirs here (the input
/// method's, printing's).
macro_rules! functions {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case, dead_code)]
        pub struct Fns {
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }

        /// Every function, from the library opened at `handle`; `None` if one is missing.
        fn find(handle: *mut c_void) -> Option<Fns> {
            Some(Fns {
                $($name: {
                    let name = concat!(stringify!($name), "\0");
                    // SAFETY: a live handle and a NUL-terminated name.
                    let found = unsafe { libc::dlsym(handle, name.as_ptr().cast()) };
                    if found.is_null() {
                        eprintln!("nimbra: the WPE glue has no {}", stringify!($name));
                        return None;
                    }
                    // SAFETY: the C function of that name has this signature (glue.c).
                    unsafe {
                        std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(found)
                    }
                },)*
            })
        }
    };
}

functions! {
    nimbra_wpe_init: fn(*const Host) -> c_int;
    nimbra_wpe_set_dark: fn(c_int);
    nimbra_wpe_set_clipboard_text: fn(*const c_char);
    nimbra_wpe_set_clipboard_rich: fn(*const c_char, *const c_char, *const c_char, *const u8, usize);
    nimbra_wpe_unicode_to_keyval: fn(u32) -> c_uint;
    nimbra_wpe_view_new: fn(*mut c_void, c_int, c_int, c_double) -> View;
    nimbra_wpe_view_free: fn(View);
    nimbra_wpe_view_add_script: fn(View, *const c_char);
    nimbra_wpe_view_load_html: fn(View, *const c_char);
    nimbra_wpe_view_resize: fn(View, c_int, c_int);
    nimbra_wpe_view_set_scale: fn(View, c_double);
    nimbra_wpe_view_set_zoom: fn(View, c_double);
    nimbra_wpe_view_set_visible: fn(View, c_int);
    nimbra_wpe_view_set_background: fn(View, c_double, c_double, c_double);
    nimbra_wpe_view_evaluate: fn(View, *const c_char, Answer, *mut c_void);
    nimbra_wpe_view_scroll_to: fn(View, c_double, c_double);
    nimbra_wpe_view_pointer: fn(View, c_int, c_double, c_double, c_uint, c_uint, c_uint);
    nimbra_wpe_view_scroll: fn(View, c_double, c_double, c_int, c_double, c_double, c_uint);
    nimbra_wpe_view_key: fn(View, c_int, c_uint, c_uint, c_uint);
    nimbra_wpe_view_focus: fn(View, c_int);
    nimbra_wpe_view_editing_command: fn(View, *const c_char);
    nimbra_wpe_view_terminate: fn(View);
    nimbra_wpe_editor_new: fn(*mut c_void, c_int, c_int, c_double) -> View;
    nimbra_wpe_view_menu_guess: fn(View, c_int);
    nimbra_wpe_view_key_ending: fn(View, c_uint, c_uint, c_uint, *const c_char);
    nimbra_wpe_im_preedit: fn(View, *const c_char, c_uint);
    nimbra_wpe_im_commit: fn(View, *const c_char);
}

/// Any other function of the library by name (printing's, `src/print_linux/`), for code
/// that keeps its own table; `None` without WPE or without that function.
#[allow(dead_code)] // Printing's (`src/print_linux/`), on its branch.
pub fn symbol(name: &CStr) -> Option<*mut c_void> {
    get()?;
    let handle = HANDLE.get().copied()?;
    // SAFETY: a live handle and a NUL-terminated name.
    let found = unsafe { libc::dlsym(handle.0, name.as_ptr()) };
    (!found.is_null()).then_some(found)
}

/// The library, once open (never closed).
#[derive(Clone, Copy)]
struct Handle(*mut c_void);
// SAFETY: a dlopen handle may be used from any thread.
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}
static HANDLE: OnceLock<Handle> = OnceLock::new();

/// The glue's functions, loaded once; `None` where there is no WPE (or it would not load).
pub fn get() -> Option<&'static Fns> {
    static FNS: OnceLock<Option<Fns>> = OnceLock::new();
    FNS.get_or_init(|| {
        if LIBRARY.is_empty() {
            return None;
        }
        let handle = open(LIBRARY)?;
        let _ = HANDLE.set(Handle(handle));
        find(handle)
    })
    .as_ref()
}

/// Opens the library from its bytes: from a memory file, else from a file of the user's
/// own in the runtime folder, removed once open. Never unloaded.
fn open(bytes: &[u8]) -> Option<*mut c_void> {
    memory_file(bytes)
        .or_else(|| runtime_file(bytes))
        .or_else(|| {
            eprintln!("nimbra: WPE WebKit did not load; emails show through WebKitGTK");
            None
        })
}

fn dlopen(path: &str) -> Option<*mut c_void> {
    let path = std::ffi::CString::new(path).ok()?;
    // SAFETY: a NUL-terminated path; the flags are dlopen's.
    let handle = unsafe {
        libc::dlopen(
            path.as_ptr(),
            libc::RTLD_NOW | libc::RTLD_LOCAL | libc::RTLD_DEEPBIND,
        )
    };
    if handle.is_null() {
        // SAFETY: dlerror's message, valid until the next dl call on this thread.
        let error = unsafe { libc::dlerror() };
        if !error.is_null() {
            let error = unsafe { CStr::from_ptr(error) }.to_string_lossy();
            eprintln!("nimbra: {error}");
        }
        return None;
    }
    Some(handle)
}

fn memory_file(bytes: &[u8]) -> Option<*mut c_void> {
    use std::io::Write as _;
    use std::os::fd::FromRawFd as _;
    // Executable: a kernel that seals memory files against running (vm.memfd_noexec) is
    // asked to let this one; an older one does not know the flag.
    const MFD_EXEC: libc::c_uint = 0x0010;
    let name = c"nimbra-wpe";
    // SAFETY: a NUL-terminated name and memfd_create's flags.
    let mut fd = unsafe { libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC | MFD_EXEC) };
    if fd < 0 {
        fd = unsafe { libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC) };
    }
    if fd < 0 {
        return None;
    }
    // SAFETY: a file descriptor just made, owned from here on.
    let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
    file.write_all(bytes).ok()?;
    // The mapping stays once open; the file goes with `file`.
    dlopen(&format!("/proc/self/fd/{fd}"))
}

fn runtime_file(bytes: &[u8]) -> Option<*mut c_void> {
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    // The user's own folder, which no one else can write in.
    let dir = std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    let path = dir.join(format!("nimbra-wpe-{}.so", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(&path)
        .ok()?;
    let written = file.write_all(bytes).is_ok();
    drop(file);
    let handle = written.then(|| dlopen(path.to_str()?)).flatten();
    let _ = std::fs::remove_file(&path);
    handle
}
