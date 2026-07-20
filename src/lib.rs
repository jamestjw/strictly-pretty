//! `strictly_pretty` — a pretty printer built on Christian Lindig's
//! "Strictly Pretty" (2000), itself a strict reformulation of Wadler's
//! "A prettier printer".
//!
//! The crate is split into a format-agnostic core and per-format frontends:
//!
//! - [`Doc`] and its combinators are the document algebra ([`doc`]), rendered
//!   by the worklist engine in [`render`].
//! - [`json`] is the first frontend: it lowers a [`serde_json::Value`] into a
//!   [`Doc`]. Future formats plug in the same way.
//!
//! ```
//! use strictly_pretty::json;
//!
//! let value: serde_json::Value = serde_json::from_str(r#"{"a":1,"b":[1,2,3]}"#).unwrap();
//! let doc = json::to_doc(&value);
//! println!("{}", doc.pretty(80));
//! ```

pub mod doc;
pub mod json;
mod render;

pub use doc::Doc;
pub use json::to_doc;
