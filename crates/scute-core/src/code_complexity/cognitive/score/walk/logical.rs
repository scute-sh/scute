//! Logical expressions: their runs of like operators and their operands.

use super::{Step, Walk};
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::{Element, ElementId, Mark};
use crate::code_complexity::cognitive::score::evidence::Increment;
use crate::code_complexity::cognitive::score::malformed::{Holder, MalformedOutline};

/// A logical element of an expression: its operators and the parts they join.
#[derive(Clone, Copy)]
struct Joined<'o> {
    id: ElementId,
    operators: &'o [Operator<Mark>],
    parts: &'o [ElementId],
}

/// What a part of a logical element is to its expression.
enum Part<'o> {
    /// A logical element that continues the expression.
    Continues(Joined<'o>),
    /// An operand, as ordinary code, and the element holding it.
    Operand(ElementId, Holder),
}

/// A logical expression's operators and its operands.
#[derive(Default)]
struct Expression<'o> {
    operators: Vec<&'o Operator<Mark>>,
    operands: Vec<(ElementId, Holder)>,
}

impl<'o> Walk<'o> {
    /// One entry per run of like operators, read in source order, at the run's first operator.
    /// Then the operands, as ordinary code at the level around the expression.
    pub(super) fn logical(
        &mut self,
        id: ElementId,
        operators: &'o [Operator<Mark>],
        parts: &'o [ElementId],
    ) -> Result<Vec<Step<'o>>, MalformedOutline> {
        let root = Joined {
            id,
            operators,
            parts,
        };
        let mut expression = self.read_expression(root)?;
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
        let operands = expression.operands.into_iter();
        Ok(operands
            .map(|(id, holder)| Step::Visit { id, holder })
            .collect())
    }

    /// Everything joined by logical operators, directly or through parentheses that only group.
    fn read_expression(&mut self, root: Joined<'o>) -> Result<Expression<'o>, MalformedOutline> {
        let mut expression = Expression::default();
        let mut pending = vec![root];
        while let Some(joined) = pending.pop() {
            expression.operators.extend(joined.operators);
            pending.extend(self.read_parts(joined, &mut expression.operands)?);
        }
        Ok(expression)
    }

    /// The logical elements the parts of `joined` continue the expression with. The other parts
    /// are its operands.
    fn read_parts(
        &mut self,
        joined: Joined<'o>,
        operands: &mut Vec<(ElementId, Holder)>,
    ) -> Result<Vec<Joined<'o>>, MalformedOutline> {
        let mut continued = vec![];
        for &part in joined.parts {
            match self.read_part(part, Holder::Element(joined.id))? {
                Part::Continues(inner) => continued.push(inner),
                Part::Operand(operand, holder) => operands.push((operand, holder)),
            }
        }
        Ok(continued)
    }

    /// A part continues the expression when it's a logical element, or parentheses holding only
    /// one. The walk claims what the expression takes in: the logical element, and parentheses
    /// it looks through, since what they hold stands in for them.
    fn read_part(&mut self, part: ElementId, holder: Holder) -> Result<Part<'o>, MalformedOutline> {
        let (mut id, mut holder) = (part, holder);
        loop {
            if let Some(joined) = self.claim_if(id, holder, |element| joined(id, element))? {
                return Ok(Part::Continues(joined));
            }
            match self.claim_if(id, holder, held_alone)? {
                Some(inner) => (id, holder) = (inner, Holder::Element(id)),
                None => return Ok(Part::Operand(id, holder)),
            }
        }
    }
}

/// What the logical element `id` joins.
fn joined(id: ElementId, element: &Element) -> Option<Joined<'_>> {
    let Kind::Logical(logical) = &element.kind else {
        return None;
    };
    Some(Joined {
        id,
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
