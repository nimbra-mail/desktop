//! The start of a large email, which shows while the whole is read and laid out: how long that
//! takes grows with the email, its first screen does not.

use std::collections::HashSet;

/// How much of an email's HTML (bytes) is taken for each point of the screen's height, and at
/// least. What is no text and draws little counts little (`COUNTED`).
const A_POINT: f32 = 60.;
const LEAST: usize = 48 << 10;

/// The email is this many times as long at least: a shorter one is soon there whole.
const TIMES: usize = 4;

/// The most a tag counts for, however long it is (a `data:` picture).
const COUNTED: usize = 500;

/// The most style sheets from further down the email (bytes) that go with its start.
const STYLES: usize = 256 << 10;

/// The start of `body`, enough to fill `screen` points, when it is worth showing by itself. It
/// ends before a tag, so what is open there is closed by the parser, and the style sheets after
/// it come with it, as they hold for all of the email. `None` also where the email has more than
/// `most` elements, as it may be shown otherwise than its start then, and where a word a search
/// found is further down: the email opens there.
pub(super) fn of(body: &str, screen: f32, most: usize) -> Option<String> {
    let enough = ((screen * A_POINT) as usize).max(LEAST);
    if body.len() / TIMES < enough {
        return None;
    }
    let bytes = body.as_bytes();
    let (mut at, mut counted, mut elements) = (0, 0, 0);
    let mut start: Option<(usize, HashSet<&str>)> = None;
    let mut styles = Vec::new();
    while let Some(found) = memchr::memchr(b'<', &bytes[at..]) {
        let tag = at + found;
        counted += found;
        if start.is_none() && counted >= enough {
            // Long tags may have brought it far into the email.
            if tag > body.len() / TIMES {
                return None;
            }
            start = Some((tag, HashSet::new()));
        }
        elements += usize::from(bytes.get(tag + 1).is_some_and(u8::is_ascii_alphabetic));
        if elements > most {
            return None;
        }
        at = past(bytes, tag);
        if is(bytes, tag, b"style") {
            at = closed(bytes, at, b"style");
            if let Some((_, seen)) = &mut start
                && seen.insert(&body[tag..at])
            {
                styles.push(&body[tag..at]);
            }
        } else if let Some(name) = [&b"script"[..], b"title", b"textarea"]
            .into_iter()
            .find(|name| is(bytes, tag, name))
        {
            at = closed(bytes, at, name);
        } else {
            counted += (at - tag).min(COUNTED);
        }
    }
    let (end, _) = start?;
    let styles_length = styles.iter().map(|style| style.len()).sum::<usize>();
    if styles_length > STYLES || body[end..].contains("nimbra-found") {
        return None;
    }
    let mut out = String::with_capacity(end + styles_length);
    out.push_str(&body[..end]);
    styles.iter().for_each(|style| out.push_str(style));
    Some(out)
}

/// Whether the tag at `tag` opens an element called `name`.
fn is(bytes: &[u8], tag: usize, name: &[u8]) -> bool {
    let rest = &bytes[tag + 1..];
    rest.len() > name.len()
        && rest[..name.len()].eq_ignore_ascii_case(name)
        && (rest[name.len()].is_ascii_whitespace() || matches!(rest[name.len()], b'>' | b'/'))
}

/// Where the tag or comment at `tag` ends.
fn past(bytes: &[u8], tag: usize) -> usize {
    let rest = &bytes[tag..];
    if rest.starts_with(b"<!--") {
        // `<!-->` is one too.
        return memchr::memmem::find(&rest[2..], b"-->").map_or(bytes.len(), |end| tag + 5 + end);
    }
    // A `<` of the text's.
    if !rest
        .get(1)
        .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'/' | b'!' | b'?'))
    {
        return tag + 1;
    }
    let mut at = tag + 1;
    while let Some(found) = memchr::memchr3(b'>', b'"', b'\'', &bytes[at..]) {
        let quote = at + found;
        if bytes[quote] == b'>' {
            return quote + 1;
        }
        // Quotes hold a value only after `=`.
        let value = bytes[tag..quote]
            .iter()
            .rev()
            .find(|c| !c.is_ascii_whitespace())
            == Some(&b'=');
        at = if value {
            match memchr::memchr(bytes[quote], &bytes[quote + 1..]) {
                Some(end) => quote + 1 + end + 1,
                None => return bytes.len(),
            }
        } else {
            quote + 1
        };
    }
    bytes.len()
}

/// Where the element `name`, whose text is no HTML and starts at `at`, is closed.
fn closed(bytes: &[u8], mut at: usize, name: &[u8]) -> usize {
    while let Some(found) = memchr::memmem::find(&bytes[at..], b"</") {
        let tag = at + found;
        let rest = &bytes[tag + 2..];
        if rest.len() >= name.len() && rest[..name.len()].eq_ignore_ascii_case(name) {
            return past(bytes, tag);
        }
        at = tag + 2;
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANY: usize = usize::MAX;

    fn start(body: &str) -> Option<String> {
        of(body, 100., MANY)
    }

    #[test]
    fn a_start_ends_before_a_tag_and_only_a_large_email_has_one() {
        let body = "<p title='a > b'>Words</p>".repeat(20_000);
        let start = start(&body).unwrap();
        assert!(body.starts_with(&start) && body[start.len()..].starts_with('<'));
        assert!(start.len() >= LEAST && start.len() < LEAST + 100);
        assert!(of(&body, 1600., MANY).unwrap().len() >= 96_000);
        assert!(of(&body, 100., 19_999).is_none());
        assert!(of(&body[..LEAST], 100., MANY).is_none());
        assert!(of(&"word ".repeat(200_000), 100., MANY).is_none());
    }

    #[test]
    fn style_sheets_further_down_come_with_the_start() {
        let words = "<p>Words</p>".repeat(30_000);
        let body = format!(
            "<style>a{{}}</style>{words}<!-- <style>no{{}}</style> --><STYLE type=x>b > c{{}}\
             </STYLE ><title><style>no</style></title><style>d{{}}</style><style>d{{}}</style>"
        );
        let start = start(&body).unwrap();
        assert!(
            start.ends_with("<STYLE type=x>b > c{}</STYLE ><style>d{}</style>"),
            "{}",
            &start[start.len() - 90..]
        );
        // A style sheet, a comment and a long address are no screenful.
        let long = "x".repeat(200_000);
        for head in [
            format!("<style>{long}</style>"),
            format!("<!--{long}-->"),
            format!("<img src=\"data:{long}\">"),
        ] {
            let start = of(&format!("{head}{}", words.repeat(4)), 100., MANY).unwrap();
            assert!(start.len() > 200_000 + LEAST - 1000);
        }
    }

    #[test]
    fn an_email_that_opens_further_down_or_ends_mid_tag_is_read_whole() {
        let words = "<p>Words</p>".repeat(30_000);
        assert!(start(&format!("{words}<mark id=\"nimbra-found\">")).is_none());
        assert!(start(&format!("<img src=\"{words}")).is_none());
        for end in ["<", "<!--", "<p a='", "<style>", "<style", "</", "<é"] {
            assert!(start(&format!("{words}{end}")).is_some(), "{end}");
        }
    }
}
