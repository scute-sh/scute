use super::kind::{Kind, Label};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ElementId(u32);

/// A function is an element. A `FunctionId` is the id of a `Function` element.
pub type FunctionId = ElementId;

impl ElementId {
    pub fn new(index: usize) -> Self {
        Self(u32::try_from(index).expect("an outline holds fewer than 2^32 elements"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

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
    /// Children the description didn't claim: plain code at the element's own level.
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

    /// Every element's id.
    pub fn ids(&self) -> impl Iterator<Item = ElementId> {
        (0..self.elements.len()).map(ElementId::new)
    }
}
