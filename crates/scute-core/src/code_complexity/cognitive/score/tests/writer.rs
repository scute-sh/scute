//! Outlines written element by element, children before their parent, for outlines the
//! recursive test builder can't write: very deep ones, and malformed ones. The builder writes
//! its outlines through it too, with calls naming their candidates by key until it resolves
//! them.

use super::builder::{declared, mark};
use crate::code_complexity::cognitive::kind::{Conditional, Kind, Neutral};
use crate::code_complexity::cognitive::outline::{Element, ElementId, FunctionId, Mark, Outline};

/// Elements in the order they're written, each with the id of its index. `R` is how calls
/// refer to functions.
pub struct Writer<R = FunctionId> {
    elements: Vec<(Kind<ElementId, R, Mark>, Vec<ElementId>)>,
}

impl<R> Default for Writer<R> {
    fn default() -> Self {
        Self { elements: vec![] }
    }
}

impl<R> Writer<R> {
    /// The id the next element pushed gets.
    pub fn next_id(&self) -> ElementId {
        ElementId::new(self.elements.len())
    }

    pub fn push(&mut self, kind: Kind<ElementId, R, Mark>) -> ElementId {
        self.push_with_rest(kind, vec![])
    }

    pub fn push_with_rest(
        &mut self,
        kind: Kind<ElementId, R, Mark>,
        rest: Vec<ElementId>,
    ) -> ElementId {
        let id = self.next_id();
        self.elements.push((kind, rest));
        id
    }

    pub fn conditional(&mut self, line: u32) -> ElementId {
        self.push(Kind::Conditional(Conditional {
            keyword: mark(line, "if"),
            then_branch: vec![],
            else_part: None,
        }))
    }

    /// Plain code that earns nothing.
    pub fn plain(&mut self) -> ElementId {
        self.block(vec![])
    }

    /// Neutral code around `code`.
    pub fn block(&mut self, code: Vec<ElementId>) -> ElementId {
        self.push_with_rest(Kind::Neutral(Neutral { parts: vec![] }), code)
    }

    /// A function declared as `f` on line 1, whose body is `body`.
    pub fn function(&mut self, body: Vec<ElementId>) -> FunctionId {
        self.push(declared(1, "f", body))
    }

    /// The same elements, with each call's candidates mapped by `reference`.
    pub fn map_references<S>(self, mut reference: impl FnMut(R) -> S) -> Writer<S> {
        Writer {
            elements: self
                .elements
                .into_iter()
                .map(|(kind, rest)| (kind.map_references(&mut reference), rest))
                .collect(),
        }
    }
}

impl Writer {
    /// The outline of a file holding one function, `f`, whose body is `body`.
    pub fn function_holding(mut self, body: Vec<ElementId>) -> Outline {
        let function = self.function(body);
        self.file_holding(vec![function])
    }

    /// The outline of a file whose root holds `items`.
    pub fn file_holding(mut self, items: Vec<ElementId>) -> Outline {
        let root = self.block(items);
        self.outline(root)
    }

    /// The outline of every element written, from `root`.
    pub fn outline(self, root: ElementId) -> Outline {
        let elements = self
            .elements
            .into_iter()
            .map(|(kind, rest)| Element { kind, rest })
            .collect();
        Outline { elements, root }
    }
}
