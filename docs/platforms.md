# Platforms

Nimbra is built for macOS first. The same code builds for Windows (a work in progress on
the `poc/windows` branch), and Linux is the next system it should run on. This page says how
the app keeps one codebase across them, and what each part does on each system.

## The rule: the app says what, a platform file says how

Screens, settings, mail and keys are written once. Whatever differs between systems sits
behind a small module with one function or type per capability, and the system-specific
code lives in that module only:

- **One module per capability.** The rest of the app calls `folders::data()`,
  `webview::HtmlView::place(...)` or `wording::local(...)` and never asks which system it is
  on.
- **`cfg` inside the module, not at the call site.** A screen does not grow
  `#[cfg(target_os = "windows")]` branches. When a capability has no equivalent on a
  system, its module gives a version that does nothing, or the closest fallback, with the
  same signature.
- **A file per platform when the code is large.** `src/webview/` has `mod.rs` (what every
  platform shares, and the contract each one keeps), `macos.rs`, `windows.rs` and
  `other.rs` (the fallback for systems with no version yet). Small differences stay in one
  file with `cfg` on the few lines that differ (`src/folders.rs`).
- **macOS behaviour does not change** to make room for another system. A platform file
  matches the Mac's behaviour with its own system's means. Shared code that is moved out
  of a Mac file must compute the same results (keep or add a test that says so).
- **Tests run on every system's CI.** A test that spells out something that differs by
  system (a key's label, a binding) states the expectation per system, or is marked
  `#[cfg(target_os = "macos")]` with a twin for the others.

To add Linux: give each module below a Linux version (often the fallback already works),
then add a CI job like `.github/workflows/windows.yml`.

## What differs, and where

| Capability | Module | macOS | Windows | Elsewhere |
| --- | --- | --- | --- | --- |
| App folders | `src/folders.rs` | `~/Library/Application Support`, `~/Library/Caches` | `%APPDATA%`, `%LOCALAPPDATA%` | XDG folders |
| Sign-ins | nimbra-core (`keyring`) | Keychain | Credential Manager | not yet |
| Words that name the computer | `src/wording.rs` | as written | this PC, Credential Manager, Ctrl | as Windows |
| Key labels | `src/shortcuts.rs` (`shown`, `glyph`) | ⇧⌘B | Ctrl+Shift+B | as Windows |
| `cmd` in key bindings | GPUI (`patches/gpui.patch`) | ⌘ | Ctrl | Ctrl |
| Emails in their own formatting | `src/webview/` | WKWebView | WebView2 | none: the app's own reader |
| Message editor | `src/editor.rs` | WKWebView | WebView2 | none |
| System events (links, wake, appearance) | `src/integration.rs` | AppKit | not yet | none |
| Notifications, badge, open at login | `src/notify.rs`, `src/system.rs` | UserNotifications, Dock | not yet | none |
| Sidebar glass | `src/blur.rs`, `src/wallpaper.rs` | blurred wallpaper | flat | flat |
| Updates | `src/update.rs` | the app's own updater | not yet (skipped) | none |
| Apple Contacts | `src/system_contacts.rs` | Contacts framework | none | none |
| Window frame and title bar | `src/main.rs`, GPUI | the app's own | the system's | the system's |

## Emails in their own formatting

`src/webview/mod.rs` lists what every platform's view must do. How each system does it:

| What | macOS (`macos.rs`) | Windows (`windows.rs`) |
| --- | --- | --- |
| The mail's scripts | blocked by the page's policy, and the web view's JavaScript off | blocked by the page's policy (JavaScript is on for Nimbra's own scripts: WebView2 runs none of their listeners without it) |
| Remote content, forms, `<base>`, `<link>` | blocked by the page's policy (shared) | the same |
| Links | a click goes to the browser, `mailto:` to Nimbra's composer, nothing else leaves (WebKit's navigation type) | the same (WebView2's `IsUserInitiated`) |
| Downloads, pop-ups | refused | refused |
| Shown inside its column | a clipping view around the web view | the view window's region |
| What the app draws on top (a floating reply) | a mask with a click-through view | a hole in the region (clicks there reach the app) |
| The sidebar sliding over it | the clip stops short of it | the region stops short of it |
| Scrolling over it | up and down go to the conversation (AppKit) | the same (the page hands the wheel to the app) |
| Very tall emails | one view as tall as the email | a view at most 4000 pt tall, its page scrolled to the part on screen |
| Theme | the view's appearance | DevTools media emulation, this view only |
| Darkening light mail | `dark_mail.js` in its own WebKit world, put in for pages to darken | `dark_mail.js` in every page, acting only on a page carrying this view's random mark |
| Its picture while things move | WebKit snapshot (TIFF) | WebView2 preview capture (PNG) |
| Copy, print | WebKit's own | WebView2's own; the print page sets the paper's margins |
| Its process going | reported, the view is made again | the same |

## Building and testing on Windows

CI builds, lints and tests on `windows-latest` (`.github/workflows/windows.yml`) and
uploads `nimbra.exe` (unsigned). Building on a PC needs Rust (MSVC), the Visual Studio Build
Tools, Strawberry Perl and NASM: `cargo build --release --features vendored-openssl`. From a Mac, `cargo xwin clippy --target x86_64-pc-windows-msvc` type-checks
the Windows build without linking it.
