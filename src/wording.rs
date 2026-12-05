//! Words that name the computer. The copy is written for the Mac; elsewhere this rewrites
//! the parts that would be wrong: the device, where secrets are kept, and ⌘.

/// `text` as it reads on this system: unchanged on a Mac. On Windows "this Mac" is "this
/// PC", the Keychain is Windows Credential Manager, macOS is Windows and the Dock the
/// taskbar; on Linux "this Mac" is "this computer", the Keychain is the login keyring (the
/// Secret Service), macOS is Linux or "your system", and the Dock the dock. ⌘ is Ctrl on
/// both. Every notice goes through it (`toast.rs`), and other copy where it is written.
pub fn local(text: &str) -> String {
    if cfg!(target_os = "macos") {
        return text.to_string();
    }
    if cfg!(target_os = "linux") {
        return text
            .replace("your Mac’s keychain", "your login keyring")
            .replace("in your Keychain", "in your login keyring")
            .replace("in the Keychain", "in the keyring")
            .replace("from the Keychain", "from the keyring")
            .replace("Keychain", "keyring")
            .replace("if macOS asks", "if your desktop asks")
            .replace("macOS may be asking", "Your desktop may be asking")
            .replace("this Mac", "this computer")
            .replace("macOS versions", "Linux versions")
            .replace("macOS did not", "Your system did not")
            .replace("Shown in the Dock", "Shown on the app’s icon in the dock")
            .replace(
                "System Settings › Notifications",
                "your desktop’s notification settings",
            )
            .replace('⌘', "Ctrl+");
    }
    text.replace("your Mac’s keychain", "Windows Credential Manager")
        .replace("in your Keychain", "in Windows Credential Manager")
        .replace("in the Keychain", "in Credential Manager")
        .replace("from the Keychain", "from Credential Manager")
        .replace("Keychain", "Credential Manager")
        .replace("if macOS asks", "if Windows asks")
        .replace("macOS may be asking", "Windows may be asking")
        .replace("this Mac", "this PC")
        .replace("macOS versions", "Windows versions")
        .replace("macOS did not", "Windows did not")
        .replace("Shown in the Dock", "Shown on the taskbar")
        .replace(
            "System Settings › Notifications",
            "Settings › System › Notifications",
        )
        .replace('⌘', "Ctrl+")
}

#[cfg(test)]
mod tests {
    use super::local;

    #[test]
    fn names_the_system_in_the_usage_counts() {
        let line = "one count with the app and macOS versions";
        let want = if cfg!(target_os = "macos") {
            line
        } else if cfg!(target_os = "linux") {
            "one count with the app and Linux versions"
        } else {
            "one count with the app and Windows versions"
        };
        assert_eq!(local(line), want);
    }

    #[test]
    fn notices_name_this_system() {
        let line = "macOS did not make Nimbra the default mail app. It is kept on this Mac.";
        let want = if cfg!(target_os = "macos") {
            line
        } else if cfg!(target_os = "linux") {
            "Your system did not make Nimbra the default mail app. It is kept on this computer."
        } else {
            "Windows did not make Nimbra the default mail app. It is kept on this PC."
        };
        assert_eq!(local(line), want);
        let badge = "Shown in the Dock, also while Nimbra is closed.";
        assert!(cfg!(target_os = "macos") || !local(badge).contains("Dock"));
    }

    #[test]
    fn reads_as_this_system() {
        let line = "Mail on this Mac is locked with a key kept only in your Keychain.";
        if cfg!(target_os = "macos") {
            assert_eq!(local(line), line);
        } else if cfg!(target_os = "linux") {
            assert_eq!(
                local(line),
                "Mail on this computer is locked with a key kept only in your login keyring."
            );
            assert_eq!(local("⌘B and ⌘I"), "Ctrl+B and Ctrl+I");
            assert_eq!(
                local("Could not read your sign-in from the Keychain. Allow access if macOS asks."),
                "Could not read your sign-in from the keyring. Allow access if your desktop asks."
            );
        } else {
            assert_eq!(
                local(line),
                "Mail on this PC is locked with a key kept only in Windows Credential Manager."
            );
            assert_eq!(local("⌘B and ⌘I"), "Ctrl+B and Ctrl+I");
        }
    }
}
