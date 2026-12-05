//! Long chains and long expressions, as generated code writes them. Each outline is built
//! element by element, so nothing but the scorer runs deep.

use crate::code_complexity::cognitive::kind::{Connective, ElsePart, Kind, Naming, Operator};
use crate::code_complexity::cognitive::outline::{Element, ElementId, Mark, Outline, Position};
use crate::code_complexity::cognitive::score::score;

const LENGTH: u32 = 10_000;

#[test]
fn scores_else_if_chain_of_ten_thousand_clauses() {
    let mut outline = Writer::default();
    let mut next = None;
    for line in (2..LENGTH + 2).rev() {
        let else_part = next.map(|conditional| ElsePart {
            keyword: Some(mark(line + 1, "else")),
            is_block: false,
            content: vec![conditional],
        });
        next = Some(outline.push(Kind::Conditional {
            keyword: mark(line, "if"),
            then_branch: vec![],
            else_part,
        }));
    }
    let outline = outline.function_holding(next.expect("a chain"));

    let scores = score(&outline);

    assert_eq!(scores[0].score, LENGTH);
}

#[test]
fn scores_expression_of_ten_thousand_operators() {
    let mut outline = Writer::default();
    let mut expression = outline.push(Kind::Neutral { parts: vec![] });
    for line in 2..LENGTH + 2 {
        let connective = if line % 2 == 0 {
            Connective::Conjunction
        } else {
            Connective::Disjunction
        };
        let operand = outline.push(Kind::Neutral { parts: vec![] });
        let operator = Operator {
            mark: mark(line, "op"),
            connective,
        };
        expression = outline.push_with_rest(
            Kind::Logical {
                operators: vec![operator],
            },
            vec![expression, operand],
        );
    }
    let outline = outline.function_holding(expression);

    let scores = score(&outline);

    assert_eq!(scores[0].score, LENGTH);
}

#[derive(Default)]
struct Writer {
    elements: Vec<Element>,
}

impl Writer {
    fn push(&mut self, kind: Kind<ElementId, Mark>) -> ElementId {
        self.push_with_rest(kind, vec![])
    }

    fn push_with_rest(&mut self, kind: Kind<ElementId, Mark>, rest: Vec<ElementId>) -> ElementId {
        self.elements.push(Element { kind, rest });
        ElementId::new(self.elements.len() - 1)
    }

    /// The outline of a file holding one function, `f`, whose body is `code`.
    fn function_holding(mut self, code: ElementId) -> Outline {
        let function = self.push(Kind::Function {
            mark: mark(1, "function"),
            naming: Naming {
                declared: Some(mark(1, "f")),
                ..Naming::default()
            },
            header: vec![],
            body: vec![code],
        });
        let root = self.push_with_rest(Kind::Neutral { parts: vec![] }, vec![function]);
        Outline {
            elements: self.elements,
            root,
        }
    }
}

fn mark(line: u32, label: &str) -> Mark {
    Mark {
        at: Position {
            byte: line as usize,
            line,
        },
        label: label.to_owned().into(),
    }
}
