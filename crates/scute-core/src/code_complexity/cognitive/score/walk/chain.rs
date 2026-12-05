//! Conditional chains: an `if`, its else-ifs and its else, read clause by clause.

use super::{Step, Walk, level, visits};
use crate::code_complexity::cognitive::kind::{Conditional, ElsePart, Kind, Label};
use crate::code_complexity::cognitive::outline::{ElementId, Mark};
use crate::code_complexity::cognitive::score::evidence::{Increment, Level, Region};
use crate::code_complexity::cognitive::score::malformed::MalformedOutline;

/// One conditional of a chain, as the outline holds it.
#[derive(Clone, Copy)]
pub(super) struct Clause<'o> {
    keyword: &'o Mark,
    condition: &'o [ElementId],
    then_branch: &'o [ElementId],
    else_part: Option<&'o ElsePart<ElementId, Mark>>,
}

impl<'o> Clause<'o> {
    /// The clause a conditional element holds, with its plain code as its condition.
    pub(super) fn new(
        conditional: &'o Conditional<ElementId, Mark>,
        condition: &'o [ElementId],
    ) -> Self {
        Self {
            keyword: &conditional.keyword,
            condition,
            then_branch: &conditional.then_branch,
            else_part: conditional.else_part.as_ref(),
        }
    }
}

impl<'o> Walk<'o> {
    /// The chain's `if` is a structure. Every clause's condition sits at the chain's level and
    /// its branch one level deeper.
    pub(super) fn chain(&mut self, head: Clause<'o>) -> Vec<Step<'o>> {
        self.structural(head.keyword);
        let branch = level(Region::IfBranch, head.keyword);
        self.clause(head, branch)
    }

    fn clause(&self, clause: Clause<'o>, branch: Level) -> Vec<Step<'o>> {
        let else_part = clause.else_part.map(|else_part| Step::ElsePart {
            else_part,
            keyword: clause.keyword,
        });
        visits(clause.condition)
            .chain(self.governed(branch, clause.then_branch))
            .chain(else_part)
            .collect()
    }

    /// An else part continues the chain when it holds only a conditional, with no block around
    /// it: an else-if, one increment that pays nothing for its depth. Anything else closes the
    /// chain with an else clause.
    pub(super) fn continue_chain(
        &mut self,
        else_part: &'o ElsePart<ElementId, Mark>,
        keyword: &Mark,
    ) -> Result<Vec<Step<'o>>, MalformedOutline> {
        let Some(next) = self.joined_conditional(else_part)? else {
            let at = else_part.keyword.as_ref().unwrap_or(keyword);
            return Ok(self.else_clause(at, &else_part.content));
        };
        let merged = Mark {
            at: next.keyword.at,
            label: else_if_label(else_part.keyword.as_ref(), next.keyword),
        };
        self.entry(&merged, Increment::Else);
        Ok(self.clause(next, level(Region::ElseIfBranch, &merged)))
    }

    /// The conditional an else part joins to its chain: its only element, with no block
    /// around it.
    fn joined_conditional(
        &mut self,
        else_part: &'o ElsePart<ElementId, Mark>,
    ) -> Result<Option<Clause<'o>>, MalformedOutline> {
        let [only] = else_part.content.as_slice() else {
            return Ok(None);
        };
        if else_part.is_block {
            return Ok(None);
        }
        self.claim_if(*only, |element| match &element.kind {
            Kind::Conditional(conditional) => Some(Clause::new(conditional, &element.rest)),
            _ => None,
        })
    }
}

/// The else-if's words: the else keyword's and the conditional's, or the conditional's alone.
fn else_if_label(else_keyword: Option<&Mark>, conditional: &Mark) -> Label {
    match else_keyword {
        Some(keyword) => format!("{} {}", keyword.label, conditional.label).into(),
        None => conditional.label.clone(),
    }
}
