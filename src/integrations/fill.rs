//! Puts an email in an app's `with`: `{title}` and the like in its strings, at any depth.
//! Each string is read once, so an email that has `{link}` in its text stays as it is.
//!
//! `{#board}` alone in a string gives a number (or true and false) in place of its words. An
//! object with `"if": "link"` is left out where that field is empty. Any other brace is one.

use serde_json::Value;

/// `with`, its placeholders replaced. A field left empty is left out: an app reads `""` as a
/// value of its own, or refuses it.
pub fn fill<'a>(with: &Value, field: &dyn Fn(&str) -> &'a str) -> Value {
    match with {
        Value::String(text) => match parts(text)[..] {
            [Part::Raw(name)] => raw(field(name)),
            _ => Value::String(string(text, field)),
        },
        Value::Array(items) => items
            .iter()
            .filter(|item| {
                item["if"]
                    .as_str()
                    .is_none_or(|name| !field(name).is_empty())
            })
            .map(|item| fill(item, field))
            .collect(),
        Value::Object(entries) => entries
            .iter()
            .filter(|(key, _)| *key != "if")
            .map(|(key, value)| (key.clone(), fill(value, field)))
            .filter(|(_, value)| value.as_str() != Some(""))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

fn raw(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value @ (Value::Number(_) | Value::Bool(_))) => value,
        _ => text.into(),
    }
}

pub fn string<'a>(text: &str, field: &dyn Fn(&str) -> &'a str) -> String {
    let mut out = String::new();
    for part in parts(text) {
        match part {
            Part::Words(words) => out.push_str(words),
            Part::Field(name) | Part::Raw(name) => out.push_str(field(name)),
        }
    }
    out.trim().to_string()
}

/// The names of every placeholder in `with`.
pub fn names(with: &Value) -> Vec<String> {
    match with {
        Value::String(text) => parts(text)
            .into_iter()
            .filter_map(|part| match part {
                Part::Field(name) | Part::Raw(name) => Some(name.to_string()),
                Part::Words(_) => None,
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(names).collect(),
        Value::Object(entries) => entries.values().flat_map(names).collect(),
        _ => Vec::new(),
    }
}

enum Part<'t> {
    Words(&'t str),
    Field(&'t str),
    /// Given as a number, or as true or false.
    Raw(&'t str),
}

fn parts(text: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    // `words` is what is not in `parts` yet, `at` where the next brace is looked for.
    let (mut words, mut at) = (text, 0);
    while let Some(open) = words[at..].find('{').map(|found| at + found) {
        let inside = words[open + 1..].split('}').next().unwrap_or_default();
        let end = open + 1 + inside.len() + 1;
        let (name, raw) = match inside.strip_prefix('#') {
            Some(name) => (name, true),
            None => (inside, false),
        };
        // A path of the app's own, as `price.0.amount`, too.
        let named = !name.is_empty()
            && end <= words.len()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
        if !named {
            at = open + 1;
            continue;
        }
        if open > 0 {
            parts.push(Part::Words(&words[..open]));
        }
        parts.push(if raw {
            Part::Raw(name)
        } else {
            Part::Field(name)
        });
        (words, at) = (&words[end..], 0);
    }
    if !words.is_empty() {
        parts.push(Part::Words(words));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_conditions_and_other_braces() {
        let field = |name: &str| match name {
            "board" => "12",
            "name" => "Ana",
            _ => "",
        };
        let with = json!({
            "id": "{#board}", "text": "{board}", "query": "{ boards(limit: 5) { id } }",
            "none": "{}", "hello": "Hi {name}!",
            "list": [{ "if": "link", "url": "{link}" }, { "if": "name", "at": "{name}" }],
        });
        assert_eq!(
            fill(&with, &field),
            json!({
                "id": 12, "text": "12", "query": "{ boards(limit: 5) { id } }",
                "none": "{}", "hello": "Hi Ana!", "list": [{ "at": "Ana" }],
            })
        );
    }
}
