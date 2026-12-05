//! Logical expressions: their runs of like operators and their operands.

use super::Walk;
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::{ElementId, Mark, Outline};
use crate::code_complexity::cognitive::score::evidence::{Detail, Rule};

impl<'o> Walk<'o> {
    /// One entry per run of like operators, read in source order, at the run's first operator.
    /// Then the operands, as ordinary code at the level around the expression.
    pub(super) fn logical(&mut self, operators: &'o [Operator<Mark>], operands: &'o [ElementId]) {
        let mut expression = Expression::read(self.outline, operators, operands);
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

/// A logical expression's operators and its operands: everything joined by logical operators,
/// directly or through parentheses that only group.
#[derive(Default)]
struct Expression<'o> {
    operators: Vec<&'o Operator<Mark>>,
    operands: Vec<ElementId>,
}

impl<'o> Expression<'o> {
    fn read(outline: &'o Outline, operators: &'o [Operator<Mark>], parts: &'o [ElementId]) -> Self {
        let mut expression = Self::default();
        let mut pending = vec![(operators, parts)];
        while let Some((operators, parts)) = pending.pop() {
            expression.operators.extend(operators);
            pending.extend(
                parts
                    .iter()
                    .filter_map(|&part| expression.continued_or_operand(outline, part)),
            );
        }
        expression
    }

    /// The logical element `part` continues the expression with, or none when `part` is one of
    /// its operands.
    fn continued_or_operand(
        &mut self,
        outline: &'o Outline,
        part: ElementId,
    ) -> Option<(&'o [Operator<Mark>], &'o [ElementId])> {
        let inner = continued(outline, part);
        if inner.is_none() {
            self.operands.push(part);
        }
        inner
    }
}

/// The logical element a part continues its expression with: itself, or the one inside
/// parentheses that hold only it.
fn continued(outline: &Outline, id: ElementId) -> Option<(&[Operator<Mark>], &[ElementId])> {
    let mut element = outline.element(id);
    loop {
        match (&element.kind, element.rest.as_slice()) {
            (Kind::Logical { operators }, parts) => return Some((operators, parts)),
            (Kind::Parentheses, [inner]) => element = outline.element(*inner),
            _ => return None,
        }
    }
}
