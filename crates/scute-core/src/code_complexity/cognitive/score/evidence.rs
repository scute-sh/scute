//! What the scorer reports: each scored function with one evidence entry per increment.
//! Amounts and levels come from the scoring rules, every word from the outline's labels.

use std::fmt;

use super::stack::Stack;
use crate::code_complexity::cognitive::kind::{Connective, Label, Target};

/// What the scorer reports for an outline: every function no function encloses, scored or not,
/// each list in source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scores {
    pub scored: Vec<FunctionScore>,
    pub not_scored: Vec<NotScored>,
}

/// A function no function encloses that the scorer doesn't score, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotScored {
    pub name: ReportedName,
    /// The line its name is written on, or its first token's when nothing names it.
    pub line: u32,
    pub reason: NotScoredReason,
}

/// Why a function isn't scored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotScoredReason {
    /// Functions nest more than `limit` levels deep inside it.
    FunctionsNestedTooDeep { limit: usize },
}

/// A function no function encloses, with its score and the increments that make it up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionScore {
    pub name: ReportedName,
    /// The line its name is written on, or its first token's when nothing names it.
    pub line: u32,
    /// The sum of its evidence's amounts.
    pub score: u64,
    /// In source order, a structure's entry before the entry for its nesting.
    pub evidence: Vec<Evidence>,
}

/// One increment of a scored function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    /// The line it's charged at.
    pub line: u32,
    /// The words of what it's charged for: 'if', 'else if', '&&', 'continue OUT', 'isOdd(…)'.
    pub label: Label,
    pub increment: Increment,
}

/// What an increment is charged for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Increment {
    /// A structure that breaks the flow and opens a level: an `if`, a ternary, a switch, a
    /// loop, a catch clause.
    Structure,
    /// What a structure pays for its depth: one for each level around it.
    Nesting(Levels),
    /// An else-if or an else, of a chain, a loop or a `try`. It opens a level but pays nothing
    /// for its depth.
    Else,
    /// A run of like logical operators.
    Run(Connective),
    /// A jump to a label, or across two levels or more.
    Jump(Target),
    /// The function's first call, in source order, that leads back to it.
    Recursion(Cycle),
}

/// How a recursive call leads back to the function that makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cycle {
    /// A shortest cycle through the call, starting and ending at the function.
    Traced(Vec<FunctionRef>),
    /// The function and the one its call goes to, without the way back: more than
    /// [`CYCLE_TRACING_LIMIT`](super::CYCLE_TRACING_LIMIT) functions of the file each lead to
    /// all the others through their calls, too many to search through.
    Untraced {
        function: FunctionRef,
        called: FunctionRef,
    },
}

/// The four types of increment, by what they cost and whether they open a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncrementType {
    /// A structure's +1. It opens a level and pays for its depth.
    Structural,
    /// What a structure pays for its depth: one for each level around it.
    Nesting,
    /// An else-if's or an else's +1. It opens a level but pays nothing for its depth.
    Hybrid,
    /// A run's, a jump's or a recursion's +1. It opens no level.
    Fundamental,
}

impl Evidence {
    /// One for each level a nesting increment counts, one for any other increment.
    pub fn amount(&self) -> u32 {
        match &self.increment {
            Increment::Nesting(levels) => u32::try_from(levels.len()).unwrap_or(u32::MAX),
            Increment::Structure
            | Increment::Else
            | Increment::Run(_)
            | Increment::Jump(_)
            | Increment::Recursion(_) => 1,
        }
    }

    /// The type of increment this is.
    pub fn increment_type(&self) -> IncrementType {
        match self.increment {
            Increment::Structure => IncrementType::Structural,
            Increment::Nesting(_) => IncrementType::Nesting,
            Increment::Else => IncrementType::Hybrid,
            Increment::Run(_) | Increment::Jump(_) | Increment::Recursion(_) => {
                IncrementType::Fundamental
            }
        }
    }
}

/// A function on a recursion cycle, by its own name and the line it's located at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionRef {
    pub name: String,
    pub line: u32,
}

/// A nesting level: the kind of region it is, and the words of the structure that opened it
/// ('for', 'lambda'), for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub region: Region,
    pub label: Label,
}

/// The regions that nest code one level deeper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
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

/// The levels around a structure, outermost first. Structures nested in the same regions share
/// the levels they have in common, so deep code costs one link per structure, not a copy of
/// every level around it.
#[derive(Clone, Default)]
pub struct Levels(Stack<Level>);

impl Levels {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Every level, outermost first.
    pub fn iter(&self) -> impl Iterator<Item = &Level> {
        let mut innermost_first: Vec<&Level> = self.0.iter().collect();
        innermost_first.reverse();
        innermost_first.into_iter()
    }

    /// These levels with `level` inside them.
    pub(super) fn within(&self, level: Level) -> Self {
        Self(self.0.push(level))
    }
}

impl fmt::Debug for Levels {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl PartialEq for Levels {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl Eq for Levels {}

/// The name a scored function is reported under: the named groupings around it, outermost first,
/// then its own name, or the language's word for it when nothing names it. It displays joined by
/// ` > `: `describe 'app' > it 'renders'`, `Cart > total`. Functions in the same groupings share
/// the path, so deep groupings cost one link per grouping, not a copy of the path per function.
#[derive(Clone)]
pub struct ReportedName {
    groupings: Stack<String>,
    own: String,
}

impl ReportedName {
    /// `own`, inside the named groupings `groupings` lists innermost first.
    pub(super) fn new(groupings: Stack<String>, own: String) -> Self {
        Self { groupings, own }
    }

    /// Each part of the name: the groupings, outermost first, then the function's own name.
    pub fn parts(&self) -> impl Iterator<Item = &str> {
        let mut innermost_first: Vec<&str> = self.groupings.iter().map(String::as_str).collect();
        innermost_first.reverse();
        innermost_first.into_iter().chain([self.own.as_str()])
    }
}

impl fmt::Display for ReportedName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, part) in self.parts().enumerate() {
            if i > 0 {
                f.write_str(" > ")?;
            }
            f.write_str(part)?;
        }
        Ok(())
    }
}

impl fmt::Debug for ReportedName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_string())
    }
}

impl PartialEq for ReportedName {
    fn eq(&self, other: &Self) -> bool {
        self.groupings.len() == other.groupings.len() && self.parts().eq(other.parts())
    }
}

impl Eq for ReportedName {}
