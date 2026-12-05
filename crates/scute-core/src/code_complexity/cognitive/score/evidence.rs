//! What the scorer reports: each scored function with one evidence entry per increment.
//! Amounts and levels come from the scoring rules, every word from the outline's labels.

use crate::code_complexity::cognitive::kind::{Connective, Label, Target};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionScore {
    /// The named groupings around it, outermost first, then its own name, joined by ` > `:
    /// `describe 'app' > it 'renders'`, `Cart > total`.
    pub name: String,
    /// The line its name is written on.
    pub line: u32,
    /// The sum of its evidence's amounts.
    pub score: u32,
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
    /// A structure that breaks the flow and opens a level: a conditional, a ternary, a switch,
    /// a loop, a catch clause.
    Structure,
    /// What a structure pays for its depth: one for each level around it, outermost first.
    Nesting(Vec<Level>),
    /// An else-if or an else, of a chain, a loop or a `try`. It opens a level but pays nothing
    /// for its depth.
    Else,
    /// A run of like logical operators.
    Run(Connective),
    /// A jump to a label, or across two levels or more.
    Jump(Target),
    /// A call that leads back to the function charged: one shortest cycle, starting and
    /// ending at that function.
    Recursion(Vec<FunctionRef>),
}

/// The four kinds of increment, by what they cost and whether they open a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncrementKind {
    Structural,
    Nesting,
    Hybrid,
    Fundamental,
}

impl Evidence {
    /// One for each level a nesting increment counts, one for any other increment.
    pub fn amount(&self) -> u32 {
        match &self.increment {
            Increment::Nesting(levels) => {
                u32::try_from(levels.len()).expect("fewer levels than fit in u32")
            }
            _ => 1,
        }
    }

    pub fn kind(&self) -> IncrementKind {
        match self.increment {
            Increment::Structure => IncrementKind::Structural,
            Increment::Nesting(_) => IncrementKind::Nesting,
            Increment::Else => IncrementKind::Hybrid,
            Increment::Run(_) | Increment::Jump(_) | Increment::Recursion(_) => {
                IncrementKind::Fundamental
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

/// A nesting level: what region of which structure, with the line of that structure and its
/// words ('for', 'lambda'), for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    pub kind: LevelKind,
    pub line: u32,
    pub label: Label,
}

/// The regions that nest code one level deeper.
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
