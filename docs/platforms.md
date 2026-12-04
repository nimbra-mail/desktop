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
| Notifications | `src/notify.rs`, `src/notify_windows.rs` | UserNotifications | toasts; a click comes back as a `nimbra:` link | none |
| Unread count on the app's icon | `src/system.rs`, `src/taskbar.rs` | the Dock's badge | a red count over the taskbar button | none |
| Open at login | `src/system.rs` | Login Items | not yet | none |
| Sidebar glass | `src/blur.rs`, `src/wallpaper.rs` | blurred wallpaper | flat | flat |
| Updates | `src/update.rs` | the app's own updater | not yet (skipped) | none |
| Apple Contacts | `src/system_contacts.rs` | Contacts framework | none | none |
| Window frame and title bar | `src/main.rs`, GPUI | the app's own | the system's | the system's |
| One copy running | `src/one_instance.rs` | macOS's own | a named mutex; a second launch brings the first forward | not yet |
| Icon and version of the program | `build.rs`, `assets/windows/nimbra.ico` | the bundle (`scripts/bundle-macos.sh`) | resources in nimbra.exe | none |
| Installing | `scripts/bundle-macos.sh`, `windows/installer.iss` | a DMG | an installer for this user (Inno Setup) | none |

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

## Notifications on Windows

`src/notify_windows.rs` gives a toast what the Mac's banner has: the sender and subject, the
sender's picture in a circle, Archive and Mark as Read, one per thread (shown again, it
replaces the one before), grouped by account, taken away when the thread is read or
archived in Nimbra, and Nimbra's own chime.

- Nimbra names itself to Windows at start, for this user (`HKCU`): its toasts' name and
  icon under the id `com.riangle.nimbra` (the Start menu shortcut carries the same id),
  and the `nimbra:` link a toast opens. The installer takes both away on uninstall.
- A click opens that link. Windows starts `nimbra.exe` with it; a second Nimbra hands it
  to the running one through a message-only window and ends. The link carries a random key
  kept in `%APPDATA%\Nimbra\notification-key`, and a link without it only brings Nimbra
  forward, so a web page opening `nimbra:` links can't archive anything.
- Windows plays only its own sounds for an app outside the Store, so the toast is silent
  and Nimbra plays `assets/sounds/mail.wav` itself, unless Windows is in Do not disturb, a
  presentation or a full-screen game.
- Settings › Notifications says when Windows has turned Nimbra's toasts off (Settings ›
  System › Notifications).

## Building and testing on Windows

CI builds, lints and tests on `windows-latest` (`.github/workflows/windows.yml`) and
uploads `nimbra.exe` (unsigned). Building on a PC needs Rust (MSVC), the Visual Studio Build
Tools, Strawberry Perl and NASM: `cargo build --release --features vendored-openssl`. From a Mac, `cargo xwin clippy --target x86_64-pc-windows-msvc` type-checks
the Windows build without linking it.

### Installer

CI builds `Nimbra-Setup-<version>.exe` from `windows/installer.iss` (Inno Setup 6) and
uploads it as `nimbra-windows-setup`. It installs for the signed-in user only, in
`%LOCALAPPDATA%\Programs\Nimbra`, so it needs no administrator password, and adds Nimbra to
the Start menu (a desktop shortcut if chosen) and to Settings > Apps for uninstalling.
Mail and settings stay in `%APPDATA%\Nimbra` and are kept when Nimbra is uninstalled.

- Like the Mac release, the build carries the Google and Microsoft sign-in clients and the
  usage counts' write-only key, from the repository secrets `NIMBRA_GOOGLE_CLIENT_ID`,
  `NIMBRA_GOOGLE_CLIENT_SECRET`, `NIMBRA_MICROSOFT_CLIENT_ID` and `NIMBRA_POSTHOG_KEY` (the
  same values as `~/.config/nimbra/oauth.env` and `build.env`). Launches are counted with
  `os` = `windows`, Mac ones with `macos` (`src/usage.rs`).
- `nimbra.exe` is built with the C runtime inside (`+crt-static`), so no Visual C++
  Redistributable is needed.
- WebView2 is part of Windows 11. On a PC without it, the installer runs Microsoft's
  WebView2 setup, which CI downloads and checks is signed by Microsoft.
- A running Nimbra is asked to quit before its files are replaced, so the same installer
  updates it (`/VERYSILENT` for the updater, once there is one).
- Not yet: registering Nimbra as the mail app for `mailto:` links. A link would need to
  reach a Nimbra already running, not only start one.

To build it on a PC: install Inno Setup 6, put `nimbra.exe` and `MicrosoftEdgeWebview2Setup.exe`
in a folder, then `ISCC /DAppVersion=<version> /DSourceDir=<folder> windows\installer.iss`.
Signing, when it is set up, signs `nimbra.exe` before it goes into the installer, and then
the installer.

### Signing

Windows has no notarization: a signed `nimbra.exe` (Authenticode) shows Nimbra's name as its
publisher, and SmartScreen stops warning once signed downloads have built a reputation.
CI signs with Azure Artifact Signing (formerly Trusted Signing), where Microsoft holds the
key and checks who we are. Nothing secret is stored in the repo or in GitHub: the `sign`
job in `.github/workflows/windows.yml` signs in to Azure with GitHub's short-lived OIDC
token, and Azure accepts it only from this repo's `windows-signing` environment.

The job is off until the repository variable `WINDOWS_SIGNING` is `on`. To set it up:

1. In Azure, an Artifact Signing account and a Public Trust certificate profile, once the
   organization's identity validation is approved.
2. An app registration (Microsoft Entra ID) with a federated credential for GitHub:
   organization `nimbra-mail`, repository `desktop`, entity type Environment,
   environment `windows-signing`. Give it the **Artifact Signing Certificate Profile
   Signer** role on the certificate profile, and nothing else.
3. In GitHub, the `windows-signing` environment, limited to the branches that may sign
   (deployment branches), with secrets `AZURE_CLIENT_ID`, `AZURE_TENANT_ID` and
   `AZURE_SUBSCRIPTION_ID`, and variables `ARTIFACT_SIGNING_ENDPOINT` (the account's
   region, such as `https://weu.codesigning.azure.net/`), `ARTIFACT_SIGNING_ACCOUNT`
   and `ARTIFACT_SIGNING_PROFILE`.
4. The repository variable `WINDOWS_SIGNING` = `on`.

The signed file is uploaded as `nimbra-windows-signed`; the job fails unless Windows reads
its signature as valid and timestamped. An installer, once there is one, is signed the
same way after it is built.
