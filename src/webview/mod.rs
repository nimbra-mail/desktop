//! "Show original": the email's own HTML in a system web view placed inside the window.
//!
//! Email HTML is untrusted, so the view is locked down:
//! - The mail's JavaScript never runs. The policy below allows no script (`script-src
//!   'none'`), and on macOS the web view's JavaScript is off as well. The only scripts that
//!   run are Nimbra's own, put in by the app: `dark_mail.js`, which only reads and sets
//!   colours (on macOS in a WebKit world of its own), and on Windows a few lines that hand
//!   scrolling to the app. (WebView2 runs no event listener of a script while JavaScript is
//!   off, so on Windows it is on and the policy alone stops the mail's.)
//! - A Content-Security-Policy blocks everything remote: no scripts, frames, fonts, media,
//!   form posts or `<base>` tricks. Remote images load only after the user asks.
//! - It can never navigate. Clicked links are checked and handed to the system browser;
//!   navigations the mail starts by itself (a meta refresh needs no script) go nowhere, and
//!   pop-ups are refused. wry reports only the URL, so telling a click apart asks WebKit or
//!   WebView2 itself.
//! - `<link>` tags are made inert: the policy cannot stop a preconnect, which tells the
//!   sender the mail was opened even with images blocked.
//! - It runs in a non-persistent (incognito) store, so mail cannot set lasting cookies.
//!
//! ## Platforms
//!
//! This file holds what every platform shares: the page (`document`), its policy, which
//! navigations may leave (`leaves_app`, `navigation`), how tall the email is (`MEASURE`),
//! what of it shows (`visible_part`) and where a followed link goes (`follow_link`). Each
//! platform has one file with an `HtmlView` of the same methods and `SNAPSHOT_FORMAT`:
//! `macos.rs` (WKWebView), `windows.rs` (WebView2) and `other.rs` (none yet: the app keeps
//! its own reader). Every view must:
//! - keep the rules above;
//! - place the whole email in its column and show only the part inside it, short of what
//!   the app draws over it from the left, around a hole for what it draws on top, with
//!   clicks outside that part going to the app (`place`, `set_left`, `set_hole`);
//! - give up and down scrolling over the email to the conversation;
//! - follow the app's theme, and darken light mail when asked (`set_dark`);
//! - say when its page has loaded, how tall it is, and when its process went;
//! - take a picture of the email for the app to draw while things move (`snapshot`);
//! - copy, print, and give the keyboard back to the app (`copy`, `print`, `blur`).
//!
//! `docs/platforms.md` says how the app handles the differences between systems.

/// Puts the policy above in front of the email's own document.
///
/// The email is left as the sender wrote it: no wrapper element, and only zero-specificity
/// defaults (see [`DEFAULTS`]), because anything stronger changes how table-based email
/// layouts size their columns. The
/// policy `<meta>` comes first, so it lands in `<head>` and applies before anything in the
/// message is parsed; the message's own `<head>` (including its `color-scheme` and its
/// dark-mode styles) then merges into the same head.
/// What a message looks like when it brings no styling of its own: a readable sans-serif
/// with some margin, as mail clients show it, not the browser's bare serif page.
///
/// `:where()` gives these rules zero specificity, so anything the email sets wins, and they
/// only touch inherited text properties, never table or image sizing. The body also holds
/// its children's margins (`flow-root`, where they would otherwise run out past it), so its
/// box is as tall as the email, which is how tall the email's view is made (`MEASURE`).
///
/// The one rule that does win is the space around the email: 20pt on every side, as the
/// subject and sender above it have (in line with the toolbar's first icon), whatever margins the email sets (many set none, and
/// their content would touch the edges). It is the page's padding, so the email's own
/// background still fills the view (a body's background spreads to the whole page).
const DEFAULTS: &str = ":where(html){font:14px/1.5 Geist,-apple-system,BlinkMacSystemFont,'Helvetica Neue',Arial,sans-serif}\
html{padding:20px!important}body{margin:0!important}:where(body){display:flow-root}\
:where(pre,code,tt){font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:0.92em}";

/// How much an email in its own formatting is zoomed at the mail text size: as much larger
/// or smaller than Default as the reader's text is (1 at Default).
pub fn zoom_for(size: crate::settings::TextSize) -> f32 {
    size.metrics().0 / crate::settings::TextSize::Default.metrics().0
}

/// How tall the email is, in CSS pixels: its body (the page's padding included), however
/// tall the view showing it is; the body holds its children's margins (`DEFAULTS`). A page
/// that still runs past the view (something placed outside the body) is as tall as it
/// scrolls. Run by the app, not the mail; fixed text.
const MEASURE: &str = "(function(){var d=document.documentElement,b=document.body;\
if(!b)return 0;var s=getComputedStyle(d),r=b.getBoundingClientRect(),y=window.scrollY;\
var h=Math.max(r.bottom+y,r.top+y+b.scrollHeight)+parseFloat(s.paddingBottom||0);\
if(d.scrollHeight>window.innerHeight+1)h=Math.max(h,d.scrollHeight);\
return Math.ceil(h);})()";

/// The height `MEASURE` answered, in points at `zoom`.
fn measured(answer: &str, zoom: f32) -> Option<f32> {
    let css: f32 = answer.trim().parse().ok()?;
    (css.is_finite() && css > 0.).then(|| (css * zoom).ceil())
}

#[cfg_attr(target_os = "windows", allow(dead_code))]
pub fn document(body: &str, images: bool) -> String {
    document_with(body, images, "")
}

/// `document`, with `head` (the platform's own, made by the app) after the defaults and
/// before the mail.
fn document_with(body: &str, images: bool, head: &str) -> String {
    let img = if images { "data: https:" } else { "data:" };
    format!(
        "<!doctype html><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; \
         script-src 'none'; img-src {img}; font-src data:; style-src 'unsafe-inline'; form-action 'none'; \
         base-uri 'none'\">\
         <meta http-equiv=\"x-dns-prefetch-control\" content=\"off\">\
         <style>{}</style><style>{DEFAULTS}</style>{head}{}",
        geist(),
        without_links(body)
    )
}

/// One of the app's fonts as an `@font-face` rule with a `data:` source: a web view cannot
/// see the fonts the app registers, and its pages load nothing from outside.
pub(crate) fn font_face(family: &str, weight: &str, bytes: &[u8]) -> String {
    use base64::Engine as _;
    format!(
        "@font-face{{font-family:'{family}';font-weight:{weight};font-style:normal;\
         src:url(data:font/ttf;base64,{}) format('truetype')}}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

/// Geist for emails that choose no font of their own (`DEFAULTS`): regular, and semibold
/// for anything bolder (as the message editor has it), made once.
fn geist() -> &'static str {
    static FACES: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    FACES.get_or_init(|| {
        font_face(
            "Geist",
            "100 500",
            include_bytes!("../../assets/fonts/Geist-Regular.ttf"),
        ) + &font_face(
            "Geist",
            "600 900",
            include_bytes!("../../assets/fonts/Geist-SemiBold.ttf"),
        )
    })
}

/// What of `seen` (x, y, width, height in window points) is right of `left`, where the
/// app's own drawing floats over the window from its left edge: the floating sidebar.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn right_of(seen: (f32, f32, f32, f32), left: f32) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = seen;
    let from = x.max(left).min(x + w);
    (from, y, (x + w - from).max(0.), h)
}

/// The mail with each `<link` start tag renamed to `<meta`, which is also empty, also allowed
/// in the head, and ignores `rel` and `href`. Nothing is lost, as the policy blocks all a
/// link could load. No parser is needed: a tag's name can only be written out literally
/// (entities and NULs cannot spell one), in any letter case.
pub(crate) fn without_links(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut done = 0;
    for (at, _) in html.match_indices('<') {
        let tag = &html.as_bytes()[at + 1..];
        if tag.len() >= 4
            && tag[..4].eq_ignore_ascii_case(b"link")
            && matches!(
                tag.get(4),
                None | Some(b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | b'/' | b'>')
            )
        {
            out.push_str(&html[done..at]);
            out.push_str("<meta");
            done = at + 5;
        }
    }
    out.push_str(&html[done..]);
    out
}

/// Only web and mail links may leave the app.
fn is_external_link(link: &str) -> bool {
    url::Url::parse(link).is_ok_and(|url| matches!(url.scheme(), "http" | "https" | "mailto"))
}

/// Nimbra's script that gives light mail a dark page; see the file.
#[cfg(any(target_os = "macos", target_os = "windows", test))]
const DARK_MAIL: &str = include_str!("dark_mail.js");

/// A navigation is handed to the system only for a followed link to the web or mail.
fn leaves_app(link: &str, followed: bool) -> bool {
    followed && is_external_link(link)
}

/// What WebView2 may do with a navigation.
#[cfg(any(target_os = "windows", test))]
#[derive(Debug, PartialEq)]
enum Navigation {
    /// The document Nimbra handed it.
    Load,
    /// A clicked link, for the system to open. The view stays where it is.
    Open,
    Stop,
}

/// `loads` is how many documents Nimbra handed the view that have not started yet. WebView2
/// starts each as a navigation to a data URL (or about:blank), and counts it as the user's
/// own, as it does everything an app asks of it. So a load is told by its URL and by one
/// being due, never by the click flag; at any other time those URLs go nowhere.
#[cfg(any(target_os = "windows", test))]
fn navigation(link: &str, clicked: bool, loads: u32) -> Navigation {
    if loads > 0 && (link == "about:blank" || link.starts_with("data:text/html")) {
        Navigation::Load
    } else if leaves_app(link, clicked) {
        Navigation::Open
    } else {
        Navigation::Stop
    }
}

/// A followed link: a `mailto:` one opens Nimbra's composer (from `account`, the mail's,
/// in `window`), any other goes to the system's browser. Only for links `leaves_app` let
/// through.
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn follow_link(link: &str, account: Option<String>, window: gpui::AnyWindowHandle) {
    if !crate::integration::mailto_from_mail(link, account, Some(window)) {
        open_in_browser(link);
    }
}

/// Hands a checked link to the system, as a plain argument (never through a shell).
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn open_in_browser(link: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("/usr/bin/open")
        .arg(link)
        .spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", link])
        .spawn();
}

/// What of the email shows: the part of `full` inside `clip` (x, y, width and height in
/// window points), short of whatever the app draws over the window from its left edge to
/// `left` (`right_of`).
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
fn visible_part(full: Bounds, clip: Bounds, left: f32) -> Bounds {
    let (x, y, w, h) = full;
    let from_left = x.max(clip.0);
    let top = y.max(clip.1);
    let right = (x + w).min(clip.0 + clip.2);
    let bottom = (y + h).min(clip.1 + clip.3);
    right_of(
        (
            from_left,
            top,
            (right - from_left).max(0.),
            (bottom - top).max(0.),
        ),
        left,
    )
}

/// x, y, width and height, in window points.
type Bounds = (f32, f32, f32, f32);

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{HtmlView, SNAPSHOT_FORMAT};

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::{HtmlView, SNAPSHOT_FORMAT};

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod other;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub use other::{HtmlView, SNAPSHOT_FORMAT};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_email_is_clipped_short_of_what_floats_in_from_the_left() {
        let seen = (0., 100., 800., 500.);
        // Nothing over it, or something left of it: all of it shows.
        assert_eq!(right_of(seen, 0.), seen);
        assert_eq!(
            right_of((300., 100., 500., 500.), 260.),
            (300., 100., 500., 500.)
        );
        // The sidebar 260 pt in: the rest shows, where it was, as tall.
        assert_eq!(right_of(seen, 260.), (260., 100., 540., 500.));
        // Past its right edge: none of it.
        assert_eq!(right_of(seen, 900.), (800., 100., 0., 500.));
    }

    #[test]
    fn policy_blocks_remote_content_until_images_are_allowed() {
        let blocked = document("<p>Hi</p>", false);
        assert!(blocked.contains("default-src 'none'"));
        assert!(blocked.contains("img-src data:;"));
        // Fonts only from inside the page (Geist, for emails that choose none).
        assert!(blocked.contains("font-src data:;") && !blocked.contains("font-src data: http"));
        assert!(blocked.contains("@font-face{font-family:'Geist'"));
        assert!(blocked.contains("form-action 'none'") && blocked.contains("base-uri 'none'"));
        // No script of the mail runs, whatever the web view allows (Windows runs Nimbra's
        // own, which the policy does not stop).
        assert_eq!(blocked.matches("script-src").count(), 1);
        assert!(blocked.contains("script-src 'none';"));
        assert!(document("<p>Hi</p>", true).contains("img-src data: https:;"));
        // The policy precedes the message, and the message is not wrapped or restyled.
        let policy = blocked.find("Content-Security-Policy").unwrap();
        assert!(policy < blocked.find("<p>Hi</p>").unwrap());
        assert!(!blocked.contains("<body>"));
        // Our defaults never outrank the email's own styles or touch its layout, except for
        // the space around it (the page's padding and the body's margin).
        let space = ["html{padding:20px!important", "body{margin:0!important"];
        assert!(
            DEFAULTS
                .split('}')
                .filter(|rule| !rule.is_empty())
                .all(|rule| rule.starts_with(":where(") || space.contains(&rule))
        );
        assert!(!DEFAULTS.contains("max-width") && !DEFAULTS.contains("overflow-wrap"));
    }

    #[test]
    fn an_emails_height_is_read_in_points() {
        assert_eq!(measured("412", 1.), Some(412.));
        assert_eq!(measured("100.2", 1.25), Some(126.));
        for bad in ["0", "-3", "null", "\"x\"", "NaN", "Infinity", ""] {
            assert_eq!(measured(bad, 1.), None, "{bad}");
        }
    }

    #[test]
    fn dns_prefetch_is_off_before_the_message_starts() {
        let page = document("<a href=\"https://x.example\">x</a>", true);
        let off = page.find("<meta http-equiv=\"x-dns-prefetch-control\" content=\"off\">");
        assert!(off.is_some_and(|at| at < page.find("<a href").unwrap()));
    }

    #[test]
    fn the_dark_mail_script_only_touches_colours() {
        let code: String = DARK_MAIL
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect();
        for sink in [
            "innerHTML",
            "outerHTML",
            "insertAdjacent",
            "document.write",
            "eval(",
            "Function(",
            "fetch(",
            "XMLHttpRequest",
            "WebSocket",
            "sendBeacon",
            "postMessage",
            "messageHandlers",
            "location",
            "createElement",
            "setAttribute",
            "http:",
            "https:",
            "url(",
        ] {
            assert!(!code.contains(sink), "{sink}");
        }
        assert!(!DARK_MAIL.contains('\0'));
        // The page it paints is the surface around it.
        assert!(code.contains("const SURFACE = [14, 14, 20]"));
    }

    #[test]
    fn the_dark_mail_script_darkens_every_page_unless_given_a_mark() {
        // macOS puts it in only for pages to darken; Windows makes it ask for a mark
        // (`windows::dark_script`) by replacing this line.
        assert_eq!(DARK_MAIL.matches("const ONLY_WITH = null;").count(), 1);
    }

    #[test]
    fn a_platforms_own_head_goes_after_the_defaults_and_before_the_mail() {
        let page = document_with("<p>hi</p>", false, "<meta name=\"own\">");
        let defaults = page.find(DEFAULTS).unwrap();
        let own = page.find("<meta name=\"own\">").unwrap();
        assert!(defaults < own && own < page.find("<p>hi</p>").unwrap());
        assert_eq!(
            document("<p>hi</p>", false),
            document_with("<p>hi</p>", false, "")
        );
    }

    #[test]
    fn link_tags_are_inert() {
        for tag in [
            "<link rel=preconnect href=x>",
            "<LiNk\trel=preconnect>",
            "<link/rel=preconnect>",
            "<link\nrel=preconnect>",
            "<link\r\nrel=preconnect>",
            "<link\x0crel=preconnect>",
            "<link>",
            "<<link rel=preconnect>",
            "é<link rel=preconnect>ü",
            "<link",
        ] {
            let page = document(tag, false).to_ascii_lowercase();
            assert!(!page.contains("<link"), "{tag:?}");
        }
        for same in [
            "<linkbox>",
            "a link",
            "&lt;link&gt;",
            "</p>",
            "<p>héllo</p>",
        ] {
            assert_eq!(without_links(same), same);
        }
    }

    #[test]
    fn on_windows_only_our_loads_and_clicked_links_go_anywhere() {
        use Navigation::{Load, Open, Stop};
        let ours = "data:text/html;charset=utf-8;base64,PHA-";
        for (link, clicked, loads, wanted) in [
            (ours, false, 1, Load),
            // WebView2 says a load the app asked for is the user's.
            (ours, true, 1, Load),
            ("about:blank", true, 1, Load),
            // None of ours is due.
            (ours, false, 0, Stop),
            (ours, true, 0, Stop),
            ("about:blank", true, 0, Stop),
            // A refresh or a redirect, even while a load of ours is waiting.
            ("https://example.com/a", false, 1, Stop),
            ("mailto:a@b.co", false, 1, Stop),
            ("ms-msdt:/id", false, 1, Stop),
            ("https://example.com/a", true, 0, Open),
            ("mailto:a@b.co", true, 0, Open),
            ("file:///c:/windows/system32/calc.exe", true, 0, Stop),
            ("ms-msdt:/id", true, 0, Stop),
        ] {
            assert_eq!(
                navigation(link, clicked, loads),
                wanted,
                "{link} {clicked} {loads}"
            );
        }
    }

    #[test]
    fn mail_cannot_open_the_browser_by_itself() {
        assert!(leaves_app("https://example.com/a", true));
        assert!(!leaves_app("https://example.com/a", false));
        assert!(!leaves_app("mailto:a@b.co", false));
        assert!(!leaves_app("file:///etc/passwd", true));
    }

    #[test]
    fn only_web_and_mail_links_leave_the_app() {
        assert!(is_external_link("https://example.com/a"));
        assert!(is_external_link("mailto:a@b.co"));
        for bad in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "about:blank",
            "x-apple:foo",
            "not a url",
        ] {
            assert!(!is_external_link(bad), "{bad}");
        }
    }
}
