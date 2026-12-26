//! The place and the notes of an event as its card shows them: text, with the web links in it.
//!
//! Anyone who sends an invitation writes these. A link is found as in the reader
//! (`notes::links`), but only an https page opens from an event, as for its video call, and
//! only where its address shows: one whose words are another address has its own after them.

use std::ops::Range;

use super::super::reader_keys::Scope;
use super::*;

/// The notes a card shows before it is asked for all of them, in characters.
const FOLDED: usize = 400;
/// The links made of one text: far more than a person writes.
const MOST_LINKS: usize = 200;
/// The longest tag read in notes, in bytes.
const LONGEST_TAG: usize = 4096;

/// Text, and where each link in it goes, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Linked {
    pub text: String,
    pub links: Vec<(Range<usize>, String)>,
}

impl Linked {
    /// Text as it is written: a place.
    pub fn plain(text: &str) -> Self {
        let text = without_turns(text);
        let links = written_out(&text, &[]);
        Linked { text, links }
    }

    /// Notes, which can be HTML: its text, and its links.
    pub fn notes(notes: &str) -> Self {
        let mut read = Reading::default();
        let mut rest = notes;
        while let Some(at) = rest.find('<') {
            read.text.push_str(&unescaped(&rest[..at]));
            rest = &rest[at..];
            match tag_of(rest) {
                Some((tag, after)) => {
                    read.tag(tag);
                    rest = after;
                }
                None => {
                    read.text.push('<');
                    rest = &rest[1..];
                }
            }
        }
        read.text.push_str(&unescaped(rest));
        read.end_link();
        read.finish()
    }

    /// Its start, when it is long: `None` when all of it shows at once. A link is never cut,
    /// as what is left of its address could be another one.
    pub fn folded(&self) -> Option<Self> {
        let (mut cut, _) = self.text.char_indices().nth(FOLDED)?;
        let over = |range: &Range<usize>| range.start < cut && cut < range.end;
        if let Some((range, _)) = self.links.iter().find(|(range, _)| over(range)) {
            cut = match range.start {
                0 => range.end,
                start => start,
            };
        }
        if cut >= self.text.len() {
            return None;
        }
        let kept = self.links.iter().filter(|(range, _)| range.end <= cut);
        Some(Linked {
            text: format!("{}…", self.text[..cut].trim_end()),
            links: kept.cloned().collect(),
        })
    }
}

/// Notes being read.
#[derive(Default)]
struct Reading {
    text: String,
    /// The links its HTML makes. `None`: one that is not opened, whose words are no link
    /// either.
    made: Vec<(Range<usize>, Option<String>)>,
    /// The link being read: where its words start, and its address.
    open: Option<(usize, String)>,
}

impl Reading {
    fn tag(&mut self, tag: &str) {
        let name = name_of(tag).to_ascii_lowercase();
        match name.as_str() {
            "br" | "/p" => self.text.push('\n'),
            "a" => {
                self.end_link();
                self.open = href_of(tag).map(|href| (self.text.len(), href));
            }
            "/a" => self.end_link(),
            _ => {}
        }
    }

    fn end_link(&mut self) {
        let Some((from, href)) = self.open.take() else {
            return;
        };
        let to = destination(&href);
        let said = without_turns(self.text[from..].trim());
        if let Some(to) = &to {
            if said.is_empty() {
                self.text.push_str(to);
            } else if names_another(&said, to) {
                let kept = self.text.trim_end().len();
                self.text.truncate(kept);
                self.text.push_str(&format!(" ({to})"));
            }
        }
        // Its words, without the spaces around them.
        let words = &self.text[from..];
        let start = from + words.len() - words.trim_start().len();
        let end = from + words.trim_end().len();
        if start < end {
            self.made.push((start..end, to));
        }
    }

    /// The text without the spaces around it, nor what shows it in another order.
    fn finish(self) -> Linked {
        // Where each byte kept was, so that the links follow.
        let from = self.text.len() - self.text.trim_start().len();
        let to = self.text.trim_end().len().max(from);
        let moved = |at: usize| without_turns(&self.text[from..at.clamp(from, to)]).len();
        let made: Vec<_> = self
            .made
            .iter()
            .take(MOST_LINKS)
            .map(|(range, link)| (moved(range.start)..moved(range.end), link.clone()))
            .collect();
        let text = without_turns(&self.text[from..to]);
        let mut links = written_out(&text, &made);
        links.extend(
            made.into_iter()
                .filter_map(|(range, link)| Some((range, link?))),
        );
        links.sort_by_key(|(range, _)| range.start);
        links.truncate(MOST_LINKS);
        Linked { text, links }
    }
}

/// The addresses written out in `text`, but where a link is `made` already.
fn written_out(text: &str, made: &[(Range<usize>, Option<String>)]) -> Vec<(Range<usize>, String)> {
    crate::notes::links(text)
        .into_iter()
        .filter(|(at, _)| {
            let meets =
                |(range, _): &(Range<usize>, _)| range.start < at.end && at.start < range.end;
            !made.iter().any(meets)
        })
        .filter_map(|(range, link)| Some((range, destination(&link)?)))
        .take(MOST_LINKS)
        .collect()
}

/// Where a link goes, as the browser has it (a host in another alphabet spelled out): only an
/// https page, and none with a name before its host, which reads as the host.
pub fn destination(link: &str) -> Option<String> {
    let url = url::Url::parse(link.trim()).ok()?;
    let is_page = url.scheme() == "https" && url.host_str().is_some_and(|host| !host.is_empty());
    let names_no_one = url.username().is_empty() && url.password().is_none();
    (is_page && names_no_one).then(|| url.to_string())
}

/// Whether the words of a link have an address in them that is not where it goes.
fn names_another(said: &str, to: &str) -> bool {
    let bare = |url: &str| url.trim_end_matches('/').to_string();
    said.split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric() && c != '/'))
        .filter(|word| {
            let dotted = word.split(['.', '。', '․', '．']).collect::<Vec<_>>();
            word.contains("://") || (dotted.len() > 1 && dotted.iter().all(|part| !part.is_empty()))
        })
        .any(|word| {
            let whole = match word.contains("://") {
                true => word.to_string(),
                false => format!("https://{word}"),
            };
            destination(&whole).map(|url| bare(&url)) != Some(bare(to))
        })
}

/// The tag `rest` starts with, without its brackets, and what is after it. `None` for a `<`
/// that opens none: a sum, or an address in brackets.
fn tag_of(rest: &str) -> Option<(&str, &str)> {
    let inside = &rest[1..];
    let name = name_of(inside);
    let bare = name.trim_start_matches('/');
    let is_name = bare.starts_with(|c: char| c.is_ascii_alphabetic())
        && !bare.ends_with(':')
        && bare
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ':');
    if !is_name && !inside.starts_with('!') {
        return None;
    }
    // A `>` in an attribute's quotes does not end it, unless they are never closed.
    let mut quote = None;
    let mut end = None;
    for (at, byte) in inside.bytes().enumerate().take(LONGEST_TAG) {
        match (quote, byte) {
            (None, b'>') => {
                end = Some(at);
                break;
            }
            (None, b'"' | b'\'') => quote = Some(byte),
            (Some(open), _) if open == byte => quote = None,
            _ => {}
        }
    }
    let first = || inside.bytes().take(LONGEST_TAG).position(|b| b == b'>');
    let end = end.or_else(first)?;
    Some((&inside[..end], &inside[end + 1..]))
}

/// A tag's name, with the `/` of one that closes.
fn name_of(tag: &str) -> &str {
    let from = usize::from(tag.starts_with('/'));
    let ends = |c: char| c.is_whitespace() || c == '/' || c == '>';
    let end = tag[from..].find(ends).map_or(tag.len(), |at| from + at);
    &tag[..end]
}

/// The address of an `<a>` tag.
fn href_of(tag: &str) -> Option<String> {
    let mut rest = &tag[name_of(tag).len()..];
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        let end = rest.find(|c: char| c.is_whitespace() || c == '=' || c == '/');
        let (name, after) = rest.split_at(end.unwrap_or(rest.len()));
        let Some(value) = after.trim_start().strip_prefix('=') else {
            if after.is_empty() {
                return None;
            }
            // One without a value. A lone `=` cannot be here, so this always moves on.
            rest = after;
            continue;
        };
        let value = value.trim_start();
        let (value, after) = match value.chars().next() {
            Some(quote @ ('"' | '\'')) => value[1..].split_once(quote).unwrap_or((&value[1..], "")),
            _ => value.split_at(value.find(char::is_whitespace).unwrap_or(value.len())),
        };
        if name.eq_ignore_ascii_case("href") {
            return Some(unescaped(value));
        }
        rest = after;
    }
}

/// Text with the characters HTML writes by name.
fn unescaped(text: &str) -> String {
    const NAMED: [(&str, &str); 6] = [
        ("&nbsp;", " "),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&amp;", "&"),
    ];
    let mut read = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        read.push_str(&rest[..at]);
        rest = &rest[at..];
        let named = NAMED.iter().find(|(name, _)| rest.starts_with(name));
        let (name, said) = named.copied().unwrap_or(("&", "&"));
        read.push_str(said);
        rest = &rest[name.len()..];
    }
    read.push_str(rest);
    read
}

/// Text without the characters that turn the order what follows is shown in: an address could
/// read as another one.
fn without_turns(text: &str) -> String {
    let turns = |c: char| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    text.chars().filter(|c| !turns(*c)).collect()
}

/// What an open card keeps from one drawing to the next.
#[derive(Default)]
pub(super) struct OnCard {
    /// The event it is of.
    of: Option<EventKey>,
    /// All its notes show.
    whole: bool,
    pub scroll: gpui::ScrollHandle,
    /// Where it was last drawn, in the window.
    drawn: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// Its notes as they came, and as they are read.
    notes: Option<(String, Rc<Linked>)>,
}

impl OnCard {
    /// The card is `key`'s now: another one's starts from its top, its notes folded.
    pub fn show(&mut self, key: &EventKey) {
        if self.of.as_ref() != Some(key) {
            *self = OnCard {
                of: Some(key.clone()),
                ..OnCard::default()
            };
        }
    }

    fn read(&mut self, notes: &str) -> Rc<Linked> {
        if let Some((raw, read)) = &self.notes
            && raw == notes
        {
            return read.clone();
        }
        let read = Rc::new(Linked::notes(notes));
        self.notes = Some((notes.to_string(), read.clone()));
        read
    }
}

/// Notes as text, shortened.
pub fn plain_notes(notes: &str) -> String {
    let notes = Linked::notes(notes);
    notes.folded().unwrap_or(notes).text
}

impl Nimbra {
    /// The card's `sheet`, noting where it is drawn, for the hole the email leaves there.
    pub(super) fn noting_place(&self, sheet: impl IntoElement) -> Div {
        let drawn = self.calendar.on_card.borrow().drawn.clone();
        let note = gpui::canvas(
            // Moved: the hole follows at the next frame.
            move |bounds, window, _| {
                if drawn.replace(Some(bounds)) != Some(bounds) {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        );
        div()
            .child(sheet)
            .child(note.absolute().top_0().left_0().size_full())
    }

    /// Where the card open beside the mail is, over the email: x, y, width and height.
    pub(in crate::app) fn card_over_mail(&self) -> Option<(f32, f32, f32, f32)> {
        if self.calendar.open || !self.is_day_panel_shown() {
            return None;
        }
        self.open_event()?;
        let at = self.calendar.on_card.borrow().drawn.get()?;
        let (from, size) = (at.origin, at.size);
        Some((
            from_screen(from.x),
            from_screen(from.y),
            from_screen(size.width),
            from_screen(size.height),
        ))
    }

    /// The place on an open card.
    pub(super) fn card_place(&self, t: &Theme, place: &str, cx: &App) -> AnyElement {
        linked(
            t,
            "calendar-place-link",
            &Linked::plain(place),
            &self.calendar.card_stops,
            cx,
        )
    }

    /// The notes on an open card, with a button for the rest of long ones. Nothing without any.
    pub(super) fn card_notes(
        &self,
        t: &Theme,
        notes: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (notes, whole) = {
            let mut card = self.calendar.on_card.borrow_mut();
            (card.read(notes), card.whole)
        };
        if notes.text.is_empty() {
            return None;
        }
        let stops = &self.calendar.card_stops;
        let id = "calendar-notes-link";
        let Some(folded) = notes.folded().filter(|_| !whole) else {
            return Some(linked(t, id, &notes, stops, cx));
        };
        let label = t!("calendar-description-whole");
        let all = button(t, ButtonKind::Secondary, &label, None)
            .id("calendar-description-whole")
            .reader_stop(
                Some(stops.stop("calendar-description-whole", cx)),
                9.,
                t.violet,
            )
            .a11y_button(label)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.calendar.on_card.borrow_mut().whole = true;
                cx.notify();
            }));
        Some(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(dp(8.))
                .child(div().w_full().child(linked(t, id, &folded, stops, cx)))
                .child(all)
                .into_any_element(),
        )
    }

    /// The open card with all its notes, for its screenshot.
    pub(super) fn show_whole_notes(&self) {
        let mut card = self.calendar.on_card.borrow_mut();
        if let Some(key) = &self.calendar.card {
            card.show(key);
        }
        card.whole = true;
    }

    /// Tab where the open card has links: the first of them. Whether it has any.
    pub(in crate::app) fn enter_card_links(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let is_drawn = self.calendar.open || self.is_day_panel_shown();
        is_drawn && self.open_event().is_some() && self.calendar.card_stops.enter(true, window, cx)
    }

    /// Tab (or Shift-Tab, `!forward`) on a link of the card: the next one, and past the last,
    /// where Tab goes without a card. False when none of them has the keys.
    pub(in crate::app) fn step_card_links(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.calendar.card_stops.has_focus(window) {
            return false;
        }
        if !self.calendar.card_stops.step(forward, window, cx) {
            window.focus(&self.focus, cx);
            if forward && self.calendar.open {
                self.focus_sidebar(cx);
            } else if forward && self.reader_stops.enter(true, window, cx) {
                self.notify_reader(cx);
            }
        }
        cx.notify();
        true
    }

    /// Whether `focus` is a link's of a card, still open or not.
    pub(in crate::app) fn is_card_link(&self, focus: &gpui::FocusHandle) -> bool {
        self.calendar.card_stops.owns(focus)
    }
}

/// Text on the card with its links: each opens in the browser, says where it goes under the
/// pointer, and is a stop for the keyboard.
fn linked(t: &Theme, id: &'static str, words: &Linked, stops: &Scope, cx: &App) -> AnyElement {
    crate::app::note_card::with_links(
        t,
        id,
        words.text.clone(),
        words.links.clone(),
        Some(stops),
        true,
        |link, _, cx| cx.open_url(link),
        cx,
    )
}
