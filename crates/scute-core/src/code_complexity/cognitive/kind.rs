//! The outline's vocabulary. Each variant is a concept of the model, generic over its parts
//! and its locations, so the scorer reads it as `Kind<ElementId, Mark>`. Every fact belongs to
//! one element: nothing describes a file or a language as a whole.

use std::borrow::Cow;

/// The language's own words for a construct: 'elif', 'match', 'for...of', 'closure', '&&'.
/// Product output only. The scorer never branches on a label.
pub type Label = Cow<'static, str>;

/// One model concept and what it claims. `P` is a part, `M` a location with its label (C31).
/// Unclaimed children of the node become its element's plain code: its header (C15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind<P, M> {
    /// C1, a unit of code that runs when it's invoked. `mark` is its first token, labelled with
    /// the language's word for it ('lambda', 'arrow', 'fn'); it locates a function with no
    /// name (C31). `header` claims header parts written outside the function's own node, as its
    /// siblings; usually empty. R2 decides whether `body` is governed.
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
    /// Everything that earns nothing and opens no level: neutral constructs (C16), negation
    /// (C21), null-safe operators (C25), logical assignments (C24), jumps without a target (C26).
    /// `parts` claims children explicitly, only when their order of claiming matters.
    Neutral { parts: Vec<P> },
}

impl<P, M> Kind<P, M> {
    /// The same kind with each part it claims mapped by `part`, slot by slot. A call's
    /// candidates are references, not parts: they come back unmapped beside the kind, and the
    /// mapped call holds none.
    pub fn map_parts<Q>(self, mut part: impl FnMut(P) -> Q) -> (Kind<Q, M>, Vec<P>) {
        let mut all = |parts: Vec<P>| parts.into_iter().map(&mut part).collect::<Vec<Q>>();
        let mut candidates_held = vec![];
        let kind = match self {
            Kind::Function {
                mark,
                naming,
                header,
                body,
            } => Kind::Function {
                mark,
                naming,
                header: all(header),
                body: all(body),
            },
            Kind::Grouping { naming } => Kind::Grouping { naming },
            Kind::Conditional {
                keyword,
                then_branch,
                else_part,
            } => Kind::Conditional {
                keyword,
                then_branch: all(then_branch),
                else_part: else_part.map(
                    |ElsePart {
                         keyword,
                         is_block,
                         content,
                     }| ElsePart {
                        keyword,
                        is_block,
                        content: all(content),
                    },
                ),
            },
            Kind::Ternary {
                operator,
                then_branch,
                else_branch,
            } => Kind::Ternary {
                operator,
                then_branch: all(then_branch),
                else_branch: all(else_branch),
            },
            Kind::Switch { keyword, cases } => Kind::Switch {
                keyword,
                cases: all(cases),
            },
            Kind::Loop {
                keyword,
                body,
                else_clause,
            } => Kind::Loop {
                keyword,
                body: all(body),
                else_clause: else_clause.map(|ElseClause { keyword, branch }| ElseClause {
                    keyword,
                    branch: all(branch),
                }),
            },
            Kind::Try {
                catches,
                else_clause,
            } => Kind::Try {
                catches: catches
                    .into_iter()
                    .map(|Catch { keyword, body }| Catch {
                        keyword,
                        body: all(body),
                    })
                    .collect(),
                else_clause: else_clause.map(|ElseClause { keyword, branch }| ElseClause {
                    keyword,
                    branch: all(branch),
                }),
            },
            Kind::Logical { operators } => Kind::Logical { operators },
            Kind::Parentheses => Kind::Parentheses,
            Kind::Jump { keyword, target } => Kind::Jump { keyword, target },
            Kind::Call { mark, candidates } => {
                candidates_held = candidates;
                Kind::Call {
                    mark,
                    candidates: vec![],
                }
            }
            Kind::Neutral { parts } => Kind::Neutral { parts: all(parts) },
        };
        (kind, candidates_held)
    }
}

impl<P: Copy, M> Kind<P, M> {
    /// Every part this kind claims, slot by slot. A call's candidates are references, not
    /// parts, so they aren't among them.
    pub fn parts(&self) -> Vec<P> {
        let slots: Vec<&Vec<P>> = match self {
            Kind::Function {
                mark: _,
                naming: _,
                header,
                body,
            } => vec![header, body],
            Kind::Conditional {
                keyword: _,
                then_branch,
                else_part,
            } => std::iter::once(then_branch)
                .chain(else_part.as_ref().map(|part| &part.content))
                .collect(),
            Kind::Ternary {
                operator: _,
                then_branch,
                else_branch,
            } => vec![then_branch, else_branch],
            Kind::Switch {
                keyword: _,
                cases: parts,
            }
            | Kind::Neutral { parts } => vec![parts],
            Kind::Loop {
                keyword: _,
                body,
                else_clause,
            } => std::iter::once(body)
                .chain(else_clause.as_ref().map(|clause| &clause.branch))
                .collect(),
            Kind::Try {
                catches,
                else_clause,
            } => catches
                .iter()
                .map(|catch| &catch.body)
                .chain(else_clause.as_ref().map(|clause| &clause.branch))
                .collect(),
            Kind::Grouping { naming: _ }
            | Kind::Logical { operators: _ }
            | Kind::Parentheses
            | Kind::Jump {
                keyword: _,
                target: _,
            }
            | Kind::Call {
                mark: _,
                candidates: _,
            } => vec![],
        };
        slots.into_iter().flatten().copied().collect()
    }
}

/// C33: what's written that names a function or a grouping. Each fact is as written, looking
/// through parentheses, at the token where it's written. A language reports the facts its code
/// has; every one is optional. The scorer applies D21 and C31 to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming<M> {
    /// Its declared name: `function walk`, a method's name, `class Cart`.
    pub declared: Option<M>,
    /// The target it's the value of: a variable, constant, field, property or assignment target.
    pub bound: Option<M>,
    /// The call it's passed to directly, as one of that call's arguments.
    pub passed_to: Option<PassedTo<M>>,
}

impl<M> Default for Naming<M> {
    fn default() -> Self {
        Self {
            declared: None,
            bound: None,
            passed_to: None,
        }
    }
}

/// A call that a function or a grouping is an argument of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassedTo<M> {
    /// The callee, when it's a name or a chain of names (`it`, `app.get`, `React.memo`). For an
    /// object creation, the creation up to its arguments (`new Promise`). `None` for any other callee.
    pub callee: Option<M>,
    /// The text of the call's first argument, without its quotes, when it's a string literal.
    pub first_string: Option<String>,
    /// Its position among the call's arguments that are written as functions, from 0.
    pub position: u32,
    /// The target the call's result is the value of: `Button` in `const Button = memo(…)`.
    pub result_bound: Option<M>,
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
