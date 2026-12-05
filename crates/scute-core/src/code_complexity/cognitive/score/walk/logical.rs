//! Logical expressions: their runs of like operators and their operands.

use super::{Step, Walk};
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::{Element, ElementId, Mark};
use crate::code_complexity::cognitive::score::evidence::Increment;
use crate::code_complexity::cognitive::score::malformed::MalformedOutline;

/// A logical element of an expression: its operators and the parts they join.
#[derive(Clone, Copy)]
struct Joined<'o> {
    operators: &'o [Operator<Mark>],
    parts: &'o [ElementId],
}

/// What a part of a logical element is to its expression.
enum Part<'o> {
    /// A logical element that continues the expression.
    Continues(Joined<'o>),
    /// An operand, as ordinary code.
    Operand(ElementId),
}

/// A logical expression's operators and its operands.
#[derive(Default)]
struct Expression<'o> {
    operators: Vec<&'o Operator<Mark>>,
    operands: Vec<ElementId>,
}

impl<'o> Walk<'o> {
    /// One entry per run of like operators, read in source order, at the run's first operator.
    /// Then the operands, as ordinary code at the level around the expression.
    pub(super) fn logical(
        &mut self,
        operators: &'o [Operator<Mark>],
        parts: &'o [ElementId],
    ) -> Result<Vec<Step<'o>>, MalformedOutline> {
        let mut expression = self.read_expression(Joined { operators, parts })?;
        expression
            .operators
            .sort_by_key(|operator| operator.mark.at.byte);
        for run in expression
            .operators
            .chunk_by(|a, b| a.connective == b.connective)
        {
            if let Some(first) = run.first() {
                self.entry(&first.mark, Increment::Run(first.connective));
            }
        }
        Ok(expression.operands.into_iter().map(Step::Visit).collect())
    }

    /// Everything joined by logical operators, directly or through parentheses that only group.
    fn read_expression(&mut self, root: Joined<'o>) -> Result<Expression<'o>, MalformedOutline> {
        let mut expression = Expression::default();
        let mut pending = vec![root];
        while let Some(joined) = pending.pop() {
            expression.operators.extend(joined.operators);
            pending.extend(self.read_parts(joined.parts, &mut expression.operands)?);
        }
        Ok(expression)
    }

    /// The logical elements `parts` continue the expression with. The other parts are its
    /// operands.
    fn read_parts(
        &mut self,
        parts: &'o [ElementId],
        operands: &mut Vec<ElementId>,
    ) -> Result<Vec<Joined<'o>>, MalformedOutline> {
        let mut continued = vec![];
        for &part in parts {
            match self.read_part(part)? {
                Part::Continues(inner) => continued.push(inner),
                Part::Operand(operand) => operands.push(operand),
            }
        }
        Ok(continued)
    }

    /// A part continues the expression when it's a logical element, or parentheses holding only
    /// one. The walk claims what the expression takes in: the logical element, and parentheses
    /// it looks through, since what they hold stands in for them.
    fn read_part(&mut self, part: ElementId) -> Result<Part<'o>, MalformedOutline> {
        let mut id = part;
        loop {
            if let Some(joined) = self.claim_if(id, joined)? {
                return Ok(Part::Continues(joined));
            }
            match self.claim_if(id, held_alone)? {
                Some(inner) => id = inner,
                None => return Ok(Part::Operand(id)),
            }
        }
    }
}

/// What a logical element joins.
fn joined(element: &Element) -> Option<Joined<'_>> {
    let Kind::Logical(logical) = &element.kind else {
        return None;
    };
    Some(Joined {
        operators: &logical.operators,
        parts: &element.rest,
    })
}

/// The one element parentheses hold, when they hold only one.
fn held_alone(element: &Element) -> Option<ElementId> {
    match (&element.kind, element.rest.as_slice()) {
        (Kind::Parentheses, &[inner]) => Some(inner),
        _ => None,
    }
}
