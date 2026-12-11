//! What Nimbra says, in the language picked in Settings › General › Language, or the
//! system's. Every user-visible text is a Fluent message in `locales/<id>/<area>.ftl`
//! (English, `en-US`, has them all), drawn with `t!("key")` or `t!("key", n = count)`. A
//! message a language lacks is drawn in English; a key English lacks, as the key itself.
//!
//! `locales/<id>/platform/{macos,windows,linux}.ftl` hold the words that name the computer
//! ("this Mac", the Keychain, ⌘) as terms (`-device`, `-secrets`, `-mod`), and the few
//! messages that read differently on each system: only this system's are loaded.
//!
//! Translate when drawing, never into a stored field: a language picked in Settings then
//! redraws every window in it (`set`, then a refresh).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};
use gpui::SharedString;
use unic_langid::{LanguageIdentifier, langid};

pub use fluent_bundle::FluentArgs;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

/// The message `key` in the language shown, with `name = value` filled in.
macro_rules! t {
    ($key:literal) => {
        $crate::i18n::lookup($key, None)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::FluentArgs::new();
        $(args.set(stringify!($name), $crate::i18n::Value::value($value));)+
        $crate::i18n::lookup($key, Some(&args))
    }};
}

/// The languages Nimbra speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Language {
    English,
    German,
    French,
    Spanish,
    Italian,
    PortugueseBrazil,
    PortuguesePortugal,
    Albanian,
}

impl Language {
    pub const ALL: [Language; 8] = [
        Language::English,
        Language::German,
        Language::French,
        Language::Spanish,
        Language::Italian,
        Language::PortugueseBrazil,
        Language::PortuguesePortugal,
        Language::Albanian,
    ];

    /// Its folder under `locales/`, and what `Settings::language` keeps.
    pub fn id(self) -> &'static str {
        match self {
            Language::English => "en-US",
            Language::German => "de",
            Language::French => "fr",
            Language::Spanish => "es",
            Language::PortugueseBrazil => "pt-BR",
            Language::PortuguesePortugal => "pt-PT",
            Language::Albanian => "sq",
            Language::Italian => "it",
        }
    }

    /// Its name in itself, as the Language setting lists it.
    pub fn label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::German => "Deutsch",
            Language::French => "Français",
            Language::Spanish => "Español",
            Language::PortugueseBrazil => "Português (Brasil)",
            Language::PortuguesePortugal => "Português (Portugal)",
            Language::Albanian => "Shqip",
            Language::Italian => "Italiano",
        }
    }

    /// Its locale, for plurals and for dates (`when.rs`).
    pub fn tag(self) -> LanguageIdentifier {
        match self {
            Language::English => langid!("en-US"),
            Language::German => langid!("de"),
            Language::French => langid!("fr"),
            Language::Spanish => langid!("es"),
            Language::PortugueseBrazil => langid!("pt-BR"),
            Language::PortuguesePortugal => langid!("pt-PT"),
            Language::Albanian => langid!("sq"),
            Language::Italian => langid!("it"),
        }
    }

    pub fn from_id(id: &str) -> Option<Language> {
        Language::ALL
            .into_iter()
            .find(|language| language.id() == id)
    }

    /// The first of the system's preferred languages Nimbra speaks, else English.
    pub fn detect() -> Language {
        sys_locale::get_locales()
            .find_map(|locale| closest(&locale))
            .unwrap_or(Language::English)
    }
}

/// The language a system locale ("pt_PT.UTF-8", "de-AT", "en") is closest to, if any.
fn closest(locale: &str) -> Option<Language> {
    let locale = locale.split(['.', '@']).next()?.replace('_', "-");
    let parsed: LanguageIdentifier = locale.parse().ok()?;
    let language = parsed.language.as_str();
    let region = parsed.region.map(|region| region.as_str().to_string());
    match language {
        "en" => Some(Language::English),
        "de" => Some(Language::German),
        "fr" => Some(Language::French),
        "es" => Some(Language::Spanish),
        // Portugal's own; anywhere else (Brazil, a bare "pt") Brazil's, the most spoken.
        "pt" if region.as_deref() == Some("PT") => Some(Language::PortuguesePortugal),
        "pt" => Some(Language::PortugueseBrazil),
        "sq" => Some(Language::Albanian),
        "it" => Some(Language::Italian),
        _ => None,
    }
}

/// The language for `Settings::language`: the one kept, or the system's when none is (or
/// it is one this version does not speak).
pub fn resolve(id: Option<&str>) -> Language {
    id.and_then(Language::from_id)
        .unwrap_or_else(Language::detect)
}

static ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// The language shown now.
pub fn language() -> Language {
    Language::ALL[ACTIVE.load(Ordering::Relaxed)]
}

/// Shows `language` from the next drawing on.
pub fn set(language: Language) {
    ACTIVE.store(language as usize, Ordering::Relaxed);
}

/// A count with its thousands grouped the way the language shown writes them: 4120 is
/// "4,120" in English, "4.120" in German, "4 120" in French. Spanish and European
/// Portuguese leave a four-digit number whole, as their style guides (and CLDR) do.
pub fn number(n: u64) -> String {
    number_in(language(), n)
}

fn number_in(language: Language, n: u64) -> String {
    let (mark, from) = match language {
        Language::English => (",", 4),
        Language::German | Language::Italian | Language::PortugueseBrazil => (".", 4),
        Language::Spanish => (".", 5),
        Language::PortuguesePortugal => ("\u{a0}", 5),
        Language::French => ("\u{202f}", 4),
        Language::Albanian => ("\u{a0}", 4),
    };
    let digits = n.to_string();
    if digits.len() < from {
        return digits;
    }
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(mark);
        }
        out.push(digit);
    }
    out
}

/// The system Nimbra runs on, whose `platform/<os>.ftl` is loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}

impl Os {
    #[cfg(test)]
    pub const ALL: [Os; 3] = [Os::Mac, Os::Windows, Os::Linux];

    pub const CURRENT: Os = if cfg!(target_os = "macos") {
        Os::Mac
    } else if cfg!(target_os = "windows") {
        Os::Windows
    } else {
        Os::Linux
    };

    fn file(self) -> &'static str {
        match self {
            Os::Mac => "platform/macos",
            Os::Windows => "platform/windows",
            Os::Linux => "platform/linux",
        }
    }
}

type Bundle = FluentBundle<FluentResource>;

/// Each language's messages for this system, parsed the first time they are needed: a run
/// parses the language shown and English.
static BUNDLES: [OnceLock<Bundle>; Language::ALL.len()] =
    [const { OnceLock::new() }; Language::ALL.len()];

/// Keys English lacks that were already reported, so a key drawn every frame says so once.
static UNKNOWN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// What `t!` fills a message with.
pub trait Value<'a> {
    fn value(self) -> FluentValue<'a>;
}

macro_rules! numbers {
    ($($kind:ty),*) => {
        $(impl<'a> Value<'a> for $kind {
            fn value(self) -> FluentValue<'a> {
                FluentValue::from(self)
            }
        })*
    };
}
numbers!(i32, i64, u16, u32, u64, usize, f32, f64);

impl<'a> Value<'a> for &'a str {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> Value<'a> for &'a String {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.as_str())
    }
}

impl<'a> Value<'a> for String {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> Value<'a> for &'a SharedString {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.as_ref())
    }
}

impl<'a> Value<'a> for SharedString {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.to_string())
    }
}

/// What every message is given as `$os` ("macos", "windows" or "linux"), for a sentence
/// that reads differently on each system: `{ $os -> [macos] … [windows] … *[linux] … }`.
pub fn os() -> &'static str {
    match Os::CURRENT {
        Os::Mac => "macos",
        Os::Windows => "windows",
        Os::Linux => "linux",
    }
}

/// The message `key` in the language shown (`t!`), else in English, else the key.
pub fn lookup(key: &str, args: Option<&FluentArgs>) -> SharedString {
    let mut given = FluentArgs::new();
    given.set("os", FluentValue::from(os()));
    for (name, value) in args.into_iter().flat_map(|args| args.iter()) {
        given.set(name.to_string(), value.clone());
    }
    let args = Some(&given);
    let shown = language();
    if let Some(text) = format(shown, key, args) {
        return text;
    }
    if shown != Language::English
        && let Some(text) = format(Language::English, key, args)
    {
        return text;
    }
    if let Ok(mut unknown) = UNKNOWN.lock()
        && unknown.insert(key.to_string())
    {
        eprintln!("nimbra: no English for the message {key}");
    }
    SharedString::from(key.to_string())
}

fn format(language: Language, key: &str, args: Option<&FluentArgs>) -> Option<SharedString> {
    let bundle = BUNDLES[language as usize].get_or_init(|| bundle(language, Os::CURRENT));
    let pattern = bundle.get_message(key)?.value()?;
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, args, &mut errors);
    for error in &errors {
        eprintln!("nimbra: the message {key} in {}: {error}", language.id());
    }
    // The bundles live as long as the app: a message without arguments is shared as is.
    Some(match text {
        Cow::Borrowed(text) => SharedString::new_static(text),
        Cow::Owned(text) => SharedString::from(text),
    })
}

/// `language`'s files for `os`: every file outside `platform/`, and that system's.
fn files(language: Language, os: Os) -> impl Iterator<Item = (&'static str, &'static str)> {
    generated::sources(language.id())
        .iter()
        .copied()
        .filter(move |(name, _)| !name.starts_with("platform/") || *name == os.file())
}

fn bundle(language: Language, os: Os) -> Bundle {
    let mut bundle = FluentBundle::new_concurrent(vec![language.tag()]);
    // No invisible direction marks around what is filled in: none of these languages is
    // written right to left, and the marks would show in plain-text places (menus).
    bundle.set_use_isolating(false);
    for (name, text) in files(language, os) {
        let resource = match FluentResource::try_new(text.to_string()) {
            Ok(resource) => resource,
            Err((resource, errors)) => {
                for error in errors {
                    eprintln!("nimbra: {}/{name}.ftl: {error}", language.id());
                }
                resource
            }
        };
        if let Err(errors) = bundle.add_resource(resource) {
            for error in errors {
                eprintln!("nimbra: {}/{name}.ftl: {error}", language.id());
            }
        }
    }
    bundle
}

#[cfg(test)]
mod tests;
