# Code Complexity — Design Notes

## The problem

Scute scores how hard each function is to read with Cognitive Complexity, from G. Ann
Campbell's white paper _Cognitive Complexity: a new way of measuring understandability_
(SonarSource, version 1.7). The spec says the metric applies equally to every language, but
every language spells the same ideas its own way: `elif` and `else if`, `match` and `switch`,
a test suite written as a class or as a `describe` callback. And the spec is written from
examples, so it leaves parts open and contradicts itself in a few places.

If each language scored its own code, each would carry its own copy of the rules, and the
copies would drift. The same logic would score differently in Java and in TypeScript, and
nobody could tell a deliberate difference from an accident.

What we want: one score means one thing in every language, and a reader can predict it from
the code in front of them.

## The model: an outline and a language-free scorer

Scoring is split in two halves that meet at one data structure, the outline.

```
syntax tree ──► adapter (one per language) ──► outline ──► scorer (shared) ──► scores and evidence
```

- An **adapter** reads one language's code and says what each piece of it is: a function, a
  conditional, a loop, a logical operator, a call. Everything it knows about its language,
  syntax and idioms alike, ends up as the kinds and facts of outline elements
  ([`kind.rs`](../../../crates/scute-core/src/code_complexity/cognitive/kind.rs),
  [`outline.rs`](../../../crates/scute-core/src/code_complexity/cognitive/outline.rs)).
- The **scorer** turns an outline into a score per function, with one evidence entry per
  increment ([`score/`](../../../crates/scute-core/src/code_complexity/cognitive/score/)).
  Every rule lives there and nowhere else, and it never learns which language wrote the
  outline.

The scoring rules are explained in plain words in the
[module docs](../../../crates/scute-core/src/code_complexity/cognitive/mod.rs). These notes
cover the contract between the two halves, and why the rules are what they are where the spec
leaves room.

Why split it this way:

- **One set of rules.** An adapter can't score differently, because it never applies a rule.
  It reports facts, one element at a time, and nothing it reports describes a whole file or
  tells the scorer which rules to apply.
- **The scorer is tested without a language.** Its tests build outlines by hand, so the
  spec's own examples are scorer tests, and property tests can wrap and reorder code in ways
  no grammar would.
- **Adding a language adds an adapter.** Nothing under `cognitive/` changes, whatever the
  language's constructs are. `crates/scute-core/tests/cognitive_scorer.rs` keeps it that way:
  it fails when anything under `cognitive/`, tests included, names tree-sitter or reaches into
  the crate outside the module.

## What an adapter decides

An adapter says what its code _is_, never what it _costs_. It decides:

- which kind each construct is. Anything it doesn't map is neutral, which costs nothing.
- which regions a structure governs: the slots its kind claims. Whatever it doesn't claim is
  the structure's header and sits at the structure's own level, like a condition, a loop's
  control, a switch's subject or a function's parameters.
- whether an else part is written as a block.
- which binary operators are logical, and their connective.
- whether a jump names a label or a number of levels.
- which constructs are calls, and which functions of the file each one may make run.
- which of its functions play a grouping's role.
- what's written that names each function and grouping.
- every word in the report: each mark carries the language's own spelling (`elif`,
  `for...of`, `closure`).

It never decides which conditionals form a chain and which elses are else-ifs, which functions
are scored and which open a level, what a grouping costs, how deep anything nests, where a run
of operators starts and stops, which candidate a call links to, which functions are recursive,
how much an increment adds or which function owns it, or how a function's name and location
are composed. The scorer decides all of these, once, the same way for every language.

## Calls

A call is a point where this code makes that function run. Calls only matter for recursion.

- **What's a call.** Call expressions, method calls, object creations (they run a
  constructor) and explicit constructor invocations (`this(…)`, `super(…)`). Any other
  construct is a call only when the language's code shows that the function runs right there.
- **Handing a function over isn't calling it.** `kids.forEach(walk)`, `forEach(this::walk)`
  and `addEventListener('click', onClick)` give a function to something else, which may run
  it now, later or never. The same form is a recursive traversal in one codebase and a
  listener stored for later in another. Where the adapter can't tell, it's not a call, since
  counting it would charge recursion that may not exist.
- **Candidates.** A call carries every function of the same file it may make run, as far as
  the code tells. Never a choice among them: overloads that only types tell apart are all
  candidates. A name that resolves to a local binding, a parameter or an import has none. A
  grouping is never a candidate, even when its language writes it as a function.
- **Links.** The scorer links a call only when it has exactly one candidate (listed once or
  more). An ambiguous call links nothing, like a call with none. Whether an ambiguous call
  links is a rule of the call graph, so it lives in the scorer, once. Guessing would make
  recursion depend on how each adapter guesses.

## Groupings

A grouping holds declarations together under a name and does nothing of its own when the
program runs it: a class, an interface, an enum, a module, a namespace. It's never scored and
opens no level. The scorer treats it exactly like neutral code, except for its name: outside
every function, a named grouping starts the reported name of each function in it.

**A function can play a grouping's role.** It does when it holds other functions, and its own
code only declares things and hands those functions over (binding, registering or returning
them), with no logic of its own. Logic is anything that earns a structural increment (a
conditional, a ternary, a switch, a loop, a catch), a declaration's value included:
`const mode = dark ? 'dark' : 'light'` is logic. A run of logical operators isn't
(`var ns = ns || {}`), because the spec's test only names structural increments. A statement
that does other work, like `setupServer();`, disqualifies it too. A function that holds no
function is never in the role: it has nothing to stand in for. The adapter maps a function in
the role as a grouping, never as a function. That covers:

- Appendix A's stand-ins: an outer JavaScript function used as a namespace or a faux class,
  and a Python decorator that holds its inner function and returns it.
- test suites that register their tests and hooks:
  `describe('cart', () => { beforeEach(…); it('adds', () => …) })`.
- route tables: `function routes(app) { app.get('/', home); app.post('/cart', (req, res) => …) }`.
- event wiring: `function wire(el) { el.addEventListener('click', () => …) }`.

Why suites and route tables too: a suite is a grouping in meaning. Its tests are read one at a
time, and the suite does nothing but name and hold them, just like a class of test methods in
a language that writes suites as classes. Scored as one function, a suite would charge every
test's nesting to a unit nobody reads as one. Appendix A asks for new exceptions to come
slowly, and this isn't one: it's the treatment classes and Appendix A's stand-ins already
share. The no-logic condition keeps it from ever hiding a structural increment.

Recognizing the role takes knowledge of the language ("only declarations" depends on what a
declaration is), so it's the adapter's. What a grouping costs doesn't, so it's the scorer's.
Java declares every grouping with a class, an interface, an enum, a record or a package, and
writes suites and handlers as classes of annotated methods, so no Java method or lambda plays
the role.

A grouping inside a function is part of that function: its code counts there, the functions
in it are nested functions that each open a level, and the grouping adds no level of its own.
So a class declared in a method counts in that method, its methods one level deeper, just like
a lambda.

## Names

A report needs a name for every scored function, and many are anonymous. The adapter reports
what's written around each function and grouping, raw: its declared name, the target it's
bound to, and the call it's passed to directly (that call's callee, its first string argument,
the function's index among the call's function arguments, and the target the call's result is
bound to). It never composes a name.

The scorer composes names once, for every language, in the order the module docs list. Why
that order:

- A bound name comes first, because it's how the rest of the code refers to the function:
  `res.send = function send() {…}` is called as `res.send`, and
  `const Button = React.memo(() => …)` is used as `Button`, whatever wraps it.
- In a wrapping call, the first function argument is the one being wrapped and later ones are
  helpers to it (`React.memo(component, areEqual)`), so only the first takes the name the
  call's result is bound to.
- Nothing is evaluated: no template literal, no argument past the first, no rule per framework
  or per language. Every part of a name is written at the function, so a reader can predict it
  without knowing the framework.

Named groupings prefix the names of the scored functions in them, so a faux method and a
method of a class read alike: `Widget > this.show`, `Cart > total`.

## Readings of the spec

These settle the parts the spec leaves open or contradicts. Two principles pick between
readings: where the spec's text and a vendor tool disagree, Scute follows the text, since
matching a tool's numbers isn't a goal; and between readings, Scute picks the one that treats
languages alike.

### Increment for nested flow-break structures

- **Appendix B decides what nests.** The prose gives a nesting increment to any structure
  with a structural or hybrid increment, which would charge else and else-if for depth and
  deny nested functions a level. Appendix B's lists say the opposite, and the published
  examples only add up with them: every annotated else is a flat +1, and lambdas add a level.
  So else-if and else open a level but pay nothing for depth, and a nested function opens a
  level without earning an increment of its own, a role none of the spec's four types covers.
- **A structure's header sits at its own level.** The spec never says whether a condition, a
  loop's control, a switch's subject or a catch's parameters sit inside the structure. They
  don't: the header decides the structure, and only what it governs runs under its control. A
  `do … while` condition is a header even though it comes after the body. A function's
  parameters and decorators sit at the level around it. A switch's case labels, patterns and
  guards are part of its cases. No published total depends on this.
- **One nesting entry per structure.** "Each increment adds one" and "one for each level of
  nesting" pull apart. A structure's nesting entry adds its depth and names every level it
  counts. The amounts are the same as one entry per level, and the evidence reads one line
  per structure.
- **Chained ternaries nest strictly.** `a ? x : b ? y : z` is 1 + 2. The spec gives
  ternaries a nesting increment and no chain form, so flattening them would be a new
  exception.
- **Functions are the only owners.** The spec never says who owns code outside methods.
  Nobody does: a ternary in a field initializer or a module-level `if` earns nothing, and
  class and file figures are sums of function scores. A top-level function is one no function
  encloses, whatever groupings are around it, so a lambda in a field initializer is scored on
  its own and a method of a class declared inside a function is nested in that function.
- **`#if DEBUG` is a deliberate divergence.** The spec's annotations on its `#if DEBUG`
  example contradict each other: they say the method's nesting is still 0, then charge an `if`
  inside its lambda at nesting 2, for a total of 4. Scute scores it 2. The `#if` is outside
  every function, so it neither nests the method's code nor charges it. Levels are counted
  from the function inward, so a function's score depends only on its own code. Charging the
  `#if` would also charge it again to every other function inside it.
- **Code that runs at initialization or when polled is a function.** Static and instance
  initializer blocks, JavaScript's class `static { }` and Rust's `async { }` and `gen { }`
  blocks hold statements a reader takes as one unit, the way they read a function body. As
  neutral code, an initializer in a file-level class would be charged to nobody and its logic
  would vanish.

### Ignore shorthand

- **Null-safe covers both kinds.** The spec says "null-coalescing operators" and shows
  `a?.myObj`, which is null-conditional access. Both are shorthand: `??`, `?.`, `?[]`,
  Kotlin's `?:`. The defaulting idiom `options || (options = {})` still costs +1, as the
  spec's own `save` example shows: `||` is always logical.
- **Logical assignments are shorthand.** `a ||= b`, `a &&= b` and `a ??= b` condense "if not
  set, set it" into one operator, exactly like `??=`. Compound boolean assignments
  (`ok &= check()`) are assignments, not logical operators, so they earn nothing either way.
- **Comprehensions aren't shorthand.** A comprehension is a loop with a filter, and the spec
  lists `for` without exception. Its `for` parts score as loops and its `if` parts as
  conditionals, so it scores the same as the loops written out.

### Increment for breaks in the linear flow

- **An else-if is decided by shape.** The spec defines it by spelling, and gives COBOL two
  different tests. An `if` that's the only thing in an else part with no block around it joins
  the chain as an else-if. One rule covers `else if`, `elif`, `elsif`, `#elif` and COBOL's
  `ELSE IF`, and COBOL needs no exception. An indented suite that a language requires is a
  block, so Python's `else:` holding only an `if` is an else with a nested `if`, just as
  `else { if … }` is in Java: Python has `elif` for the flat form. Anything around the lone
  `if`, a label or a `try`, breaks the shape the same way. The spec labels COBOL's merged `IF`s
  as structural; Scute calls them hybrid, like every else-if. The amounts are the same.
- **Every `else` is an else.** Appendix B lists `else` without context. Python's `for … else`,
  `while … else` and `try … else` earn a hybrid +1 and open a level, since the reader has to
  work out when that branch runs. The clause stands beside its loop or `try`, so its branch is
  one level deeper than the loop, not two.
- **An inverted test is a conditional.** `unless`, Rust's `let … else` and Swift's
  `guard … else` run a branch when a test fails, so "the test fails" is the condition.
- **Preprocessor conditionals are conditionals.** `#if` and `#ifdef` score like `if`, and
  `#elif` like `else if`. Outside every function they earn nothing, like any code there.
- **`try`, `finally` and the like are neutral.** "Ignored altogether" means no increment and
  no level, so a catch clause sits at its `try`'s level. `synchronized` is neutral too, which
  the spec's `addVersion` total needs, and so are `with` and `using`.
- **Type-level code is neutral.** TypeScript's conditional, mapped and template literal types
  read like ternaries and loops, but types never run. It matters because a conditional type in
  a return type sits in the function's header and would otherwise score.

#### Catches

- **A multi-catch is one catch.** The `|` in `catch (A | B e)` is a type union, not a logical
  operator: a catch adds one however many types it catches.

#### Switches

- **A switch needs a subject.** The spec justifies the switch's single increment by "a single
  variable" compared to a set of values. A construct whose arms each carry their own condition
  (Kotlin's `when { … }`, Go's `switch { … }`) is an if-else chain in disguise, so it scores as
  one. A constant subject is still a subject: `switch (true) { case a > b: … }` is a switch.
  Shape decides, since judging values would differ by language.

#### Sequences of logical operators

- **Runs are read in source order.** The spec cuts "each new sequence of like operators" and
  never mentions precedence. Its own example counts one +1 per run in source order, so
  `a || b && c || d` is +3, and parentheses that only group don't break a run.
- **A negated group is one operand.** `a && !(b && c) && d` is +2: one run outside, one
  inside. A negated group reads as one condition.
- **Only logical operators and parentheses extend an expression.** Everything else is an
  operand, scored as ordinary code at the level around the expression: a structure or a
  recursive call used as an operand still counts, and `f(a && b) && c` is +2.
- **Which operators are logical.** Every binary boolean operator: `&&`, `||`, `and`, `or`,
  exclusive-or, and the boolean `&` and `|` that evaluate both sides, each with the connective
  it expresses (`&` is like `&&`). How an operator evaluates doesn't change what a reader has
  to combine. The same symbols on non-boolean operands are bitwise, and when the code doesn't
  show an operand is boolean, the operator isn't logical: an undecided operator adds nothing,
  like an unresolved call. A pattern test holds or fails, so in
  `if let Some(x) = a && x > 0` the `&&` is a conjunction.

#### Recursion

- **Once per function.** Each function on a recursion cycle gets +1, however many cycles it's
  on and however many recursive calls it makes. The entry sits at its first call, in source
  order, that leads back to it, and names a shortest cycle through that call, ties broken by
  source order. Any cycle would do, and a fixed choice keeps the evidence stable.
- **A call in a nested function is a call by every function around it.** The nested
  function's code is part of the scored function, and the spec's "meta-loop" is just as present
  when `walk` recurses through `forEach(k -> walk(k))`. Counting the call only for the lambda
  would leave `walk` uncharged.
- **Cycles are found within one file**, through calls only (see [Calls](#calls)).

#### Jumps to labels

- **A label always counts, a number from 2.** The prose ties the increment to multi-level
  jumps and to "break or continue to a label" without condition. Appendix B lists
  `break NUMBER` without condition. `break 1` jumps no further than a plain `break`, so it
  costs nothing, and a label costs +1 even when it names the innermost loop. What a jump
  designates is a fact of the jump: a `goto` that names a case is a `goto` (+1), and a
  `return` that names a label (Kotlin's `return@forEach`) is still a return (0).

### Appendix A: Compensating Usages

- **A stand-in is a grouping.** Appendix A's outer function used "purely as a declarative
  mechanism" is "ignored", and its decorator "may contain only a nested function and a return
  statement". Both are functions in a grouping's role (see [Groupings](#groupings)). "Ignored"
  says the function isn't there, so each function it holds is scored on its own at depth 0,
  which is how a reader takes faux methods and decorated functions, and every published total
  still holds. So a module written as one stand-in reports each of its functions on its own,
  named after the stand-in.
- **COBOL's missing else-if** needs nothing of its own: else-if is decided by shape.

### Code that doesn't parse

The spec assumes code that parses. Real files are often mid-edit. A function is scored on
whatever structure the parser recovers: a score with evidence lets the reader see what was
counted, and refusing to score would hide every function of a file being edited. Code a
grammar keeps as raw tokens, such as Rust macro arguments (`assert!(a && b)`), isn't in the
outline and earns nothing.

## What the outline can't say

- **Recursion across files.** A cycle that passes through another file isn't seen.
- **Preprocessor conditionals that cut across a construct**, around only the head of an `if`
  for instance. They must enclose whole constructs to be represented.
- **Unparsed code**, as above.

## Cost limits

Two limits keep the cost of scoring bounded on code no one writes by hand. Both are limits of
the tool, not readings of the spec, and both show in the output.

- **Functions nest at most 256 levels inside a scored function**
  (`FUNCTION_NESTING_LIMIT`). A call is made by every function around it, so a call deep in
  nested functions adds one edge to the call graph per enclosing function. Capping function
  nesting caps the makers of each call, which keeps the call graph linear in the number of
  calls. A function whose functions nest deeper is reported as not scored, with the reason,
  and the calls made inside it link nothing, so no cycle runs through it. Other code has no
  limit: an else-if chain, a logical expression or a block nests as deep as it's written,
  because each level costs one shared link.
- **Cycles are traced through at most 256 functions** (`CYCLE_TRACING_LIMIT`). Searching a
  shortest cycle for each member of a group of functions that all lead to each other, and
  listing it, costs time and output that grow with the square of the group, which only
  generated code reaches. Past the limit, each function is still charged its +1 at the same
  call, and the evidence names only the function and the one its call goes to. Scores never
  change. A call straight back to its own function is always traced.
