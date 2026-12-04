//! One Nimbra at a time for each user. Two copies would open the same encrypted stores and
//! settings at once. A Mac never starts a second copy of an app (Launch Services brings
//! the running one forward). On Windows a second launch (the Start menu, a shortcut) would,
//! so it brings the running one's window forward and ends, handing it the link it was
//! started with (a click on a notification) if it was.

/// Whether this is the only Nimbra running for this user. When it is not, the running one
/// has been brought forward and this one should end without opening anything.
pub fn claim() -> bool {
    platform::claim()
}

#[cfg(target_os = "windows")]
mod platform {
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    use windows::core::w;

    pub fn claim() -> bool {
        // Named in this sign-in session only (`Local\`): another user on the PC runs their own.
        // SAFETY: plain Win32 calls with constant strings.
        let mutex = unsafe { CreateMutexW(None, true, w!("Local\\Nimbra.OneInstance")) };
        // The handle is never closed: the mutex is held until the process ends, when Windows
        // lets it go.
        if mutex.is_err() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
            // The only one, or cannot tell: better to run than to refuse to start.
            return true;
        }
        let handed = crate::notify::launch_link().is_some_and(|link| crate::notify::forward(&link));
        if !handed {
            bring_forward();
        }
        false
    }

    /// The running Nimbra's main window (GPUI's window class, titled Nimbra), restored if
    /// minimized and put in front. A launch from the Start menu may put a window in front.
    fn bring_forward() {
        // SAFETY: plain Win32 calls on a window handle Windows just gave.
        unsafe {
            let Ok(window) = FindWindowW(w!("Zed::Window"), w!("Nimbra")) else {
                return;
            };
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            let _ = SetForegroundWindow(window);
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    /// macOS keeps one copy itself; elsewhere there is no guard yet.
    pub fn claim() -> bool {
        true
    }
}
