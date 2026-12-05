//! Hand-built outlines. A `Node` is an element with its children inline, in the outline's own
//! vocabulary, with calls naming their candidates by key. `file` flattens a tree of nodes into an
//! `Outline`, resolving each key to the function it names.

use std::collections::HashMap;

use super::writer::Writer;
use crate::code_complexity::cognitive::kind::{
    Call, Catch, Conditional, Connective, ElseClause, ElsePart, Function, Grouping, Jump, Kind,
    Logical, Loop, Naming, Neutral, Operator, PassedTo, Switch, Target, Ternary, Try,
};
use crate::code_complexity::cognitive::outline::{ElementId, Mark, Outline, Position};

#[derive(Debug, Clone)]
pub struct Node {
    /// What the node is. A call names its candidates by key.
    pub(super) kind: Kind<Node, String, Mark>,
    pub(super) rest: Vec<Node>,
    /// How calls name this function as their candidate.
    pub(super) key: Option<String>,
}

/// How many columns a line holds. Marks sort by line, then column.
pub const COLUMNS_PER_LINE: u32 = 1_000_000;

/// Where a mark is written: a line, or a line and a column when several marks share a line.
#[derive(Debug, Clone, Copy)]
pub struct At {
    line: u32,
    column: u32,
}

impl From<u32> for At {
    fn from(line: u32) -> Self {
        Self { line, column: 0 }
    }
}

impl From<(u32, u32)> for At {
    fn from((line, column): (u32, u32)) -> Self {
        Self { line, column }
    }
}

pub fn mark(at: impl Into<At>, label: &str) -> Mark {
    let At { line, column } = at.into();
    Mark {
        at: position(line, column),
        label: label.to_owned().into(),
    }
}

/// Where `column` of `line` sits in the source.
pub fn position(line: u32, column: u32) -> Position {
    assert!(
        column < COLUMNS_PER_LINE,
        "column {column} past the end of a line"
    );
    Position {
        byte: line as usize * COLUMNS_PER_LINE as usize + column as usize,
        line,
    }
}

fn node(kind: Kind<Node, String, Mark>) -> Node {
    Node {
        kind,
        rest: vec![],
        key: None,
    }
}

/// Plain code that earns nothing: a name, a literal, a statement.
pub fn code() -> Node {
    block([])
}

/// Neutral code holding `nodes`: a block, a `try`, a label.
pub fn block(nodes: impl IntoIterator<Item = Node>) -> Node {
    node(Kind::Neutral(Neutral { parts: vec![] })).with_rest(nodes)
}

/// `!(…)`: a negation is neutral code, so what it negates is one operand.
pub fn negation(inner: Node) -> Node {
    block([parens(inner)])
}

/// `return`, `throw`, a plain `break`. The outline has no kind for a jump without a target, so
/// it's plain neutral code.
pub fn jump_without_target() -> Node {
    code()
}

/// Neutral code that claims `parts` explicitly instead of leaving them as its plain code.
pub fn neutral_claiming(parts: impl IntoIterator<Item = Node>) -> Node {
    node(Kind::Neutral(Neutral {
        parts: parts.into_iter().collect(),
    }))
}

/// A function declared `name`, keyed by its name.
pub fn function(at: impl Into<At> + Copy, name: &str) -> Node {
    node(declared(at, name, vec![])).key(name)
}

/// A function declared `name`, whose body is `body`, whatever its parts are.
pub fn declared<P, R>(at: impl Into<At> + Copy, name: &str, body: Vec<P>) -> Kind<P, R, Mark> {
    Kind::Function(Function {
        mark: mark(at, "function"),
        naming: Naming {
            declared: Some(mark(at, name)),
            ..Naming::default()
        },
        header: vec![],
        body,
    })
}

/// A function with no declared name, labelled `lambda`.
pub fn lambda(at: impl Into<At>) -> Node {
    anonymous(at, "lambda")
}

/// A function with no declared name, labelled `arrow`.
pub fn arrow(at: impl Into<At>) -> Node {
    anonymous(at, "arrow")
}

/// A function with no declared name, labelled `label`.
pub fn anonymous(at: impl Into<At>, label: &str) -> Node {
    node(Kind::Function(Function {
        mark: mark(at, label),
        naming: Naming::default(),
        header: vec![],
        body: vec![],
    }))
}

/// A grouping declared `name`: a class, a module, a namespace.
pub fn named_grouping(at: impl Into<At>, name: &str) -> Node {
    node(Kind::Grouping(Grouping {
        naming: Naming {
            declared: Some(mark(at, name)),
            ..Naming::default()
        },
    }))
}

/// A grouping with no name, such as a function in a grouping's role that nothing names.
pub fn grouping() -> Node {
    node(Kind::Grouping(Grouping {
        naming: Naming::default(),
    }))
}

pub fn if_(at: impl Into<At>) -> Node {
    conditional(at, "if")
}

/// A conditional spelled `keyword`: `if`, `elif`, `IF`, `unless`.
pub fn conditional(at: impl Into<At>, keyword: &str) -> Node {
    node(Kind::Conditional(Conditional {
        keyword: mark(at, keyword),
        then_branch: vec![],
        else_part: None,
    }))
}

/// A conditional expression, located at its `?`.
pub fn ternary(at: impl Into<At>) -> Node {
    node(Kind::Ternary(Ternary {
        operator: mark(at, "?"),
        then_branch: vec![],
        else_branch: vec![],
    }))
}

pub fn switch(at: impl Into<At>) -> Node {
    node(Kind::Switch(Switch {
        keyword: mark(at, "switch"),
        cases: vec![],
    }))
}

/// A loop spelled `keyword`: `for`, `while`, `do`.
pub fn loop_(at: impl Into<At>, keyword: &str) -> Node {
    node(Kind::Loop(Loop {
        keyword: mark(at, keyword),
        body: vec![],
        else_clause: None,
    }))
}

/// A `try` protecting `nodes`.
pub fn try_(nodes: impl IntoIterator<Item = Node>) -> Node {
    node(Kind::Try(Try {
        catches: vec![],
        else_clause: None,
    }))
    .with_rest(nodes)
}

/// A jump spelled `label` that names `target`: `continue OUT`, `break done`.
pub fn jump_to_label(at: impl Into<At>, label: &str, target: &str) -> Node {
    node(Kind::Jump(Jump {
        keyword: mark(at, label),
        target: Target::Named(target.to_owned()),
    }))
}

/// A jump spelled `label` that names a number of levels: `break 2`.
pub fn jump_by_levels(at: impl Into<At>, label: &str, levels: u32) -> Node {
    node(Kind::Jump(Jump {
        keyword: mark(at, label),
        target: Target::Levels(levels),
    }))
}

/// A point where code makes a function run, labelled like `walk(…)`. Its candidates are given
/// with `candidates`.
pub fn call(at: impl Into<At>, label: &str) -> Node {
    node(Kind::Call(Call {
        mark: mark(at, label),
        candidates: vec![],
    }))
}

/// Binary logical operators in one element, with their operands.
pub fn logical(
    operators: impl IntoIterator<Item = Operator<Mark>>,
    operands: impl IntoIterator<Item = Node>,
) -> Node {
    node(Kind::Logical(Logical {
        operators: operators.into_iter().collect(),
    }))
    .with_rest(operands)
}

/// One operator between two plain operands.
pub fn pair(operator: Operator<Mark>) -> Node {
    logical([operator], [code(), code()])
}

/// Operators read left to right, each joining the expression so far with one more operand.
pub fn operators<const N: usize>(operators: [Operator<Mark>; N]) -> Node {
    operators
        .into_iter()
        .fold(code(), |left, operator| logical([operator], [left, code()]))
}

pub fn and(at: impl Into<At>) -> Operator<Mark> {
    conjunction_spelled(at, "&&")
}

pub fn or(at: impl Into<At>) -> Operator<Mark> {
    disjunction_spelled(at, "||")
}

pub fn xor(at: impl Into<At>) -> Operator<Mark> {
    operator(at, "^", Connective::ExclusiveOr)
}

/// A conjunction spelled `label`: `and`, a boolean `&`.
pub fn conjunction_spelled(at: impl Into<At>, label: &str) -> Operator<Mark> {
    operator(at, label, Connective::Conjunction)
}

/// A disjunction spelled `label`: `or`, a boolean `|`.
pub fn disjunction_spelled(at: impl Into<At>, label: &str) -> Operator<Mark> {
    operator(at, label, Connective::Disjunction)
}

fn operator(at: impl Into<At>, label: &str, connective: Connective) -> Operator<Mark> {
    Operator {
        mark: mark(at, label),
        connective,
    }
}

/// Parentheses around `inner`, only to group it.
pub fn parens(inner: Node) -> Node {
    node(Kind::Parentheses).with_rest([inner])
}

impl Node {
    /// The target this function or grouping is the value of, written `name`.
    pub fn bound(mut self, at: impl Into<At>, name: &str) -> Self {
        self.naming().bound = Some(mark(at, name));
        self
    }

    /// The call this function or grouping is passed to, whose callee is written `callee`.
    pub fn passed_to(self, at: impl Into<At>, callee: &str) -> Self {
        let mut passed = self.passed_to_unnamed_callee();
        passed.call_passed_to().callee = Some(mark(at, callee));
        passed
    }

    /// The target the result of the call this is passed to is bound to.
    pub fn result_bound(mut self, at: impl Into<At>, name: &str) -> Self {
        self.call_passed_to().result_bound = Some(mark(at, name));
        self
    }

    /// Passed to a call whose callee is no name or chain of names: `describe.each(table)(…)`.
    pub fn passed_to_unnamed_callee(mut self) -> Self {
        self.naming().passed_to = Some(PassedTo {
            callee: None,
            first_string: None,
            position: 0,
            result_bound: None,
        });
        self
    }

    /// The text of the first argument of the call this is passed to, a string literal.
    pub fn first_string(mut self, text: &str) -> Self {
        self.call_passed_to().first_string = Some(text.to_owned());
        self
    }

    /// Its position among the function arguments of the call it's passed to.
    pub fn position(mut self, position: u32) -> Self {
        self.call_passed_to().position = position;
        self
    }

    fn call_passed_to(&mut self) -> &mut PassedTo<Mark> {
        self.naming()
            .passed_to
            .as_mut()
            .expect("passed to a call: call passed_to first")
    }

    fn naming(&mut self) -> &mut Naming<Mark> {
        match &mut self.kind {
            Kind::Function(Function { naming, .. }) | Kind::Grouping(Grouping { naming }) => naming,
            other => panic!("{other:?} has no naming facts"),
        }
    }

    /// Names this function for calls' candidates.
    pub fn key(mut self, key: &str) -> Self {
        self.key = Some(key.to_owned());
        self
    }

    /// The functions this call may make run, by key.
    pub fn candidates<K: AsRef<str>>(mut self, keys: impl IntoIterator<Item = K>) -> Self {
        match &mut self.kind {
            Kind::Call(call) => call
                .candidates
                .extend(keys.into_iter().map(|key| key.as_ref().to_owned())),
            other => panic!("{other:?} has no candidates"),
        }
        self
    }

    /// A structure's or a function's header: its condition, control, subject or parameters.
    pub fn header(self, nodes: impl IntoIterator<Item = Node>) -> Self {
        assert!(
            matches!(
                self.kind,
                Kind::Function(_)
                    | Kind::Conditional(_)
                    | Kind::Ternary(_)
                    | Kind::Switch(_)
                    | Kind::Loop(_)
            ),
            "{:?} has no header",
            self.kind
        );
        self.with_rest(nodes)
    }

    /// What a grouping holds, at its own level.
    pub fn holds(self, nodes: impl IntoIterator<Item = Node>) -> Self {
        assert!(
            matches!(self.kind, Kind::Grouping(_)),
            "{:?} holds nothing",
            self.kind
        );
        self.with_rest(nodes)
    }

    /// What a jump carries, such as the value of a `break`.
    pub fn carrying(self, nodes: impl IntoIterator<Item = Node>) -> Self {
        assert!(
            matches!(self.kind, Kind::Jump(_)),
            "{:?} carries nothing",
            self.kind
        );
        self.with_rest(nodes)
    }

    /// Plain code at the element's own level, whatever its kind.
    fn with_rest(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.rest.extend(nodes);
        self
    }

    /// A conditional's or a ternary's then-branch.
    pub fn then(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Conditional(Conditional { then_branch, .. })
            | Kind::Ternary(Ternary { then_branch, .. }) => then_branch.extend(nodes),
            other => panic!("{other:?} has no then-branch"),
        }
        self
    }

    /// An `else` holding a block of `nodes`.
    pub fn else_block(self, at: impl Into<At>, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.else_part(Some(mark(at, "else")), true, vec![block(nodes)])
    }

    /// An `else` written as a block that holds only `node`, with no block element around it.
    pub fn else_block_holding(self, at: impl Into<At>, node: Node) -> Self {
        self.else_part(Some(mark(at, "else")), true, vec![node])
    }

    /// An `else` holding only `conditional`, with no block around it.
    pub fn else_if(self, at: impl Into<At>, conditional: Node) -> Self {
        self.else_part(Some(mark(at, "else")), false, vec![conditional])
    }

    /// An else-if spelled with one keyword: an else part with no keyword of its own.
    pub fn elif(self, conditional: Node) -> Self {
        self.else_part(None, false, vec![conditional])
    }

    /// An `else` holding `nodes` with no block around them.
    pub fn else_(self, at: impl Into<At>, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.else_written(at, "else", nodes)
    }

    /// An else part spelled `keyword` (`ELSE`), holding `nodes` with no block around them.
    pub fn else_written(
        self,
        at: impl Into<At>,
        keyword: &str,
        nodes: impl IntoIterator<Item = Node>,
    ) -> Self {
        self.else_part(Some(mark(at, keyword)), false, nodes.into_iter().collect())
    }

    fn else_part(mut self, keyword: Option<Mark>, is_block: bool, content: Vec<Node>) -> Self {
        match &mut self.kind {
            Kind::Conditional(conditional) => {
                conditional.else_part = Some(ElsePart {
                    keyword,
                    is_block,
                    content,
                });
            }
            other => panic!("{other:?} has no else part"),
        }
        self
    }

    /// A ternary's else-branch.
    pub fn otherwise(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Ternary(ternary) => ternary.else_branch.extend(nodes),
            other => panic!("{other:?} has no else-branch"),
        }
        self
    }

    /// A switch's cases.
    pub fn cases(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Switch(switch) => switch.cases.extend(nodes),
            other => panic!("{other:?} has no cases"),
        }
        self
    }

    /// A catch clause of a `try`, holding `body`.
    pub fn catch(self, at: impl Into<At>, body: impl IntoIterator<Item = Node>) -> Self {
        self.catch_written(at, "catch", body)
    }

    /// A catch clause spelled `keyword` (`except`), holding `body`.
    pub fn catch_written(
        mut self,
        at: impl Into<At>,
        keyword: &str,
        body: impl IntoIterator<Item = Node>,
    ) -> Self {
        match &mut self.kind {
            Kind::Try(a_try) => a_try.catches.push(Catch {
                keyword: mark(at, keyword),
                body: body.into_iter().collect(),
            }),
            other => panic!("{other:?} has no catch clauses"),
        }
        self
    }

    /// A `try`'s `finally` block: plain code at the `try`'s level.
    pub fn finally(self, nodes: impl IntoIterator<Item = Node>) -> Self {
        assert!(
            matches!(self.kind, Kind::Try(_)),
            "{:?} has no finally block",
            self.kind
        );
        self.with_rest(nodes)
    }

    /// The `else` of a loop or a `try`, holding `branch`.
    pub fn else_clause(
        mut self,
        at: impl Into<At>,
        branch: impl IntoIterator<Item = Node>,
    ) -> Self {
        let clause = Some(ElseClause {
            keyword: mark(at, "else"),
            body: branch.into_iter().collect(),
        });
        match &mut self.kind {
            Kind::Loop(Loop { else_clause, .. }) | Kind::Try(Try { else_clause, .. }) => {
                *else_clause = clause;
            }
            other => panic!("{other:?} has no else clause"),
        }
        self
    }

    /// Header parts a function claims, such as decorators its grammar writes before it.
    pub fn claimed_header(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Function(function) => function.header.extend(nodes),
            other => panic!("{other:?} claims no header"),
        }
        self
    }

    /// A body of calls, each to the one function keyed as given, on the given line.
    pub fn calling<'k>(self, calls: impl IntoIterator<Item = (u32, &'k str)>) -> Self {
        let calls: Vec<Node> = calls
            .into_iter()
            .map(|(line, key)| call(line, &format!("{key}(…)")).candidates([key]))
            .collect();
        self.body(calls)
    }

    /// A function's or a loop's body.
    pub fn body(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Function(Function { body, .. }) | Kind::Loop(Loop { body, .. }) => {
                body.extend(nodes);
            }
            other => panic!("{other:?} has no body"),
        }
        self
    }
}

/// The outline of a file holding `items`. Each candidate key resolves to the one function it
/// names.
pub fn file(items: impl IntoIterator<Item = Node>) -> Outline {
    let mut flattening = Flattening::default();
    let root = flattening.add(block(items));
    let functions = flattening.functions;
    flattening
        .written
        .map_references(|key| resolve(&functions, &key))
        .outline(root)
}

/// Elements with their candidates still named by key, children first.
#[derive(Default)]
struct Flattening {
    written: Writer<String>,
    functions: HashMap<String, Vec<ElementId>>,
}

impl Flattening {
    fn add(&mut self, node: Node) -> ElementId {
        let kind = node.kind.map_parts(|part| self.add(part));
        let rest = node.rest.into_iter().map(|part| self.add(part)).collect();
        let id = self.written.push_with_rest(kind, rest);
        if let Some(key) = node.key {
            self.functions.entry(key).or_default().push(id);
        }
        id
    }
}

fn resolve(functions: &HashMap<String, Vec<ElementId>>, key: &str) -> ElementId {
    match functions.get(key).map(Vec::as_slice) {
        Some([function]) => *function,
        Some(_) => panic!("several functions keyed {key}: give each a .key(…)"),
        None => panic!("no function keyed {key}"),
    }
}
