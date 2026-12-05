//! Conditional chains: an `if`, its else-ifs and its else, read clause by clause.

use super::{Walk, level};
use crate::code_complexity::cognitive::kind::{Conditional, ElsePart, Kind, Label};
use crate::code_complexity::cognitive::outline::{Element, ElementId, Mark};
use crate::code_complexity::cognitive::score::evidence::{Increment, LevelKind};

/// One conditional of a chain, as the outline holds it.
pub(super) struct Clause<'o> {
    pub keyword: &'o Mark,
    pub condition: &'o [ElementId],
    pub then_branch: &'o [ElementId],
    pub else_part: Option<&'o ElsePart<ElementId, Mark>>,
}

impl<'o> Clause<'o> {
    pub fn new(conditional: &'o Conditional<ElementId, Mark>, condition: &'o [ElementId]) -> Self {
        Self {
            keyword: &conditional.keyword,
            condition,
            then_branch: &conditional.then_branch,
            else_part: conditional.else_part.as_ref(),
        }
    }

    fn of(element: &'o Element) -> Option<Self> {
        let Kind::Conditional(conditional) = &element.kind else {
            return None;
        };
        Some(Self::new(conditional, &element.rest))
    }
}

impl<'o> Walk<'o> {
    /// The chain's `if` is a structure. Every clause's condition sits at the chain's level and
    /// its branch one level deeper. An else part continues the chain when it holds only a
    /// conditional, with no block around it, and closes it with an else clause otherwise.
    pub(super) fn chain(&mut self, head: Clause<'o>) {
        self.structural(head.keyword);
        let mut branch = level(LevelKind::IfBranch, head.keyword);
        let mut clause = head;
        loop {
            self.region(clause.condition);
            self.governed(branch, clause.then_branch);
            let Some(else_part) = clause.else_part else {
                return;
            };
            let Some(next) = self.joined_conditional(else_part) else {
                let at = else_part.keyword.as_ref().unwrap_or(clause.keyword);
                return self.else_clause(at, &else_part.content);
            };
            let merged = Mark {
                at: next.keyword.at,
                label: else_if_label(else_part.keyword.as_ref(), next.keyword),
            };
            self.entry(&merged, Increment::Else);
            branch = level(LevelKind::ElseIfBranch, &merged);
            clause = next;
        }
    }

    /// The conditional an else part joins to its chain: its only element, with no block around it.
    fn joined_conditional(&self, else_part: &'o ElsePart<ElementId, Mark>) -> Option<Clause<'o>> {
        let outline = self.outline;
        match else_part.content.as_slice() {
            [only] if !else_part.is_block => Clause::of(outline.element(*only)),
            _ => None,
        }
    }

    /// An else clause, of a chain, a loop or a `try`: one increment that pays nothing for its
    /// depth, and its branch one level deeper.
    pub(super) fn else_clause(&mut self, at: &Mark, branch: &[ElementId]) {
        self.entry(at, Increment::Else);
        self.governed(level(LevelKind::ElseBranch, at), branch);
    }
}

/// The else-if's words: the else keyword's and the conditional's, or the conditional's alone.
fn else_if_label(else_keyword: Option<&Mark>, conditional: &Mark) -> Label {
    match else_keyword {
        Some(keyword) => format!("{} {}", keyword.label, conditional.label).into(),
        None => conditional.label.clone(),
    }
}
