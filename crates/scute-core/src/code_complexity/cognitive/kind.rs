use std::borrow::Cow;

/// The language's own words for a construct: 'elif', 'match', 'for...of', 'closure', '&&'.
/// Product output only. The scorer never branches on a label.
pub type Label = Cow<'static, str>;

/// One model concept and what it claims. `P` is a part, `M` a location with its label (C31).
/// Unclaimed children of the node become its element's plain code: its header (C15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind<P, M> {
    /// C1, a unit of code that runs when it's invoked.
    Function {
        mark: M,
        naming: Naming<M>,
        header: Vec<P>,
        body: Vec<P>,
    },
    /// C7, D9. Holds declarations under a name and isn't a unit. Claims nothing: everything it
    /// holds is its plain code, at its own level.
    Grouping { naming: Naming<M> },
    /// C8. The else part is read by R3.
    Conditional {
        keyword: M,
        then_branch: Vec<P>,
        else_part: Option<ElsePart<P, M>>,
    },
    /// C11, located at its operator.
    Ternary {
        operator: M,
        then_branch: Vec<P>,
        else_branch: Vec<P>,
    },
    /// C12. A construct without a subject is a chain of conditionals, not a switch (A13).
    Switch { keyword: M, cases: Vec<P> },
    /// C13, D16.
    Loop {
        keyword: M,
        body: Vec<P>,
        else_clause: Option<ElseClause<P, M>>,
    },
    /// C16, C14. The protected block, resources and `finally` stay unclaimed: plain.
    Try {
        catches: Vec<Catch<P, M>>,
        else_clause: Option<ElseClause<P, M>>,
    },
    /// C19. One or more operators; its operands stay unclaimed. The scorer sorts operators (C23).
    Logical { operators: Vec<Operator<M>> },
    /// C20. Its inner expression stays unclaimed.
    Parentheses,
    /// C26, a jump that designates a label or a number. A jump that designates neither is `Neutral`.
    Jump { keyword: M, target: Target },
    /// C27, D18. At this point, this code makes a function run. `candidates` are the functions of
    /// this file it may make run: references, not parts. Empty when the language finds none,
    /// several when it can't tell them apart. A call links only with exactly one (D10).
    Call { mark: M, candidates: Vec<P> },
    /// Everything that earns nothing and opens no level.
    Neutral { parts: Vec<P> },
}

/// C33: what's written that names a function or a grouping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming<M> {
    /// Its declared name: `function walk`, a method's name, `class Cart`.
    pub declared: Option<M>,
}

/// A conditional's else part, as written (C9, C10). Whether it becomes an else-if clause
/// or an else clause is R3's decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElsePart<P, M> {
    /// The else part's own keyword. `None` when it has none, as when one keyword spells
    /// the else and the if together (e.g. `elif`).
    pub keyword: Option<M>,
    pub is_block: bool,
    /// One element per item the else part holds, so R3's "exactly one element" is countable.
    pub content: Vec<P>,
}

/// The else of a loop or a `try` (D14). Always an else clause, never read by R3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElseClause<P, M> {
    pub keyword: M,
    pub branch: Vec<P>,
}

/// C14. The caught types, binding and filter stay unclaimed: the catch's header, at the try's level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catch<P, M> {
    pub keyword: M,
    pub body: Vec<P>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operator<M> {
    pub mark: M,
    pub connective: Connective,
}

/// C19, D15.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connective {
    Conjunction,
    Disjunction,
    ExclusiveOr,
}

/// C26: a label, or a number k. The scorer decides which count (R11), so `Levels(1)` is a
/// valid answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Label(String),
    Levels(u32),
}
