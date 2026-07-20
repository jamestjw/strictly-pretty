//! The rendering engine: Lindig's `fits` and `format` functions, written
//! iteratively with an explicit worklist instead of relying on laziness.
//!
//! Both functions walk a stack of `(indent, mode, doc)` triples. `format`
//! consumes the stack, emitting text; when it reaches a [`Group`](DocNode::Group)
//! it asks `fits` whether the group's flat form (plus whatever follows on the
//! current line) stays within the width, and picks a mode accordingly.

use crate::doc::{Doc, DocNode};

/// Whether the document currently being laid out is on one line (`Flat`) or
/// spread across several (`Break`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Flat,
    Break,
}

/// A pending unit of work: render `doc` at indentation `indent` in `mode`.
type Item = (isize, Mode, Doc);

/// Does the upcoming content fit in `remaining` columns before the next line
/// break that would actually be emitted?
///
/// `x` is the group being tested (laid out flat), `indent` its indentation, and
/// `cont` the enclosing worklist that follows it — items already committed to
/// their own modes. A `Break` line in `cont` means the current line ends there,
/// so everything so far fit: we return `true`.
fn fits(mut remaining: isize, x: &Doc, indent: isize, cont: &[Item]) -> bool {
    // Local stack for expanding the group; when it drains we fall back to
    // walking `cont` from its top (its last element) downward.
    let mut local: Vec<Item> = vec![(indent, Mode::Flat, x.clone())];
    let mut ci = cont.len();

    loop {
        if remaining < 0 {
            return false;
        }

        let (i, mode, doc) = if let Some(item) = local.pop() {
            item
        } else if ci > 0 {
            ci -= 1;
            cont[ci].clone()
        } else {
            return true;
        };

        match &*doc.0 {
            DocNode::Nil => {}
            DocNode::Text(s) => remaining -= s.chars().count() as isize,
            DocNode::Line => match mode {
                Mode::Flat => remaining -= 1,
                Mode::Break => return true,
            },
            DocNode::SoftLine => match mode {
                Mode::Flat => {}
                Mode::Break => return true,
            },
            DocNode::Concat(a, b) => {
                local.push((i, mode, b.clone()));
                local.push((i, mode, a.clone()));
            }
            DocNode::Nest(j, inner) => local.push((i + j, mode, inner.clone())),
            DocNode::Group(inner) => local.push((i, Mode::Flat, inner.clone())),
        }
    }
}

/// Render `doc` to a string, keeping lines within `width` columns where the
/// document's groups allow it.
pub fn format(width: isize, doc: &Doc) -> String {
    let mut out = String::new();
    let mut col: isize = 0;
    // The top-level document is laid out in Break mode: its own groups decide
    // flat-vs-broken individually.
    let mut stack: Vec<Item> = vec![(0, Mode::Break, doc.clone())];

    while let Some((i, mode, d)) = stack.pop() {
        match &*d.0 {
            DocNode::Nil => {}
            DocNode::Text(s) => {
                out.push_str(s);
                col += s.chars().count() as isize;
            }
            DocNode::Line => match mode {
                Mode::Flat => {
                    out.push(' ');
                    col += 1;
                }
                Mode::Break => {
                    new_line(&mut out, i);
                    col = i;
                }
            },
            DocNode::SoftLine => match mode {
                Mode::Flat => {}
                Mode::Break => {
                    new_line(&mut out, i);
                    col = i;
                }
            },
            DocNode::Concat(a, b) => {
                stack.push((i, mode, b.clone()));
                stack.push((i, mode, a.clone()));
            }
            DocNode::Nest(j, inner) => stack.push((i + j, mode, inner.clone())),
            DocNode::Group(inner) => {
                let chosen = if fits(width - col, inner, i, &stack) {
                    Mode::Flat
                } else {
                    Mode::Break
                };
                stack.push((i, chosen, inner.clone()));
            }
        }
    }

    out
}

/// Emit a newline followed by `indent` spaces.
fn new_line(out: &mut String, indent: isize) {
    out.push('\n');
    for _ in 0..indent.max(0) {
        out.push(' ');
    }
}
