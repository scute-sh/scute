//! How deep each structure sits, read straight off a tree of nodes, independently of the
//! scorer. A structure's header sits at its level and what it governs one level deeper. An
//! else-if's condition sits at its chain's level and its branch one level deeper. A function's
//! header sits at the level around it (depth 0 for a scored function), and nothing outside every
//! function counts at all.

use super::builder::Node;
use crate::code_complexity::cognitive::kind::{Conditional, ElseClause, Kind, Try};
use crate::code_complexity::cognitive::outline::Mark;

/// A structure inside a scored function: its line, its words and how many levels surround it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Charged {
    pub line: u32,
    pub label: String,
    pub depth: usize,
}

/// Every structure inside a scored function, sorted.
pub fn structure_depths(items: &[Node]) -> Vec<Charged> {
    let mut oracle = Oracle::default();
    oracle.read(items, None);
    oracle.found.sort();
    oracle.found
}

/// Reads depths into what it found. A depth is `None` outside every function.
#[derive(Default)]
struct Oracle {
    found: Vec<Charged>,
}

impl Oracle {
    fn read(&mut self, nodes: &[Node], depth: Option<usize>) {
        for node in nodes {
            self.read_node(node, depth);
        }
    }

    fn read_node(&mut self, node: &Node, depth: Option<usize>) {
        let deeper = depth.map(|depth| depth + 1);
        match &node.kind {
            Kind::Function(function) => {
                let around = Some(depth.unwrap_or(0));
                self.read(&function.header, around);
                self.read(&node.rest, around);
                self.read(&function.body, Some(deeper.unwrap_or(0)));
            }
            Kind::Conditional(conditional) => {
                self.structure(&conditional.keyword, depth);
                self.read_chain(node, conditional, depth);
            }
            Kind::Ternary(ternary) => {
                self.structure(&ternary.operator, depth);
                self.read(&node.rest, depth);
                self.read(&ternary.then_branch, deeper);
                self.read(&ternary.else_branch, deeper);
            }
            Kind::Switch(switch) => {
                self.structure(&switch.keyword, depth);
                self.read(&node.rest, depth);
                self.read(&switch.cases, deeper);
            }
            Kind::Loop(a_loop) => {
                self.structure(&a_loop.keyword, depth);
                self.read(&node.rest, depth);
                self.read(&a_loop.body, deeper);
                self.read_else(a_loop.else_clause.as_ref(), deeper);
            }
            Kind::Try(a_try) => self.read_try(node, a_try, depth),
            Kind::Neutral(neutral) => {
                self.read(&neutral.parts, depth);
                self.read(&node.rest, depth);
            }
            Kind::Grouping(_)
            | Kind::Logical(_)
            | Kind::Parentheses
            | Kind::Jump(_)
            | Kind::Call(_) => self.read(&node.rest, depth),
        }
    }

    /// Each catch clause is a structure at the `try`'s depth.
    fn read_try(&mut self, node: &Node, a_try: &Try<Node, Mark>, depth: Option<usize>) {
        let deeper = depth.map(|depth| depth + 1);
        self.read(&node.rest, depth);
        for catch in &a_try.catches {
            self.structure(&catch.keyword, depth);
            self.read(&catch.body, deeper);
        }
        self.read_else(a_try.else_clause.as_ref(), deeper);
    }

    fn read_else(&mut self, clause: Option<&ElseClause<Node, Mark>>, deeper: Option<usize>) {
        if let Some(clause) = clause {
            self.read(&clause.body, deeper);
        }
    }

    /// A clause's condition at the chain's depth and its branch one deeper. An else part holding
    /// only a conditional, with no block, is the chain's next clause; any other is one level
    /// deeper.
    fn read_chain(
        &mut self,
        node: &Node,
        conditional: &Conditional<Node, Mark>,
        depth: Option<usize>,
    ) {
        let deeper = depth.map(|depth| depth + 1);
        self.read(&node.rest, depth);
        self.read(&conditional.then_branch, deeper);
        let Some(else_part) = &conditional.else_part else {
            return;
        };
        match else_part.content.as_slice() {
            [only] if !else_part.is_block => match &only.kind {
                Kind::Conditional(next) => self.read_chain(only, next, depth),
                _ => self.read(&else_part.content, deeper),
            },
            _ => self.read(&else_part.content, deeper),
        }
    }

    /// A structure at `depth`, when a function encloses it.
    fn structure(&mut self, mark: &Mark, depth: Option<usize>) {
        if let Some(depth) = depth {
            self.found.push(Charged {
                line: mark.at.line,
                label: mark.label.to_string(),
                depth,
            });
        }
    }
}
