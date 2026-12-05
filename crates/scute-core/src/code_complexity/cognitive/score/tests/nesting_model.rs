//! How deep each structure sits, read straight off a tree of nodes, independently of the
//! scorer: a structure's header sits at its level and what it governs one level deeper, an
//! else-if's branch at its chain's, a function's header at the level around it (depth 0 for
//! a scored function), and nothing outside every function counts at all.

use super::builder::Node;
use crate::code_complexity::cognitive::kind::{Conditional, Kind, Try};
use crate::code_complexity::cognitive::outline::Mark;

/// Every structure inside a scored function: its line, its words and how many levels surround
/// it, sorted.
pub fn structure_depths(items: &[Node]) -> Vec<(u32, String, usize)> {
    let mut found = vec![];
    read(items, None, &mut found);
    found.sort();
    found
}

/// `depth` is `None` outside every function.
fn read(nodes: &[Node], depth: Option<usize>, found: &mut Vec<(u32, String, usize)>) {
    for node in nodes {
        read_node(node, depth, found);
    }
}

fn read_node(node: &Node, depth: Option<usize>, found: &mut Vec<(u32, String, usize)>) {
    let deeper = depth.map(|depth| depth + 1);
    let mut structure = |mark: &Mark| found_at(mark, depth, found);
    match &node.kind {
        Kind::Function(function) => {
            let around = Some(depth.unwrap_or(0));
            read(&function.header, around, found);
            read(&node.rest, around, found);
            read(&function.body, Some(deeper.unwrap_or(0)), found);
        }
        Kind::Conditional(conditional) => {
            structure(&conditional.keyword);
            read_chain(node, conditional, depth, found);
        }
        Kind::Ternary(ternary) => {
            structure(&ternary.operator);
            read(&node.rest, depth, found);
            read(&ternary.then_branch, deeper, found);
            read(&ternary.else_branch, deeper, found);
        }
        Kind::Switch(switch) => {
            structure(&switch.keyword);
            read(&node.rest, depth, found);
            read(&switch.cases, deeper, found);
        }
        Kind::Loop(a_loop) => {
            structure(&a_loop.keyword);
            read(&node.rest, depth, found);
            read(&a_loop.body, deeper, found);
            read_else(
                a_loop.else_clause.as_ref().map(|clause| &clause.body),
                deeper,
                found,
            );
        }
        Kind::Try(a_try) => read_try(node, a_try, depth, found),
        Kind::Neutral(neutral) => {
            read(&neutral.parts, depth, found);
            read(&node.rest, depth, found);
        }
        Kind::Grouping(_)
        | Kind::Logical(_)
        | Kind::Parentheses
        | Kind::Jump(_)
        | Kind::Call(_) => {
            read(&node.rest, depth, found);
        }
    }
}

/// Each catch clause is a structure at the `try`'s depth.
fn read_try(
    node: &Node,
    a_try: &Try<Node, Mark>,
    depth: Option<usize>,
    found: &mut Vec<(u32, String, usize)>,
) {
    let deeper = depth.map(|depth| depth + 1);
    read(&node.rest, depth, found);
    for catch in &a_try.catches {
        found_at(&catch.keyword, depth, found);
        read(&catch.body, deeper, found);
    }
    read_else(
        a_try.else_clause.as_ref().map(|clause| &clause.body),
        deeper,
        found,
    );
}

/// A structure at `depth`, when a function encloses it.
fn found_at(mark: &Mark, depth: Option<usize>, found: &mut Vec<(u32, String, usize)>) {
    if let Some(depth) = depth {
        found.push((mark.at.line, mark.label.to_string(), depth));
    }
}

fn read_else(
    branch: Option<&Vec<Node>>,
    deeper: Option<usize>,
    found: &mut Vec<(u32, String, usize)>,
) {
    if let Some(branch) = branch {
        read(branch, deeper, found);
    }
}

/// A clause's condition at the chain's depth and its branch one deeper. An else part holding
/// only a conditional, with no block, is the chain's next clause; any other is one level deeper.
fn read_chain(
    node: &Node,
    conditional: &Conditional<Node, Mark>,
    depth: Option<usize>,
    found: &mut Vec<(u32, String, usize)>,
) {
    let deeper = depth.map(|depth| depth + 1);
    read(&node.rest, depth, found);
    read(&conditional.then_branch, deeper, found);
    let Some(else_part) = &conditional.else_part else {
        return;
    };
    match else_part.content.as_slice() {
        [only] if !else_part.is_block => match &only.kind {
            Kind::Conditional(next) => read_chain(only, next, depth, found),
            _ => read(&else_part.content, deeper, found),
        },
        _ => read(&else_part.content, deeper, found),
    }
}
