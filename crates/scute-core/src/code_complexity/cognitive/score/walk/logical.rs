//! Logical expressions: their runs of like operators and their operands.

use std::collections::HashSet;

use super::{Step, Walk};
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::{Element, ElementId, Mark};
use crate::code_complexity::cognitive::score::evidence::Increment;
use crate::code_complexity::cognitive::score::malformed::MalformedOutline;

/// An expression's next logical element: its operators and the parts they join.
type Joined<'o> = (&'o [Operator<Mark>], &'o [ElementId]);

impl<'o> Walk<'o> {
    /// One entry per run of like operators, read in source order, at the run's first operator.
    /// Then the operands, as ordinary code at the level around the expression.
    pub(super) fn logical(
        &mut self,
        operators: &'o [Operator<Mark>],
        parts: &'o [ElementId],
    ) -> Result<Vec<Step<'o>>, MalformedOutline> {
        let mut expression = self.read((operators, parts))?;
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
    fn read(&mut self, root: Joined<'o>) -> Result<Expression<'o>, MalformedOutline> {
        let mut expression = Expression::default();
        let mut pending = vec![root];
        while let Some((operators, parts)) = pending.pop() {
            expression.operators.extend(operators);
            pending.extend(self.split(parts, &mut expression.operands)?);
        }
        Ok(expression)
    }

    /// The logical elements `parts` continue the expression with. The other parts are its
    /// operands.
    fn split(
        &mut self,
        parts: &'o [ElementId],
        operands: &mut Vec<ElementId>,
    ) -> Result<Vec<Joined<'o>>, MalformedOutline> {
        let mut joined = vec![];
        for &part in parts {
            match self.continued(part)? {
                Some(inner) => joined.push(inner),
                None => operands.push(part),
            }
        }
        Ok(joined)
    }

    /// The logical element a part continues the expression with: itself, or the one inside
    /// parentheses that hold only it. The walk reaches them here, since the expression takes
    /// them in.
    fn continued(&mut self, part: ElementId) -> Result<Option<Joined<'o>>, MalformedOutline> {
        let (through, id, element) = self.through_parentheses(part)?;
        let Kind::Logical(logical) = &element.kind else {
            return Ok(None);
        };
        for id in through.into_iter().chain([id]) {
            self.reach(id)?;
        }
        Ok(Some((&logical.operators, &element.rest)))
    }

    /// The parentheses that only group around `part`, and the element they hold.
    fn through_parentheses(
        &self,
        part: ElementId,
    ) -> Result<(Vec<ElementId>, ElementId, &'o Element), MalformedOutline> {
        let mut through = vec![];
        let mut seen = HashSet::new();
        let mut id = part;
        loop {
            let element = self.peek(id)?;
            let (Kind::Parentheses, [inner]) = (&element.kind, element.rest.as_slice()) else {
                return Ok((through, id, element));
            };
            if !seen.insert(id) {
                return Err(MalformedOutline::ReachedTwice { id });
            }
            through.push(id);
            id = *inner;
        }
    }
}

/// A logical expression's operators and its operands.
#[derive(Default)]
struct Expression<'o> {
    operators: Vec<&'o Operator<Mark>>,
    operands: Vec<ElementId>,
}
