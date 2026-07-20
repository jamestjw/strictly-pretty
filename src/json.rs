//! The JSON frontend: lower a [`serde_json::Value`] into a [`Doc`].
//!
//! This is the first data-format frontend. It is a plain function from a parsed
//! value to a document; the Strictly Pretty core knows nothing about JSON. New
//! formats can be added the same way — parse into some value type, then map it
//! onto the [`Doc`] combinators. A fully generic serde backend (a `Serializer`
//! that emits `Doc` for any `Serialize` type) is the intended next milestone.

use serde_json::Value;

use crate::doc::Doc;

/// Number of columns to indent nested content by when a container breaks.
const INDENT: isize = 2;

/// Convert a parsed JSON value into a pretty-printable document.
///
/// Objects and arrays become groups: they render on one line when they fit and
/// break across lines, with their contents indented, when they do not. Scalars
/// are emitted using JSON's own escaping rules (via `serde_json`).
pub fn to_doc(value: &Value) -> Doc {
    match value {
        Value::Null => Doc::text("null"),
        Value::Bool(b) => Doc::text(b.to_string()),
        Value::Number(n) => Doc::text(n.to_string()),
        Value::String(s) => Doc::text(quote(s)),
        Value::Array(items) => {
            if items.is_empty() {
                return Doc::text("[]");
            }
            let elements = Doc::join(items.iter().map(to_doc), separator());
            bracketed("[", elements, "]")
        }
        Value::Object(map) => {
            if map.is_empty() {
                return Doc::text("{}");
            }
            let entries = Doc::join(
                map.iter().map(|(key, val)| {
                    Doc::text(quote(key)) + Doc::text(": ") + to_doc(val)
                }),
                separator(),
            );
            bracketed("{", entries, "}")
        }
    }
}

/// A comma followed by a line break (a space when flat, a newline when broken).
fn separator() -> Doc {
    Doc::text(",") + Doc::line()
}

/// Wrap `body` between `open`/`close` delimiters, indenting the body and
/// grouping the whole thing so it lays out flat when it fits.
///
/// Flat:   `{ a, b }`
/// Broken: `{`, newline + indented body, newline, `}`
fn bracketed(open: &str, body: Doc, close: &str) -> Doc {
    (Doc::text(open) + (Doc::line() + body).nest(INDENT) + Doc::line() + Doc::text(close)).group()
}

/// Render a string as a JSON string literal, with proper escaping.
fn quote(s: &str) -> String {
    // Reuse serde_json's escaping so we stay spec-compliant.
    Value::String(s.to_owned()).to_string()
}
