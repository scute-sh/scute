//! Hand-built outlines. A `Node` is an element with its children inline, written in the
//! same vocabulary as the outline; `file` flattens a tree of them into an `Outline`.

use crate::code_complexity::cognitive::kind::{Catch, ElseClause, ElsePart, Kind, Naming};
use crate::code_complexity::cognitive::outline::{Element, ElementId, Mark, Outline, Position};
use crate::code_complexity::cognitive::score::{
    Detail, Evidence, FunctionScore, Level, LevelKind, score,
};

#[derive(Debug, Clone)]
pub struct Node {
    kind: Kind<Node, Mark>,
    rest: Vec<Node>,
}

/// A mark at the start of `line`.
pub fn mark(line: u32, label: &str) -> Mark {
    Mark {
        at: Position {
            byte: line as usize * 1_000,
            line,
        },
        label: label.to_owned().into(),
    }
}

pub fn function(name: &str, line: u32) -> Node {
    Node {
        kind: Kind::Function {
            mark: mark(line, "function"),
            naming: Naming {
                declared: Some(mark(line, name)),
            },
            header: vec![],
            body: vec![],
        },
        rest: vec![],
    }
}

/// A conditional expression, located at its `?`.
pub fn ternary(line: u32) -> Node {
    Node {
        kind: Kind::Ternary {
            operator: mark(line, "?"),
            then_branch: vec![],
            else_branch: vec![],
        },
        rest: vec![],
    }
}

pub fn switch(line: u32) -> Node {
    Node {
        kind: Kind::Switch {
            keyword: mark(line, "switch"),
            cases: vec![],
        },
        rest: vec![],
    }
}

/// A `try` protecting `nodes`.
pub fn try_(nodes: impl IntoIterator<Item = Node>) -> Node {
    Node {
        kind: Kind::Try {
            catches: vec![],
            else_clause: None,
        },
        rest: nodes.into_iter().collect(),
    }
}

/// A loop spelled `keyword`: `for`, `while`, `do`.
pub fn loop_(keyword: &str, line: u32) -> Node {
    Node {
        kind: Kind::Loop {
            keyword: mark(line, keyword),
            body: vec![],
            else_clause: None,
        },
        rest: vec![],
    }
}

/// Neutral code holding `nodes`: a block, a `try`, a label.
pub fn block(nodes: impl IntoIterator<Item = Node>) -> Node {
    Node {
        kind: Kind::Neutral { parts: vec![] },
        rest: nodes.into_iter().collect(),
    }
}

/// A function with no name.
pub fn lambda(line: u32) -> Node {
    Node {
        kind: Kind::Function {
            mark: mark(line, "lambda"),
            naming: Naming { declared: None },
            header: vec![],
            body: vec![],
        },
        rest: vec![],
    }
}

pub fn if_(line: u32) -> Node {
    conditional(line, "if")
}

/// A conditional spelled `keyword`: `if`, `elif`, `IF`, `unless`.
pub fn conditional(line: u32, keyword: &str) -> Node {
    Node {
        kind: Kind::Conditional {
            keyword: mark(line, keyword),
            then_branch: vec![],
            else_part: None,
        },
        rest: vec![],
    }
}

impl Node {
    /// Plain code at the element's own level: a structure's or a function's header (C15).
    pub fn header(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.rest.extend(nodes);
        self
    }

    /// A conditional's then-branch.
    pub fn then(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Conditional { then_branch, .. } | Kind::Ternary { then_branch, .. } => {
                then_branch.extend(nodes);
            }
            other => panic!("{other:?} has no then-branch"),
        }
        self
    }

    /// An `else` holding a block of `nodes`.
    pub fn else_block(self, line: u32, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.else_part(Some(mark(line, "else")), true, vec![block(nodes)])
    }

    /// An `else` holding only `conditional`, with no block around it.
    pub fn else_if(self, line: u32, conditional: Node) -> Self {
        self.else_part(Some(mark(line, "else")), false, vec![conditional])
    }

    /// An else-if spelled with one keyword: an else part with no keyword of its own.
    pub fn elif(self, conditional: Node) -> Self {
        self.else_part(None, false, vec![conditional])
    }

    /// An `else` holding `nodes` with no block around them.
    pub fn else_(self, line: u32, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.else_part(Some(mark(line, "else")), false, nodes.into_iter().collect())
    }

    fn else_part(mut self, keyword: Option<Mark>, is_block: bool, content: Vec<Node>) -> Self {
        match &mut self.kind {
            Kind::Conditional { else_part, .. } => {
                *else_part = Some(ElsePart {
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
            Kind::Ternary { else_branch, .. } => else_branch.extend(nodes),
            other => panic!("{other:?} has no else-branch"),
        }
        self
    }

    /// A switch's cases.
    pub fn cases(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Switch { cases, .. } => cases.extend(nodes),
            other => panic!("{other:?} has no cases"),
        }
        self
    }

    /// A catch clause of a `try`, holding `body`.
    pub fn catch(mut self, line: u32, body: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Try { catches, .. } => catches.push(Catch {
                keyword: mark(line, "catch"),
                body: body.into_iter().collect(),
            }),
            other => panic!("{other:?} has no catch clauses"),
        }
        self
    }

    /// A `try`'s `finally` block: plain code at the `try`'s level.
    pub fn finally(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        self.rest.extend(nodes);
        self
    }

    /// The `else` of a loop or a `try`, holding `branch`.
    pub fn else_clause(mut self, line: u32, branch: impl IntoIterator<Item = Node>) -> Self {
        let clause = Some(ElseClause {
            keyword: mark(line, "else"),
            branch: branch.into_iter().collect(),
        });
        match &mut self.kind {
            Kind::Loop { else_clause, .. } | Kind::Try { else_clause, .. } => *else_clause = clause,
            other => panic!("{other:?} has no else clause"),
        }
        self
    }

    /// A function's or a loop's body.
    pub fn body(mut self, nodes: impl IntoIterator<Item = Node>) -> Self {
        match &mut self.kind {
            Kind::Function { body, .. } | Kind::Loop { body, .. } => body.extend(nodes),
            other => panic!("{other:?} has no body"),
        }
        self
    }
}

pub fn file(items: impl IntoIterator<Item = Node>) -> Outline {
    let root = Node {
        kind: Kind::Neutral { parts: vec![] },
        rest: items.into_iter().collect(),
    };
    let mut outline = Outline {
        elements: vec![],
        root: ElementId::new(0),
    };
    outline.root = add(&mut outline, root);
    outline
}

fn add(outline: &mut Outline, node: Node) -> ElementId {
    let kind = match node.kind {
        Kind::Function {
            mark,
            naming,
            header,
            body,
        } => Kind::Function {
            mark,
            naming,
            header: add_all(outline, header),
            body: add_all(outline, body),
        },
        Kind::Conditional {
            keyword,
            then_branch,
            else_part,
        } => Kind::Conditional {
            keyword,
            then_branch: add_all(outline, then_branch),
            else_part: else_part.map(|e| ElsePart {
                keyword: e.keyword,
                is_block: e.is_block,
                content: add_all(outline, e.content),
            }),
        },
        Kind::Ternary {
            operator,
            then_branch,
            else_branch,
        } => Kind::Ternary {
            operator,
            then_branch: add_all(outline, then_branch),
            else_branch: add_all(outline, else_branch),
        },
        Kind::Switch { keyword, cases } => Kind::Switch {
            keyword,
            cases: add_all(outline, cases),
        },
        Kind::Loop {
            keyword,
            body,
            else_clause,
        } => Kind::Loop {
            keyword,
            body: add_all(outline, body),
            else_clause: else_clause.map(|clause| add_else_clause(outline, clause)),
        },
        Kind::Try {
            catches,
            else_clause,
        } => Kind::Try {
            catches: catches
                .into_iter()
                .map(|catch| Catch {
                    keyword: catch.keyword,
                    body: add_all(outline, catch.body),
                })
                .collect(),
            else_clause: else_clause.map(|clause| add_else_clause(outline, clause)),
        },
        Kind::Neutral { parts } => Kind::Neutral {
            parts: add_all(outline, parts),
        },
    };
    let rest = add_all(outline, node.rest);
    outline.elements.push(Element { kind, rest });
    ElementId::new(outline.elements.len() - 1)
}

fn add_else_clause(
    outline: &mut Outline,
    clause: ElseClause<Node, Mark>,
) -> ElseClause<ElementId, Mark> {
    ElseClause {
        keyword: clause.keyword,
        branch: add_all(outline, clause.branch),
    }
}

fn add_all(outline: &mut Outline, nodes: Vec<Node>) -> Vec<ElementId> {
    nodes.into_iter().map(|node| add(outline, node)).collect()
}

/// Asserts each scored function, written `name @line: score`, in the order reported.
pub fn assert_scores<const N: usize>(outline: &Outline, expected: [&str; N]) {
    assert_eq!(summary(&score(outline)), expected);
}

/// Asserts the evidence of the outline's only scored function, one entry per line, written like
/// the model's tables: `line rule kind +amount label (detail)`.
pub fn assert_evidence<const N: usize>(outline: &Outline, expected: [&str; N]) {
    assert_eq!(evidence(outline), expected);
}

fn summary(scores: &[FunctionScore]) -> Vec<String> {
    scores
        .iter()
        .map(|s| format!("{} @{}: {}", s.name, s.line, s.score))
        .collect()
}

fn evidence(outline: &Outline) -> Vec<String> {
    let scores = score(outline);
    let [only] = scores.as_slice() else {
        panic!("expected one scored function, got {:?}", summary(&scores));
    };
    only.evidence.iter().map(render).collect()
}

fn render(entry: &Evidence) -> String {
    let kind = format!("{:?}", entry.kind()).to_lowercase();
    let line = format!(
        "{} {:?} {kind} +{} {}",
        entry.line, entry.rule, entry.amount, entry.label
    );
    match &entry.detail {
        Detail::None => line,
        Detail::Nesting(levels) => format!("{line} ({})", chain(levels)),
    }
}

/// Levels named like the model's tables: `loop body @416 › if branch @418`.
fn chain(levels: &[Level]) -> String {
    let names: Vec<String> = levels
        .iter()
        .map(|level| format!("{} @{}", level_name(level.kind), level.line))
        .collect();
    names.join(" › ")
}

fn level_name(kind: LevelKind) -> &'static str {
    match kind {
        LevelKind::IfBranch => "if branch",
        LevelKind::ElseIfBranch => "else-if branch",
        LevelKind::ElseBranch => "else branch",
        LevelKind::TernaryThen => "ternary then-branch",
        LevelKind::TernaryElse => "ternary else-branch",
        LevelKind::SwitchCases => "switch cases",
        LevelKind::LoopBody => "loop body",
        LevelKind::CatchBody => "catch body",
        LevelKind::FunctionBody => "function body",
    }
}
