//! The document algebra at the heart of the Strictly Pretty algorithm.
//!
//! A [`Doc`] is an abstract description of a layout. You build one from a
//! handful of combinators and then render it to a target width with
//! [`Doc::pretty`]. The renderer decides, per [`group`](Doc::group), whether to
//! lay the group out flat (on one line) or broken (across several lines),
//! depending on whether the flat form fits in the remaining width.
//!
//! This is a strict (worklist-based) reformulation of Wadler's "A prettier
//! printer", following Christian Lindig's "Strictly Pretty" (2000).

use std::ops::Add;
use std::rc::Rc;

use crate::render;

/// An abstract document describing a width-sensitive layout.
#[derive(Clone)]
pub struct Doc(pub(crate) Rc<DocNode>);

/// The inner representation of a [`Doc`]. Not public: construct documents
/// through the combinators on [`Doc`].
pub(crate) enum DocNode {
    /// The empty document. Renders to nothing.
    Nil,
    /// Literal text. Must not contain newlines — use [`Doc::line`] for those.
    Text(String),
    /// A space when the enclosing group is flat, a newline (+ indent) when broken.
    Line,
    /// Nothing when the enclosing group is flat, a newline (+ indent) when broken.
    SoftLine,
    /// Two documents laid out one after another.
    Concat(Doc, Doc),
    /// Increase the indentation applied to line breaks inside `.1` by `.0`.
    Nest(isize, Doc),
    /// A layout choice point: render flat if it fits, otherwise broken.
    Group(Doc),
}

impl Doc {
    /// The empty document.
    pub fn nil() -> Doc {
        Doc(Rc::new(DocNode::Nil))
    }

    /// A piece of literal text.
    ///
    /// The text is assumed not to contain newlines; embed line breaks with
    /// [`Doc::line`] / [`Doc::softline`] so the renderer stays in control of
    /// layout and indentation.
    pub fn text(s: impl Into<String>) -> Doc {
        Doc(Rc::new(DocNode::Text(s.into())))
    }

    /// A line break that renders as a single space when flat.
    pub fn line() -> Doc {
        Doc(Rc::new(DocNode::Line))
    }

    /// A line break that renders as nothing when flat.
    pub fn softline() -> Doc {
        Doc(Rc::new(DocNode::SoftLine))
    }

    /// Lay `self` out, followed immediately by `other`.
    pub fn concat(self, other: Doc) -> Doc {
        Doc(Rc::new(DocNode::Concat(self, other)))
    }

    /// Indent every line break inside `self` by an additional `indent` columns.
    pub fn nest(self, indent: isize) -> Doc {
        Doc(Rc::new(DocNode::Nest(indent, self)))
    }

    /// Mark `self` as a group: the renderer lays it out flat if the flat form
    /// fits in the remaining width, and otherwise breaks its line breaks.
    pub fn group(self) -> Doc {
        Doc(Rc::new(DocNode::Group(self)))
    }

    /// Concatenate a sequence of documents in order.
    pub fn concat_all<I>(docs: I) -> Doc
    where
        I: IntoIterator<Item = Doc>,
    {
        docs.into_iter()
            .fold(Doc::nil(), |acc, d| acc.concat(d))
    }

    /// Concatenate `docs`, inserting `sep` between adjacent elements.
    pub fn join<I>(docs: I, sep: Doc) -> Doc
    where
        I: IntoIterator<Item = Doc>,
    {
        let mut iter = docs.into_iter();
        match iter.next() {
            None => Doc::nil(),
            Some(first) => iter.fold(first, |acc, d| acc.concat(sep.clone()).concat(d)),
        }
    }

    /// Render this document to a string, trying to keep every line within
    /// `width` columns.
    pub fn pretty(&self, width: usize) -> String {
        render::format(width as isize, self)
    }
}

/// `a + b` is shorthand for `a.concat(b)`.
impl Add for Doc {
    type Output = Doc;

    fn add(self, rhs: Doc) -> Doc {
        self.concat(rhs)
    }
}
