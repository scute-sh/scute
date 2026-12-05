//! The outline's vocabulary: what each element of a file's code is, which of its children it
//! claims for which role, and which functions it refers to. Generic over its parts, its
//! references and its locations, so the scorer reads it as `Kind<ElementId, FunctionId, Mark>`.
//! Every fact belongs to one element: nothing describes a file or a language as a whole.

use std::borrow::Cow;

/// The language's own words for a construct: 'elif', 'match', 'for...of', 'closure', '&&'.
/// For display only: the scorer never branches on a label.
pub type Label = Cow<'static, str>;

/// What an element is. `P` is a part it holds, `R` a reference to a function it doesn't hold,
/// `M` a location with its label. Every child an element doesn't claim is its plain code, at
/// the element's own level: a structure's header (its condition, control or subject), a
/// function's parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind<P, R, M> {
    Function(Function<P, M>),
    Grouping(Grouping<M>),
    Conditional(Conditional<P, M>),
    Ternary(Ternary<P, M>),
    Switch(Switch<P, M>),
    Loop(Loop<P, M>),
    Try(Try<P, M>),
    Logical(Logical<M>),
    /// Parentheses that only group. Their inner expression stays unclaimed.
    Parentheses,
    Jump(Jump<M>),
    Call(Call<R, M>),
    Neutral(Neutral<P>),
}

/// Code that runs when it's invoked, not where it's written: a function, a method, a lambda,
/// a closure, an initializer or deferred block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function<P, M> {
    /// Its first token, labelled with the language's word for it ('lambda', 'arrow', 'fn'). It
    /// locates a function with no name.
    pub mark: M,
    pub naming: Naming<M>,
    /// Header parts written outside the function's own node, such as decorators written before
    /// it. Usually empty.
    pub header: Vec<P>,
    pub body: Vec<P>,
}

/// Declarations held together under a name, doing nothing of their own when the program runs
/// them: a class, a module, a namespace, or a function that only stands in for one. Claims
/// nothing: everything it holds is its plain code, at its own level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grouping<M> {
    pub naming: Naming<M>,
}

/// Runs a branch only when its condition holds, with an optional else part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conditional<P, M> {
    pub keyword: M,
    pub then_branch: Vec<P>,
    pub else_part: Option<ElsePart<P, M>>,
}

/// A conditional expression yielding one of two values, located at its operator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ternary<P, M> {
    pub operator: M,
    pub then_branch: Vec<P>,
    pub else_branch: Vec<P>,
}

/// Compares one subject to a set of cases. A construct without a subject, where each arm has
/// its own condition, is a chain of conditionals instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Switch<P, M> {
    pub keyword: M,
    pub cases: Vec<P>,
}

/// A loop, with the else some languages give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loop<P, M> {
    pub keyword: M,
    pub body: Vec<P>,
    pub else_clause: Option<ElseClause<P, M>>,
}

/// A `try` with its catch clauses. The protected block, resources and `finally` stay
/// unclaimed: plain code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Try<P, M> {
    pub catches: Vec<Catch<P, M>>,
    pub else_clause: Option<ElseClause<P, M>>,
}

/// One or more binary logical operators; their operands stay unclaimed. The operators come in
/// any order: the scorer reads them by position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logical<M> {
    pub operators: Vec<Operator<M>>,
}

/// A jump that names a label or a number of levels. A jump that names neither, such as a
/// `return` or a plain `break`, is `Neutral`. What it carries, such as a `break`'s value, stays
/// unclaimed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jump<M> {
    pub keyword: M,
    pub target: Target,
}

/// A point where code makes a function run. Its callee and arguments stay unclaimed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call<R, M> {
    pub mark: M,
    /// The functions of the file it may make run: empty when the language finds none, several
    /// when it can't tell them apart.
    pub candidates: Vec<R>,
}

/// Everything that earns nothing and opens no level: blocks, plain statements, negation,
/// null-safe operators, logical assignments, jumps without a target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neutral<P> {
    /// Children claimed explicitly, only when the order they're claimed in matters.
    pub parts: Vec<P>,
}

impl<P, R, M> Kind<P, R, M> {
    /// The same kind with each part it holds mapped by `part`, slot by slot. References stay as
    /// they are: `map_references` maps them.
    pub fn map_parts<Q>(self, mut part: impl FnMut(P) -> Q) -> Kind<Q, R, M> {
        let part = &mut part;
        match self {
            Kind::Function(function) => Kind::Function(function.mapped(part)),
            Kind::Grouping(grouping) => Kind::Grouping(grouping),
            Kind::Conditional(conditional) => Kind::Conditional(conditional.mapped(part)),
            Kind::Ternary(ternary) => Kind::Ternary(ternary.mapped(part)),
            Kind::Switch(Switch { keyword, cases }) => Kind::Switch(Switch {
                keyword,
                cases: map_all(cases, part),
            }),
            Kind::Loop(a_loop) => Kind::Loop(a_loop.mapped(part)),
            Kind::Try(a_try) => Kind::Try(a_try.mapped(part)),
            Kind::Logical(logical) => Kind::Logical(logical),
            Kind::Parentheses => Kind::Parentheses,
            Kind::Jump(jump) => Kind::Jump(jump),
            Kind::Call(call) => Kind::Call(call),
            Kind::Neutral(Neutral { parts }) => Kind::Neutral(Neutral {
                parts: map_all(parts, part),
            }),
        }
    }

    /// The same kind with each function it refers to mapped by `reference`.
    pub fn map_references<S>(self, reference: impl FnMut(R) -> S) -> Kind<P, S, M> {
        match self {
            Kind::Call(Call { mark, candidates }) => Kind::Call(Call {
                mark,
                candidates: candidates.into_iter().map(reference).collect(),
            }),
            Kind::Function(function) => Kind::Function(function),
            Kind::Grouping(grouping) => Kind::Grouping(grouping),
            Kind::Conditional(conditional) => Kind::Conditional(conditional),
            Kind::Ternary(ternary) => Kind::Ternary(ternary),
            Kind::Switch(switch) => Kind::Switch(switch),
            Kind::Loop(a_loop) => Kind::Loop(a_loop),
            Kind::Try(a_try) => Kind::Try(a_try),
            Kind::Logical(logical) => Kind::Logical(logical),
            Kind::Parentheses => Kind::Parentheses,
            Kind::Jump(jump) => Kind::Jump(jump),
            Kind::Neutral(neutral) => Kind::Neutral(neutral),
        }
    }

    /// Every slot of parts this kind claims, in order.
    pub fn slots(&self) -> Vec<&[P]> {
        match self {
            Kind::Function(function) => function.claimed(),
            Kind::Conditional(conditional) => conditional.claimed(),
            Kind::Ternary(Ternary {
                operator: _,
                then_branch,
                else_branch,
            }) => vec![then_branch, else_branch],
            Kind::Switch(Switch { keyword: _, cases }) => vec![cases],
            Kind::Loop(Loop {
                keyword: _,
                body,
                else_clause,
            }) => std::iter::once(body.as_slice())
                .chain(
                    else_clause
                        .iter()
                        .map(|Branch { keyword: _, body }| body.as_slice()),
                )
                .collect(),
            Kind::Try(a_try) => a_try.claimed(),
            Kind::Neutral(Neutral { parts }) => vec![parts],
            Kind::Grouping(_)
            | Kind::Logical(_)
            | Kind::Parentheses
            | Kind::Jump(_)
            | Kind::Call(_) => vec![],
        }
    }
}

fn map_all<P, Q>(parts: Vec<P>, part: &mut impl FnMut(P) -> Q) -> Vec<Q> {
    parts.into_iter().map(part).collect()
}

impl<P, M> Function<P, M> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Function<Q, M> {
        Function {
            header: map_all(self.header, part),
            body: map_all(self.body, part),
            mark: self.mark,
            naming: self.naming,
        }
    }

    fn claimed(&self) -> Vec<&[P]> {
        let Function {
            mark: _,
            naming: _,
            header,
            body,
        } = self;
        vec![header, body]
    }
}

impl<P, M> Conditional<P, M> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Conditional<Q, M> {
        Conditional {
            then_branch: map_all(self.then_branch, part),
            else_part: self.else_part.map(|else_part| ElsePart {
                content: map_all(else_part.content, part),
                keyword: else_part.keyword,
                is_block: else_part.is_block,
            }),
            keyword: self.keyword,
        }
    }

    fn claimed(&self) -> Vec<&[P]> {
        let Conditional {
            keyword: _,
            then_branch,
            else_part,
        } = self;
        let content = else_part
            .as_ref()
            .map(|ElsePart { content, .. }| content.as_slice());
        std::iter::once(then_branch.as_slice())
            .chain(content)
            .collect()
    }
}

impl<P, M> Ternary<P, M> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Ternary<Q, M> {
        Ternary {
            then_branch: map_all(self.then_branch, part),
            else_branch: map_all(self.else_branch, part),
            operator: self.operator,
        }
    }
}

impl<P, M> Loop<P, M> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Loop<Q, M> {
        Loop {
            body: map_all(self.body, part),
            else_clause: self.else_clause.map(|clause| clause.mapped(part)),
            keyword: self.keyword,
        }
    }
}

impl<P, M> Try<P, M> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Try<Q, M> {
        Try {
            catches: self
                .catches
                .into_iter()
                .map(|catch| catch.mapped(part))
                .collect(),
            else_clause: self.else_clause.map(|clause| clause.mapped(part)),
        }
    }

    fn claimed(&self) -> Vec<&[P]> {
        let Try {
            catches,
            else_clause,
        } = self;
        catches
            .iter()
            .chain(else_clause)
            .map(|Branch { keyword: _, body }| body.as_slice())
            .collect()
    }
}

impl<P, M> Branch<P, M> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Branch<Q, M> {
        Branch {
            body: map_all(self.body, part),
            keyword: self.keyword,
        }
    }
}

impl<P: Copy, R, M> Kind<P, R, M> {
    /// Every part this kind claims, slot by slot.
    pub fn parts(&self) -> Vec<P> {
        self.slots().into_iter().flatten().copied().collect()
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

/// A keyword and the code it governs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch<P, M> {
    pub keyword: M,
    pub body: Vec<P>,
}

/// The else of a loop or a `try`. Always an else clause, never an else-if.
pub type ElseClause<P, M> = Branch<P, M>;

/// One catch clause of a `try`. Its caught types, binding and filter stay unclaimed: they're
/// the `try`'s plain code.
pub type Catch<P, M> = Branch<P, M>;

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
