//! R8, R9: logical expressions, their runs and their operands.

use super::Walk;
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::{ElementId, Mark, Outline};
use crate::code_complexity::cognitive::score::evidence::{Detail, Rule};

impl Walk<'_> {
    /// One entry per run of like operators, at its first operator in source order (C23). Then
    /// the operands, as ordinary code at the level around the expression (R9).
    pub(super) fn logical(&mut self, root: ElementId) {
        let mut expression = Expression::default();
        expression.flatten(self.outline, root);
        expression
            .operators
            .sort_by_key(|operator| operator.mark.at.byte);
        for run in expression
            .operators
            .chunk_by(|a, b| a.connective == b.connective)
        {
            self.entry(&run[0].mark, 1, Rule::R8, Detail::Run(run[0].connective));
        }
        self.region(&expression.operands);
    }
}

/// C22: a logical expression's operators and its operands.
#[derive(Default)]
struct Expression<'o> {
    operators: Vec<&'o Operator<Mark>>,
    operands: Vec<ElementId>,
}

impl<'o> Expression<'o> {
    fn flatten(&mut self, outline: &'o Outline, id: ElementId) {
        let element = outline.element(id);
        let Kind::Logical { operators } = &element.kind else {
            unreachable!("a logical element")
        };
        self.operators.extend(operators);
        for &part in &element.rest {
            match continued(outline, part) {
                Some(inner) => self.flatten(outline, inner),
                None => self.operands.push(part),
            }
        }
    }
}

/// The logical element a part continues the expression with: itself, or the one inside
/// parentheses that hold only it (C20).
fn continued(outline: &Outline, id: ElementId) -> Option<ElementId> {
    let element = outline.element(id);
    match (&element.kind, element.rest.as_slice()) {
        (Kind::Logical { .. }, _) => Some(id),
        (Kind::Parentheses, [inner]) => continued(outline, *inner),
        _ => None,
    }
}
