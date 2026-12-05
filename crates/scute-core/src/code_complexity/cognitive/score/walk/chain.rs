//! R3: conditional chains, read clause by clause.

use super::{Walk, level};
use crate::code_complexity::cognitive::kind::{ElsePart, Kind, Label};
use crate::code_complexity::cognitive::outline::{ElementId, Mark};
use crate::code_complexity::cognitive::score::evidence::{Detail, Level, LevelKind, Rule};

impl Walk<'_> {
    /// R6 for the chain's `if`, then its clauses.
    pub(super) fn chain(&mut self, head: ElementId) {
        let Kind::Conditional { keyword, .. } = &self.outline.element(head).kind else {
            unreachable!("a conditional element")
        };
        self.structural(keyword);
        self.clause(head, level(LevelKind::IfBranch, keyword));
    }

    /// R3: one clause of a chain. Its condition sits at the chain's level and its branch one level
    /// deeper. Its else part continues the chain or closes it.
    fn clause(&mut self, conditional: ElementId, branch: Level) {
        let element = self.outline.element(conditional);
        let Kind::Conditional {
            keyword,
            then_branch,
            else_part,
        } = &element.kind
        else {
            unreachable!("a conditional element")
        };
        self.region(&element.rest);
        self.governed(branch, then_branch);
        let Some(else_part) = else_part else { return };
        if let Some(next) = self.joined_conditional(else_part) {
            self.else_if_clause(next, else_part.keyword.as_ref());
        } else {
            let at = else_part.keyword.as_ref().unwrap_or(keyword);
            self.else_clause(at, &else_part.content);
        }
    }

    /// R3 step 2: the conditional an else part joins to the chain, when it holds only that
    /// conditional and no block.
    fn joined_conditional(&self, else_part: &ElsePart<ElementId, Mark>) -> Option<ElementId> {
        match else_part.content.as_slice() {
            [only] if !else_part.is_block && self.is_conditional(*only) => Some(*only),
            _ => None,
        }
    }

    fn is_conditional(&self, id: ElementId) -> bool {
        matches!(self.outline.element(id).kind, Kind::Conditional { .. })
    }

    /// R7, located at the merged conditional (C31) and labelled with the else's and the
    /// conditional's words.
    fn else_if_clause(&mut self, conditional: ElementId, else_keyword: Option<&Mark>) {
        let Kind::Conditional { keyword, .. } = &self.outline.element(conditional).kind else {
            unreachable!("a conditional element")
        };
        let merged = Mark {
            at: keyword.at,
            label: else_if_label(else_keyword, keyword),
        };
        self.entry(&merged, 1, Rule::R7, Detail::None);
        self.clause(conditional, level(LevelKind::ElseIfBranch, &merged));
    }

    /// R7: an else clause and its branch.
    pub(super) fn else_clause(&mut self, at: &Mark, branch: &[ElementId]) {
        self.entry(at, 1, Rule::R7, Detail::None);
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
