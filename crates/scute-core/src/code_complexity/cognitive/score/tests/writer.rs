//! Outlines written element by element, children before their parent, for outlines the
//! recursive test builder can't write: very deep ones, and malformed ones.

use super::builder::mark;
use crate::code_complexity::cognitive::kind::{Conditional, Function, Kind, Naming, Neutral};
use crate::code_complexity::cognitive::outline::{Element, ElementId, FunctionId, Mark, Outline};

#[derive(Default)]
pub struct Writer {
    elements: Vec<Element>,
}

impl Writer {
    /// The id the next element pushed gets.
    pub fn next_id(&self) -> ElementId {
        ElementId::new(self.elements.len())
    }

    pub fn push(&mut self, kind: Kind<ElementId, FunctionId, Mark>) -> ElementId {
        self.push_with_rest(kind, vec![])
    }

    pub fn push_with_rest(
        &mut self,
        kind: Kind<ElementId, FunctionId, Mark>,
        rest: Vec<ElementId>,
    ) -> ElementId {
        self.elements.push(Element { kind, rest });
        ElementId::new(self.elements.len() - 1)
    }

    pub fn conditional(&mut self, line: u32) -> ElementId {
        self.push(Kind::Conditional(Conditional {
            keyword: mark(line, "if"),
            then_branch: vec![],
            else_part: None,
        }))
    }

    pub fn plain(&mut self) -> ElementId {
        self.push(Kind::Neutral(Neutral { parts: vec![] }))
    }

    /// The outline of a file holding one function, `f`, whose body is `body`.
    pub fn function_holding(mut self, body: Vec<ElementId>) -> Outline {
        let function = self.function(body);
        self.file_holding(vec![function])
    }

    /// A function declared as `f` on line 1, whose body is `body`.
    pub fn function(&mut self, body: Vec<ElementId>) -> FunctionId {
        self.push(Kind::Function(Function {
            mark: mark(1, "function"),
            naming: Naming {
                declared: Some(mark(1, "f")),
                ..Naming::default()
            },
            header: vec![],
            body,
        }))
    }

    /// The outline of a file whose root holds `items`.
    pub fn file_holding(mut self, items: Vec<ElementId>) -> Outline {
        let root = self.push_with_rest(Kind::Neutral(Neutral { parts: vec![] }), items);
        Outline {
            elements: self.elements,
            root,
        }
    }
}
