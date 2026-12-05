//! Outlines far deeper than handwritten code goes, as generated code writes them. Each outline is
//! built element by element, so nothing but the scorer runs deep, on a test thread's stack.

use super::builder::mark;
use super::expect::assert_scores;
use crate::code_complexity::cognitive::kind::{
    Conditional, Connective, ElsePart, Function, Kind, Logical, Naming, Neutral, Operator,
};
use crate::code_complexity::cognitive::outline::{Element, ElementId, FunctionId, Mark, Outline};

const LENGTH: u32 = 10_000;

#[test]
fn scores_else_if_chain_of_ten_thousand_clauses_without_deep_recursion() {
    let mut outline = Writer::default();
    let mut next = None;
    for line in (2..LENGTH + 2).rev() {
        let else_part = next.map(|conditional| ElsePart {
            keyword: Some(mark(line + 1, "else")),
            is_block: false,
            content: vec![conditional],
        });
        next = Some(outline.push(Kind::Conditional(Conditional {
            keyword: mark(line, "if"),
            then_branch: vec![],
            else_part,
        })));
    }
    let outline = outline.function_holding(next.into_iter().collect());

    assert_scores(&outline, [format!("f @1: {LENGTH}").as_str()]);
}

#[test]
fn scores_expression_of_ten_thousand_operators_without_deep_recursion() {
    let mut outline = Writer::default();
    let mut expression = outline.plain();
    for line in 2..LENGTH + 2 {
        let connective = if line % 2 == 0 {
            Connective::Conjunction
        } else {
            Connective::Disjunction
        };
        let operand = outline.plain();
        let operator = Operator {
            mark: mark(line, "op"),
            connective,
        };
        expression = outline.push_with_rest(
            Kind::Logical(Logical {
                operators: vec![operator],
            }),
            vec![expression, operand],
        );
    }
    let outline = outline.function_holding(vec![expression]);

    assert_scores(&outline, [format!("f @1: {LENGTH}").as_str()]);
}

/// Pushes elements one by one, children before their parent.
#[derive(Default)]
struct Writer {
    elements: Vec<Element>,
}

impl Writer {
    fn push(&mut self, kind: Kind<ElementId, FunctionId, Mark>) -> ElementId {
        self.push_with_rest(kind, vec![])
    }

    fn push_with_rest(
        &mut self,
        kind: Kind<ElementId, FunctionId, Mark>,
        rest: Vec<ElementId>,
    ) -> ElementId {
        self.elements.push(Element { kind, rest });
        ElementId::new(self.elements.len() - 1)
    }

    fn plain(&mut self) -> ElementId {
        self.push(Kind::Neutral(Neutral { parts: vec![] }))
    }

    /// The outline of a file holding one function, `f`, whose body is `body`.
    fn function_holding(mut self, body: Vec<ElementId>) -> Outline {
        let function = self.push(Kind::Function(Function {
            mark: mark(1, "function"),
            naming: Naming {
                declared: Some(mark(1, "f")),
                ..Naming::default()
            },
            header: vec![],
            body,
        }));
        let root = self.push_with_rest(Kind::Neutral(Neutral { parts: vec![] }), vec![function]);
        Outline {
            elements: self.elements,
            root,
        }
    }
}
