//! The outline: a file's code as elements of the model's concepts, the scorer's only input. Its
//! `Debug` output reads in the model's terms, so a surprising score can be explained by dumping
//! the outline. Regions aren't sorted: every rule that says "source order" compares positions.

use super::kind::{Kind, Label};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ElementId(u32);

/// A function is an element. A `FunctionId` is the id of a `Function` element.
pub type FunctionId = ElementId;

impl ElementId {
    /// The id of the element at `index` in `Outline::elements`.
    pub fn new(index: usize) -> Self {
        Self(u32::try_from(index).expect("an outline holds fewer than 2^32 elements"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

/// Where something is written. The byte offset orders the source, the line is what's reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub byte: usize,
    pub line: u32,
}

/// A location (C31) and its label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub at: Position,
    pub label: Label,
}

#[derive(Debug)]
pub struct Element {
    pub kind: Kind<ElementId, Mark>,
    /// Children its kind doesn't claim: plain code at the element's own level. For a structure
    /// that's its header (C15), for a function its header (C1), for a grouping everything it
    /// holds, for a logical operator or parentheses its operands.
    pub rest: Vec<ElementId>,
}

#[derive(Debug)]
pub struct Outline {
    pub elements: Vec<Element>,
    /// The file's root element: code outside every function, and the functions and groupings in it.
    pub root: ElementId,
}

impl Outline {
    pub fn element(&self, id: ElementId) -> &Element {
        &self.elements[id.index()]
    }
}
