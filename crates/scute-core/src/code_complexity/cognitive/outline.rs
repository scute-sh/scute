//! The outline: a file's code as elements, the scorer's only input. Its `Debug` output lists
//! each element after its id, written `#n` as the scorer's messages write it, so a surprising
//! score or a malformed outline can be explained by printing the outline.

use std::fmt;

use super::kind::{Kind, Label};

/// An element, by its index in `Outline::elements`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ElementId(u32);

/// The id of a `Function` element.
pub type FunctionId = ElementId;

impl ElementId {
    /// The id of the element at `index` in `Outline::elements`.
    pub fn new(index: usize) -> Self {
        Self(u32::try_from(index).expect("an outline holds fewer than 2^32 elements"))
    }

    /// Its index in `Outline::elements`.
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Display for ElementId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

impl fmt::Debug for ElementId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Where something is written. The byte offset orders the source, and the line is what gets
/// reported, copied as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub byte: usize,
    pub line: u32,
}

/// A location, with the language's words for what's written there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub at: Position,
    pub label: Label,
}

/// One element of the outline: what it is, the children it claims, and the rest of its
/// children.
#[derive(Debug)]
pub struct Element {
    pub kind: Kind<ElementId, FunctionId, Mark>,
    /// Children its kind doesn't claim: plain code at the element's own level. For a structure
    /// that's its header, for a function its header (parameters, default values, decorators it
    /// doesn't claim), for a grouping everything it holds, for a logical operator or parentheses
    /// its operands.
    pub rest: Vec<ElementId>,
}

/// A file's code as a tree of elements. The scorer checks that it is one, and reports the first
/// element that breaks it instead of scoring the outline:
///
/// - every id, the root's and every candidate's included, names one of `elements`;
/// - every element is reached from `root` exactly once, through the parts its parent claims or
///   its parent's `rest`, so a function that only a call names isn't part of the tree;
/// - every candidate of a call is a `Function` element.
///
/// Ids are 32 bits wide, so an outline holds fewer than 2^32 elements. Children may sit in any
/// order, since source order is read from positions.
pub struct Outline {
    pub elements: Vec<Element>,
    /// The file's root element: code outside every function, and the functions and groupings
    /// in it.
    pub root: ElementId,
}

impl Outline {
    /// The element `id` names, if the outline has it.
    pub fn element(&self, id: ElementId) -> Option<&Element> {
        self.elements.get(id.index())
    }

    /// The id of every element, in order.
    pub fn ids(&self) -> impl Iterator<Item = ElementId> {
        (0..=u32::MAX).map(ElementId).take(self.elements.len())
    }
}

impl fmt::Debug for Outline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let elements = ById(self);
        f.debug_struct("Outline")
            .field("root", &self.root)
            .field("elements", &elements)
            .finish()
    }
}

/// An outline's elements, each after its id.
struct ById<'o>(&'o Outline);

impl fmt::Debug for ById<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map()
            .entries(self.0.ids().zip(&self.0.elements))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code_complexity::cognitive::kind::Neutral;

    #[test]
    fn prints_each_element_after_its_id_written_as_messages_write_it() {
        let outline = Outline {
            elements: vec![
                Element {
                    kind: Kind::Neutral(Neutral { parts: vec![] }),
                    rest: vec![ElementId(1)],
                },
                Element {
                    kind: Kind::Parentheses,
                    rest: vec![],
                },
            ],
            root: ElementId(0),
        };

        assert_eq!(
            format!("{outline:?}"),
            "Outline { root: #0, elements: {#0: Element { kind: Neutral(Neutral { parts: [] }), \
             rest: [#1] }, #1: Element { kind: Parentheses, rest: [] }} }"
        );
    }
}
