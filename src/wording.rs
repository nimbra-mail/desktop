//! Words that name the computer. The copy is written for the Mac; elsewhere this rewrites
//! the parts that would be wrong: the device, where secrets are kept, and ⌘.

/// `text` as it reads on this system: unchanged on a Mac; elsewhere "this Mac" is "this PC",
/// the Keychain is Windows Credential Manager, and ⌘ is Ctrl.
pub fn local(text: &str) -> String {
    if cfg!(target_os = "macos") {
        return text.to_string();
    }
    text.replace("your Mac’s keychain", "Windows Credential Manager")
        .replace("in your Keychain", "in Windows Credential Manager")
        .replace("in the Keychain", "in Credential Manager")
        .replace("this Mac", "this PC")
        .replace('⌘', "Ctrl+")
}

#[cfg(test)]
mod tests {
    use super::local;

    #[test]
    fn reads_as_this_system() {
        let line = "Mail on this Mac is locked with a key kept only in your Keychain.";
        if cfg!(target_os = "macos") {
            assert_eq!(local(line), line);
        } else {
            assert_eq!(
                local(line),
                "Mail on this PC is locked with a key kept only in Windows Credential Manager."
            );
            assert_eq!(local("⌘B and ⌘I"), "Ctrl+B and Ctrl+I");
        }
    }
}
