//! The outline's vocabulary: what each element of a file's code is, which of its children it
//! claims for which role, and which functions it refers to. Generic over its parts, its
//! references and its locations, so the scorer reads it as `Kind<ElementId, FunctionId, Mark>`.
//! Every fact belongs to one element: nothing describes a file or a language as a whole.
//!
//! # Mapping a language
//!
//! A language adapter maps each construct of its code to one [`Kind`]. It says what the
//! construct is, never what it costs: chains, nesting, runs of operators, names, recursion and
//! every amount are the scorer's. The reasons behind each rule are in
//! `handbook/checks/code-complexity/design-notes.md`.
//!
//! - **Pick the kind by meaning, not by syntax.** Rust's `match` is a [`Switch`], an
//!   if-expression is a [`Conditional`], a comprehension's `for` is a [`Loop`], and a function
//!   that only gathers other functions is a [`Grouping`].
//! - **Claim only what a structure governs.** Every child an element doesn't claim is its
//!   plain code, at the element's own level. That's exactly where a structure's header belongs:
//!   its condition, its loop control, its subject, a function's parameters. A governed region
//!   left unclaimed scores with too little nesting, and a header claimed as governed scores with
//!   too much.
//! - **Anything that fits no kind is [`Neutral`].** It earns nothing and opens no level. Never
//!   map a construct to a kind it only looks like: a negation mapped as [`Kind::Parentheses`]
//!   merges runs, `??` mapped as [`Logical`] charges shorthand, and a type-level conditional
//!   mapped as [`Ternary`] charges code that never runs.
//! - **Report facts as written.** An else part's shape, a jump's target, a call's candidates and
//!   a function's naming facts are reported raw. The scorer turns them into else-ifs, costs,
//!   recursion and names.
//! - **List children in any order.** The scorer reads source order from positions, never from
//!   where an element sits among its siblings.

use std::borrow::Cow;

/// The language's own words for a construct: 'elif', 'match', 'for...of', 'closure', '&&'.
/// For display only: the scorer never branches on a label. It copies labels into the evidence,
/// joins an else's and an if's into one else-if label ('else if'), and quotes a call's first
/// string argument after its callee (`it 'renders'`).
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
    /// Parentheses that only group an expression. They claim nothing: the grouped expression is
    /// their one unclaimed child. A logical expression reads through parentheses that hold
    /// exactly one element, so `(a && b) && c` is one run.
    ///
    /// Only grouping counts: a call's argument list, a tuple and a cast are [`Neutral`]. So is
    /// a negation written `!(…)`: the parentheses under the `!` group, and the `!` itself is
    /// neutral. Mapping anything but grouping as parentheses would join the runs around it.
    Parentheses,
    Jump(Jump<M>),
    Call(Call<R, M>),
    Neutral(Neutral<P>),
}

/// Code that runs when it's invoked, not where it's written: a function, a method, a
/// constructor, a lambda, a closure, an anonymous or local function. Code that runs at
/// initialization or when polled, written as a block of statements, is a function too: a class's
/// static or instance initializer, JavaScript's class `static { }`, Rust's `async { }` and
/// `gen { }`.
///
/// The scorer decides how a function counts: one that no function encloses is scored on its
/// own, and any other is part of the function around it, its body one level deeper.
/// Groupings in between don't count. Being a function never earns anything.
///
/// Not a function:
/// - a function that plays a grouping's role, which is a [`Grouping`];
/// - a comprehension or generator expression, which runs where it's written: its `for` parts are
///   loops and its `if` parts conditionals (see [`Loop`]);
/// - a function type, such as TypeScript's `(x: number) => void`, which is type-level code and
///   [`Neutral`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function<P, M> {
    /// Its first token, labelled with the language's word for it ('function', 'lambda',
    /// 'arrow', 'fn', 'closure'). Decorators and annotations in front of it don't count as its
    /// first token. It locates a function nothing names, orders functions whose names are written
    /// at the same place, and labels the level a nested function's body opens.
    pub mark: M,
    pub naming: Naming<M>,
    /// Header code the function claims though the grammar writes it outside the function, such
    /// as decorators a grammar places before a method as its siblings. Usually empty: header code
    /// inside the function (its parameters, default values, attached decorators or annotations)
    /// stays unclaimed. Either way the header sits at the level around the function, and the
    /// calls written in it are made by the function.
    pub header: Vec<P>,
    /// What runs when the function is invoked: its block, or the expression of an
    /// expression-bodied lambda.
    pub body: Vec<P>,
}

/// Declarations held together under a name, doing nothing of their own when the program runs
/// them: a class, an interface, an enum, a record, a module, a namespace, an anonymous class's
/// body. Claims nothing: everything it holds is its plain code, at its own level.
///
/// The scorer treats a grouping exactly like [`Neutral`] code: never scored, no level, no
/// increment. Outside every function, each function directly in it is scored on its own, and
/// its own code, such as a field initializer, is charged to nobody. Inside a function, it's
/// part of that function's code. What a grouping adds is its name: outside every function, a
/// named grouping starts the reported name of each function in it (`Cart > total`).
///
/// # A function in a grouping's role
///
/// Map a function as a grouping when it stands in for one: it holds other functions, and its
/// own code only declares things and hands those functions over, by binding, registering or
/// returning them. Its own code is what isn't inside a function nested in it, and nothing there
/// may earn a structural increment, a declaration's value included:
/// `const mode = dark ? 'dark' : 'light'` makes it a function. A run of logical operators is
/// fine (`var ns = ns || {}`). A statement that does other work, like `setupServer();`, makes
/// it a function too, and so does holding no function at all.
///
/// - an outer JavaScript function used as a namespace or a faux class:
///   `function Widget(opts) { var s = opts || {}; this.show = function () { … }; }`;
/// - a Python decorator that only defines its inner function and returns it;
/// - a test suite that registers its tests and hooks:
///   `describe('cart', () => { beforeEach(…); it('adds', () => …) })`;
/// - a function that only registers route handlers (`app.get('/', home); app.post(…)`) or only
///   wires event handlers (`el.addEventListener('click', () => …)`).
///
/// Recognizing the role takes knowing what the language's code means, so it's each adapter's,
/// disqualifiers included. Some languages have no function in the role: Java declares every
/// grouping with a class, an interface, an enum, a record or a package, and writes suites and
/// handlers as classes of annotated methods. A function in the role is never a call's
/// candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grouping<M> {
    pub naming: Naming<M>,
}

/// Runs a branch only when a condition holds, with an optional else part: `if`, `unless`, an
/// if-expression, a preprocessor `#if` or `#ifdef`, a comprehension's `if` filter. The condition
/// stays unclaimed: it's the header, at the conditional's own level.
///
/// - An inverted test is a conditional whose condition is "the test fails": `unless`, Rust's
///   `let … else`, Swift's `guard … else`. For `let … else` and `guard … else`, the block after
///   `else` is the then-branch, and there's no else part.
/// - Arms that each carry their own condition, with no subject (Kotlin's `when { … }`, Go's
///   `switch { … }`), are a chain: each arm a conditional, each next arm the content of the
///   previous arm's else part, with no block around it, and the default arm the last else part.
/// - A comprehension's `if` filter holds, in its then-branch, every part written after it and
///   the produced element (see [`Loop`]).
///
/// Not a conditional: a ternary (`c ? a : b`, `a if c else b`), which is a [`Ternary`]; a
/// type-level conditional (TypeScript's `T extends U ? X : Y`), which is [`Neutral`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conditional<P, M> {
    /// The token it's located at: 'if', 'unless', '#if', or 'elif' for a conditional that a
    /// language writes as an else-if of its own.
    pub keyword: M,
    /// What runs when the condition holds.
    pub then_branch: Vec<P>,
    /// What's written after its `else`, as written. The scorer decides whether it's an else-if.
    pub else_part: Option<ElsePart<P, M>>,
}

/// A conditional expression that yields one of two values: `c ? a : b`, Python's
/// `a if c else b`. Its condition stays unclaimed, at the ternary's level, and each branch is
/// one level deeper. So a ternary in another one's branch pays one more level, and one in its
/// condition doesn't.
///
/// Not a ternary: an if-expression (`if c { a } else { b }`), which is a [`Conditional`];
/// Kotlin's `?:` and C#'s `??`, which are null-safe operators and [`Neutral`]; a type-level
/// conditional (TypeScript's `T extends U ? X : Y`), which is [`Neutral`] since types never run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ternary<P, M> {
    /// The token it's located at: '?', or Python's 'if'.
    pub operator: M,
    pub then_branch: Vec<P>,
    pub else_branch: Vec<P>,
}

/// Compares one subject to a set of cases: `switch`, `match`, `case … of`, `when (x)`. The
/// subject stays unclaimed, at the switch's level. Being a switch is decided by shape: a
/// constant subject is still a subject, so `switch (true) { case a > b: … }` is a switch.
///
/// Not a switch: arms that each carry their own condition, with no subject (Kotlin's
/// `when { … }`, Go's `switch { … }`). They're a chain of [`Conditional`]s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Switch<P, M> {
    /// The token it's located at: 'switch', 'match', 'when'.
    pub keyword: M,
    /// Everything but the subject, as one region one level deeper: case labels, patterns,
    /// guards, bodies and the default. A switch earns one increment however many cases it has.
    pub cases: Vec<P>,
}

/// Runs its body again and again: `for`, for-each, `while`, `do … while`, `until`, `repeat`,
/// Rust's `loop`. Its control stays unclaimed, at the loop's level: initializer, condition,
/// update, iterated collection and element binding, even a condition written after the body.
///
/// Each `for` part of a comprehension or generator expression is a loop too. Its iterable and
/// binding stay unclaimed, and its body holds every part written after it and the produced
/// element, wherever that's written. So `[x for row in rows for x in row if x > 0]` is a loop
/// over `rows`, whose body is a loop over `row`, whose body is a conditional on `x > 0`, whose
/// then-branch holds `x`.
///
/// Not a loop: a method that iterates, like `items.forEach(…)`. It's a [`Call`], and the
/// function passed to it is a [`Function`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loop<P, M> {
    /// The token it's located at: 'for', 'while', 'loop', and 'do' for a `do … while`.
    pub keyword: M,
    /// What runs on each pass.
    pub body: Vec<P>,
    /// Python's `for … else` and `while … else`: the branch that runs when the loop ends
    /// without `break`.
    pub else_clause: Option<ElseClause<P, M>>,
}

/// A `try` and its handlers: `try … catch`, Python's `try … except`, Ruby's `begin … rescue`.
/// The `try` itself earns nothing and opens no level: its protected block, its resources and
/// its `finally` stay unclaimed, plain code at its own level. Each catch clause is a structure.
///
/// Not a try: Rust's `?` operator, which is [`Neutral`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Try<P, M> {
    /// Its catch clauses. Each earns one increment however many types it catches: the `|` in
    /// `catch (A | B e)` is a type union, never a logical operator.
    pub catches: Vec<Catch<P, M>>,
    /// Python's `try … else`: the branch that runs when no exception was raised.
    pub else_clause: Option<ElseClause<P, M>>,
}

/// Binary logical operators joining boolean operands, one or more of them. Usually one per
/// operator, but a grammar that writes several operators in one flat node (Rust's `let` chains)
/// maps to one element that lists them all. The operands stay unclaimed. The operators may come
/// in any order: the scorer reads them by position, across nested logical elements and
/// parentheses, and charges each run of like connectives.
///
/// An operator is logical when it joins two boolean operands with a logical connective: `&&`,
/// `||`, `and`, `or`, exclusive-or, and the boolean `&` and `|` that evaluate both sides. A
/// pattern test holds or fails, so it's a boolean operand: in `if let Some(x) = a && x > 0`,
/// the `&&` is a conjunction. `&`, `|` and `^` are logical only when the code shows an operand
/// is boolean, through a comparison, a boolean literal or a logical operator for instance.
/// What shows it is each adapter's to settle. When the code doesn't show it, the operator is
/// [`Neutral`].
///
/// Never logical: negation (`!`, `not`), comparisons, bitwise operators on non-boolean operands,
/// null-safe operators (`??`, `?.`, Kotlin's `?:`), logical assignments (`||=`, `&&=`, `??=`)
/// and compound assignments (`&=`, `|=`). Each is [`Neutral`], which ends the expression there:
/// `a && !(b && c)` has two runs, one outside the negation and one inside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logical<M> {
    pub operators: Vec<Operator<M>>,
}

/// A jump that designates where it goes: `goto LABEL`, `break LABEL` and `continue LABEL` name a
/// label, and `break 2` or `continue 2` a number of levels. A `goto` that names a case (C#'s
/// `goto case 2`) names a label too. What it carries, such as a `break`'s value, stays
/// unclaimed.
///
/// Every other jump or early exit is [`Neutral`]: `return`, `throw`, a plain `break` or
/// `continue`, Go's `fallthrough`. A `return` that names a label (Kotlin's `return@forEach`) is
/// still a return, so it's neutral too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jump<M> {
    /// The token it's located at, labelled with what the evidence shows: 'continue OUT'.
    pub keyword: M,
    pub target: Target,
}

/// A point where this code makes a function run. Its callee and arguments stay unclaimed: plain
/// code at the call's level. Calls only matter for recursion.
///
/// Calls are call expressions, method calls, object creations (`new C(…)` runs a constructor)
/// and explicit constructor invocations (`this(…)`, `super(…)`). Any other construct is a call
/// only when the language's code shows the function runs right there.
///
/// Not a call: handing a function over. `kids.forEach(walk)`, `forEach(this::walk)`,
/// `.map(Self::walk)` and `addEventListener('click', onClick)` give the function to something
/// that may run it now, later or never. Where the adapter can't tell, it's [`Neutral`]: mapped
/// as a call, it would charge recursion that may not exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call<R, M> {
    /// The token it's located at, labelled with what the evidence shows: 'isOdd(…)'.
    pub mark: M,
    /// Every function of this file it may make run, as far as the code tells, never a choice
    /// among them. Empty when what it names isn't a function of the file (a local binding, a
    /// parameter, an import), several when the code can't tell them apart (overloads that only
    /// types tell apart). Each must be a [`Function`] element of the same outline, so a grouping
    /// never is one. The scorer links the call only when it has exactly one candidate, however
    /// many times it's listed.
    pub candidates: Vec<R>,
}

/// Everything that earns nothing and opens no level, and whatever an adapter doesn't map:
/// blocks, labels, plain statements and expressions, object literals, `synchronized`, `with`,
/// `using`, type-level code, negation, null-safe operators, logical and compound assignments,
/// jumps without a target, and code the parser couldn't make sense of, whose content still
/// scores.
///
/// Neutral code never changes a score, with two exceptions. Around the lone conditional of an
/// else part, it keeps that conditional from joining the chain as an else-if. Around an operand,
/// it ends the logical expression there: `a && (b && c)` is one run, and the same with
/// `(b && c)` inside neutral code is two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neutral<P> {
    /// Children it claims explicitly, which lets whoever builds the outline give a child to
    /// this element before a sibling of it can claim the child. The scorer reads them like
    /// `rest`: plain code at the element's own level.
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
            Kind::Switch(switch) => Kind::Switch(switch.mapped(part)),
            Kind::Loop(a_loop) => Kind::Loop(a_loop.mapped(part)),
            Kind::Try(a_try) => Kind::Try(a_try.mapped(part)),
            Kind::Logical(logical) => Kind::Logical(logical),
            Kind::Parentheses => Kind::Parentheses,
            Kind::Jump(jump) => Kind::Jump(jump),
            Kind::Call(call) => Kind::Call(call),
            Kind::Neutral(neutral) => Kind::Neutral(neutral.mapped(part)),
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

impl<P, M> Switch<P, M> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Switch<Q, M> {
        Switch {
            cases: map_all(self.cases, part),
            keyword: self.keyword,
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
}

impl<P> Neutral<P> {
    fn mapped<Q>(self, part: &mut impl FnMut(P) -> Q) -> Neutral<Q> {
        Neutral {
            parts: map_all(self.parts, part),
        }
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

/// What's written that names a function or a grouping, each at the token where it's written and
/// labelled as written, looking through parentheses. Report every fact the code has, raw, and
/// leave the rest `None`: never pick between them or compose a name. The scorer picks the name
/// and the location from them, the same way for every language.
///
/// - `const walk = (n) => …`: bound `walk`.
/// - `res.send = function send(body) { … }`: bound `res.send`, declared `send`.
/// - `const Button = React.memo(() => …)`: not bound, since the call's result is. Passed to
///   `React.memo` at position 0, with the result bound to `Button`.
/// - `it('renders', () => …)`: passed to `it`, first string `renders`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming<M> {
    /// Its declared name: `function walk`, a method's name, `fn walk`, `class Cart`, `mod tests`.
    pub declared: Option<M>,
    /// The target it's the value of, as written: a variable, constant, field, property or
    /// assignment target. Only when it's the value itself, not an argument of a call that is.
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
    /// The callee, when it's a name or a chain of names joined by `.` or `::` (`it`, `app.get`,
    /// `React.memo`). For an object creation, the creation up to its arguments (`new Promise`).
    /// `None` for any other callee, such as `describe.each(table)` or a function expression.
    pub callee: Option<M>,
    /// The text of the call's first argument, without its quotes, when it's a string literal:
    /// `renders` in `it('renders', () => …)`. `None` for a template literal or anything else.
    pub first_string: Option<String>,
    /// Its index among the call's arguments that are written as functions, from 0: in
    /// `React.memo((p) => …, (a, b) => …)` the first arrow is 0 and the second 1. Only the
    /// function at 0 is named after the target the call's result is bound to.
    pub position: u32,
    /// The target the call's result is the value of: `Button` in `const Button = memo(…)`,
    /// `BY_AGE` in `static final Comparator<User> BY_AGE = Comparator.comparing(u -> …)`.
    pub result_bound: Option<M>,
}

/// A conditional's else part, as written. The scorer decides what it is: when it isn't a block
/// and holds exactly one element, a [`Conditional`], that conditional joins the chain as an
/// else-if. Otherwise it's the chain's else clause, and anything in it nests inside it.
///
/// - `else if (b) …`: keyword `else`, not a block, the `if` as its content.
/// - Python's `elif b:`, and `elsif`, `ELSIF` or `#elif`: no keyword, not a block, the
///   conditional spelled `elif` as its content.
/// - `else { if (b) … }`: a block, so the `if` stays nested in the else.
/// - Python's `else:` holding only an `if`: a block too, since Python requires the indented
///   suite. Python writes the flat form as `elif`.
/// - COBOL's `ELSE IF`, or Ruby's `else` holding only an `if … end`: not a block, since the else
///   has no delimiters of its own, so an else-if.
/// - An `else` holding a label or a `try` around a lone `if`: its one element isn't a
///   conditional, so the `if` stays nested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElsePart<P, M> {
    /// The else part's own keyword. `None` when it has none, as when one keyword spells
    /// the else and the if together (e.g. `elif`). An else-if is labelled with this keyword and
    /// the conditional's ('else if'), or the conditional's alone. An else clause with no keyword
    /// is located at the keyword of the clause it closes.
    pub keyword: Option<M>,
    /// Whether delimiters the source writes enclose what it holds: braces, `begin … end`, an
    /// indented suite the language requires. It's true whether `content` is the block element
    /// itself or what the block holds.
    pub is_block: bool,
    /// What it holds: the block element, or one element per statement it holds, so a lone
    /// conditional can be told apart.
    pub content: Vec<P>,
}

/// A keyword and the code it governs: a catch clause, or the else of a loop or a `try`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch<P, M> {
    /// The token it's located at: 'catch', 'except', 'rescue', 'else'.
    pub keyword: M,
    /// What it governs, one level deeper than the clause.
    pub body: Vec<P>,
}

/// The else of a loop or a `try`. Always an else clause, never an else-if, even when it holds a
/// lone conditional. It stands beside its loop or `try`, at the same level, so its branch is one
/// level deeper than the loop, not two.
pub type ElseClause<P, M> = Branch<P, M>;

/// One catch clause of a `try`, at the `try`'s level. Its caught types, binding and filter stay
/// unclaimed: they're the `try`'s plain code, so they sit at that same level.
pub type Catch<P, M> = Branch<P, M>;

/// A binary logical operator, located and labelled by its token as written: '&&', 'and', '&'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operator<M> {
    pub mark: M,
    pub connective: Connective,
}

/// What a logical operator means, whatever its spelling: `&&`, `and` and a boolean `&` are all
/// conjunctions, and `||`, `or` and a boolean `|` all disjunctions. Operators with the same
/// connective share a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connective {
    Conjunction,
    Disjunction,
    ExclusiveOr,
}

/// Where a jump goes, as written. The scorer decides which cost, so `Levels(1)` is a valid
/// answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The statement a label names: `continue OUT`.
    Named(String),
    /// A number of levels out: `break 2`.
    Levels(u32),
}
