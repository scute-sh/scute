//! The outline's vocabulary: what each element of a file's code is, and which of its children
//! it claims for which role. Generic over its parts and its locations, so the scorer reads it
//! as `Kind<ElementId, Mark>`. Every fact belongs to one element: nothing describes a file or a
//! language as a whole.

use std::borrow::Cow;

/// The language's own words for a construct: 'elif', 'match', 'for...of', 'closure', '&&'.
/// For display only: the scorer never branches on a label.
pub type Label = Cow<'static, str>;

/// What an element is, and the children it claims for each of its roles. `P` is a part, `M` a
/// location with its label. Every child an element doesn't claim is its plain code, at the
/// element's own level: a structure's header (its condition, control or subject), a function's
/// parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind<P, M> {
    /// Code that runs when it's invoked, not where it's written: a function, a method, a
    /// lambda, a closure, an initializer or deferred block. `mark` is its first token, labelled
    /// with the language's word for it ('lambda', 'arrow', 'fn'), which locates a function with
    /// no name. `header` claims header parts written outside the function's own node, such as
    /// decorators written before it; usually empty.
    Function {
        mark: M,
        naming: Naming<M>,
        header: Vec<P>,
        body: Vec<P>,
    },
    /// Declarations held together under a name, doing nothing of their own when the program
    /// runs them: a class, a module, a namespace, or a function that only stands in for one.
    /// Claims nothing: everything it holds is its plain code, at its own level.
    Grouping { naming: Naming<M> },
    /// Runs a branch only when its condition holds, with an optional else part.
    Conditional {
        keyword: M,
        then_branch: Vec<P>,
        else_part: Option<ElsePart<P, M>>,
    },
    /// A conditional expression yielding one of two values, located at its operator.
    Ternary {
        operator: M,
        then_branch: Vec<P>,
        else_branch: Vec<P>,
    },
    /// Compares one subject to a set of cases. A construct without a subject, where each arm
    /// has its own condition, is a chain of conditionals instead.
    Switch { keyword: M, cases: Vec<P> },
    /// A loop, with the else some languages give it.
    Loop {
        keyword: M,
        body: Vec<P>,
        else_clause: Option<ElseClause<P, M>>,
    },
    /// A `try` with its catch clauses. The protected block, resources and `finally` stay
    /// unclaimed: plain code.
    Try {
        catches: Vec<Catch<P, M>>,
        else_clause: Option<ElseClause<P, M>>,
    },
    /// One or more binary logical operators; their operands stay unclaimed. The operators come
    /// in any order: the scorer reads them by position.
    Logical { operators: Vec<Operator<M>> },
    /// Parentheses that only group. Their inner expression stays unclaimed.
    Parentheses,
    /// A jump that names a label or a number of levels. A jump that names neither, such as a
    /// `return` or a plain `break`, is `Neutral`.
    Jump { keyword: M, target: Target },
    /// A point where code makes a function run. `candidates` are the functions of the file it
    /// may make run: references to functions, not parts it holds. Empty when the language finds
    /// none, several when it can't tell them apart.
    Call { mark: M, candidates: Vec<P> },
    /// Everything that earns nothing and opens no level: blocks, plain statements, negation,
    /// null-safe operators, logical assignments, jumps without a target. `parts` claims
    /// children explicitly, only when the order they're claimed in matters.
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

/// What's written that names a function or a grouping, each at the token where it's written,
/// looking through parentheses. A language reports the facts its code has; each is optional.
/// The scorer picks the name and the location from them.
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

/// A conditional's else part, as written. The scorer decides whether it continues the chain
/// as an else-if or closes it as an else clause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElsePart<P, M> {
    /// The else part's own keyword. `None` when it has none, as when one keyword spells
    /// the else and the if together (e.g. `elif`).
    pub keyword: Option<M>,
    /// Whether delimiters the source writes enclose what it holds: braces, `begin … end`, an
    /// indented suite the language requires. A lone conditional in a block stays nested.
    pub is_block: bool,
    /// One element per item the else part holds, so a lone conditional can be told apart.
    pub content: Vec<P>,
}

/// The else of a loop or a `try`. Always an else clause, never an else-if.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElseClause<P, M> {
    pub keyword: M,
    pub branch: Vec<P>,
}

/// One catch clause of a `try`. Its caught types, binding and filter stay unclaimed: they're
/// the `try`'s plain code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catch<P, M> {
    pub keyword: M,
    pub body: Vec<P>,
}

/// A binary logical operator, located and labelled by its token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operator<M> {
    pub mark: M,
    pub connective: Connective,
}

/// What a logical operator means, whatever its spelling: `&&`, `and` and a boolean `&` are all
/// conjunctions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connective {
    Conjunction,
    Disjunction,
    ExclusiveOr,
}

/// Where a jump goes: a label, or a number of levels. The scorer decides which cost, so
/// `Levels(1)` is a valid answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Label(String),
    Levels(u32),
}
