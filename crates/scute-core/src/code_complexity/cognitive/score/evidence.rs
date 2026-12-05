//! What the scorer reports: each scored function with one evidence entry per increment.
//! Amounts and levels come from the model, every word from the outline's labels.

use super::names::FunctionNames;
use super::walk::Walked;
use std::collections::HashMap;

use crate::code_complexity::cognitive::kind::{Connective, Label, Target};
use crate::code_complexity::cognitive::outline::FunctionId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionScore {
    /// C33, D21: the named groupings around it, outermost first, then its own name, joined by
    /// ` > `: `describe 'app' > it 'renders'`, `Cart > total`.
    pub name: String,
    /// C31: where its name is written.
    pub line: u32,
    /// R14: the sum of its evidence's amounts.
    pub score: u32,
    /// In source order, a structural entry before its nesting entry.
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub rule: Rule,
    pub line: u32,
    pub amount: u32,
    /// The words of what it's charged for: 'if', 'else if', '&&', 'continue OUT', 'isOdd(…)'.
    pub label: Label,
    pub detail: Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    R6,
    R7,
    R8,
    R11,
    R12,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detail {
    None,
    /// R6 nesting: one level per unit of the amount, outermost first.
    Nesting(Vec<Level>),
    /// R8: the connective of the run.
    Run(Connective),
    /// R11: where the jump goes.
    Jump(Target),
    /// R12: one cycle, starting and ending at the function charged.
    Recursion(Vec<FunctionRef>),
}

/// C29.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncrementKind {
    Structural,
    Nesting,
    Hybrid,
    Fundamental,
}

impl Evidence {
    /// 4.2: a nesting entry adds one per level it lists, any other entry adds 1.
    fn is_consistent(&self) -> bool {
        match &self.detail {
            Detail::Nesting(levels) => !levels.is_empty() && self.amount as usize == levels.len(),
            _ => self.amount == 1,
        }
    }

    /// C29, derived from the rule and the detail.
    pub fn kind(&self) -> IncrementKind {
        match (self.rule, &self.detail) {
            (Rule::R6, Detail::Nesting(_)) => IncrementKind::Nesting,
            (Rule::R6, _) => IncrementKind::Structural,
            (Rule::R7, _) => IncrementKind::Hybrid,
            (Rule::R8 | Rule::R11 | Rule::R12, _) => IncrementKind::Fundamental,
        }
    }
}

/// A function on a recursion cycle, by its own name and the line it's located at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionRef {
    pub name: String,
    pub line: u32,
}

/// C17: identified by its concept and line. `label` is the language's word for the structure
/// that opened it ('for', 'lambda'), for display only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub kind: LevelKind,
    pub line: u32,
    pub label: Label,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelKind {
    IfBranch,
    ElseIfBranch,
    ElseBranch,
    TernaryThen,
    TernaryElse,
    SwitchCases,
    LoopBody,
    CatchBody,
    FunctionBody,
}

/// R14: each scored function with its entries in source order, summed. Entries at the same
/// position keep the walk's order, so a structural entry comes before its nesting entry.
pub fn assemble(names: &FunctionNames, walked: Walked) -> Vec<FunctionScore> {
    let mut entries = walked.entries;
    entries.sort_by_key(|entry| entry.at.byte);
    let mut owned: HashMap<FunctionId, Vec<Evidence>> = HashMap::new();
    for entry in entries {
        debug_assert!(entry.evidence.is_consistent(), "{:?}", entry.evidence);
        owned.entry(entry.owner).or_default().push(entry.evidence);
    }
    let mut scored = walked.scored;
    scored.sort_by_key(|&f| names.location(f).at.byte);
    scored
        .into_iter()
        .map(|f| {
            let evidence = owned.remove(&f).unwrap_or_default();
            FunctionScore {
                name: names.reported(f).to_owned(),
                line: names.location(f).at.line,
                score: evidence.iter().map(|e| e.amount).sum(),
                evidence,
            }
        })
        .collect()
}
