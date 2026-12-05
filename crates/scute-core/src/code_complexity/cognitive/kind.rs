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
    /// C8. The else part is read by R3.
    Conditional {
        keyword: M,
        then_branch: Vec<P>,
        else_part: Option<ElsePart<P, M>>,
    },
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
