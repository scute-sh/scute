//! Addresses in a tree of nodes: every region a node holds, what the region is, and how to
//! reach a region or an element again by its path.

use super::builder::Node;
use crate::code_complexity::cognitive::kind::{
    Branch, Call, Conditional, Function, Grouping, Jump, Kind, Logical, Loop, Naming, Neutral,
    Operator, PassedTo, Switch, Ternary, Try,
};
use crate::code_complexity::cognitive::outline::Mark;

/// What a region holds, which decides what wrapping it may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// Code, which neutral code may wrap without changing a score.
    Code,
    /// A logical expression's operands, or what parentheses group. Neutral code around them
    /// would split the expression.
    Operands,
    /// An else part's content. Anything around a lone conditional there keeps it from joining
    /// the chain as an else-if.
    ElsePart,
}

/// Where a region sits: for each step down, a node's index in its region and the index of the
/// region among that node's.
pub type Path = Vec<(usize, usize)>;

/// Every region of `items`, the file's own first.
pub fn regions(items: &[Node]) -> Vec<(Slot, Path)> {
    let mut found = vec![(Slot::Code, vec![])];
    collect(&mut items.to_vec(), &mut vec![], &mut found);
    found
}

/// Every element of a region `keep` accepts, by the region's path and the element's index.
pub fn elements(items: &[Node], keep: impl Fn(Slot, &Node) -> bool) -> Vec<(Path, usize)> {
    let mut items = items.to_vec();
    let mut found = vec![];
    for (slot, path) in regions(&items) {
        let region = region_at(&mut items, &path);
        found.extend(
            (0..region.len())
                .filter(|&i| keep(slot, &region[i]))
                .map(|i| (path.clone(), i)),
        );
    }
    found
}

/// The region at `path`.
pub fn region_at<'a>(items: &'a mut Vec<Node>, path: &[(usize, usize)]) -> &'a mut Vec<Node> {
    path.iter().fold(items, |region, &(n, r)| {
        regions_of(&mut region[n])
            .into_iter()
            .nth(r)
            .map(|(_, inner)| inner)
            .expect("a region on the path")
    })
}

pub fn element_at<'a>(items: &'a mut Vec<Node>, (path, index): &(Path, usize)) -> &'a mut Node {
    &mut region_at(items, path)[*index]
}

/// Visits every node under `region`, parents first.
pub fn for_each_node(region: &mut [Node], visit: &mut impl FnMut(&mut Node)) {
    for node in region {
        visit(node);
        for (_, inner) in regions_of(node) {
            for_each_node(inner, visit);
        }
    }
}

fn collect(region: &mut [Node], path: &mut Path, found: &mut Vec<(Slot, Path)>) {
    for (n, node) in region.iter_mut().enumerate() {
        for (r, (slot, inner)) in regions_of(node).into_iter().enumerate() {
            path.push((n, r));
            found.push((slot, path.clone()));
            collect(inner, path, found);
            path.pop();
        }
    }
}

/// Every region of a node, slot by slot, then its plain code, each with what it holds. The one
/// place a kind's slots and their order are written for tests.
fn regions_of(node: &mut Node) -> Vec<(Slot, &mut Vec<Node>)> {
    let plain = match node.kind {
        Kind::Logical(_) | Kind::Parentheses => Slot::Operands,
        _ => Slot::Code,
    };
    let code = |region| (Slot::Code, region);
    let mut regions: Vec<(Slot, &mut Vec<Node>)> = match &mut node.kind {
        Kind::Function(Function {
            mark: _,
            naming: _,
            header,
            body,
        }) => vec![code(header), code(body)],
        Kind::Conditional(Conditional {
            keyword: _,
            then_branch,
            else_part,
        }) => std::iter::once(code(then_branch))
            .chain(
                else_part
                    .as_mut()
                    .map(|part| (Slot::ElsePart, &mut part.content)),
            )
            .collect(),
        Kind::Ternary(Ternary {
            operator: _,
            then_branch,
            else_branch,
        }) => vec![code(then_branch), code(else_branch)],
        Kind::Switch(Switch {
            keyword: _,
            cases: region,
        })
        | Kind::Neutral(Neutral { parts: region }) => vec![code(region)],
        Kind::Loop(Loop {
            keyword: _,
            body,
            else_clause,
        }) => std::iter::once(body)
            .chain(else_clause.as_mut().map(branch))
            .map(code)
            .collect(),
        Kind::Try(Try {
            catches,
            else_clause,
        }) => catches
            .iter_mut()
            .map(branch)
            .chain(else_clause.as_mut().map(branch))
            .map(code)
            .collect(),
        Kind::Grouping(_)
        | Kind::Logical(_)
        | Kind::Parentheses
        | Kind::Jump(_)
        | Kind::Call(_) => vec![],
    };
    regions.push((plain, &mut node.rest));
    regions
}

fn branch<P, M>(clause: &mut Branch<P, M>) -> &mut Vec<P> {
    let Branch { keyword: _, body } = clause;
    body
}

/// Visits every region under `items`, the file's own first, then each node's, parents first.
pub fn for_each_region(items: &mut Vec<Node>, visit: &mut impl FnMut(&mut Vec<Node>)) {
    visit(items);
    for node in items.iter_mut() {
        for (_, inner) in regions_of(node) {
            for_each_region(inner, visit);
        }
    }
}

/// Every mark a node holds itself: its tokens and the marks of its naming facts.
pub fn marks_mut(node: &mut Node) -> Vec<&mut Mark> {
    match &mut node.kind {
        Kind::Function(Function {
            mark,
            naming,
            header: _,
            body: _,
        }) => std::iter::once(mark).chain(naming_marks(naming)).collect(),
        Kind::Grouping(Grouping { naming }) => naming_marks(naming),
        Kind::Conditional(Conditional {
            keyword,
            then_branch: _,
            else_part,
        }) => std::iter::once(keyword)
            .chain(else_part.as_mut().and_then(|part| part.keyword.as_mut()))
            .collect(),
        Kind::Ternary(Ternary {
            operator: mark,
            then_branch: _,
            else_branch: _,
        })
        | Kind::Switch(Switch {
            keyword: mark,
            cases: _,
        })
        | Kind::Jump(Jump {
            keyword: mark,
            target: _,
        })
        | Kind::Call(Call {
            mark,
            candidates: _,
        }) => vec![mark],
        Kind::Loop(Loop {
            keyword,
            body: _,
            else_clause,
        }) => std::iter::once(keyword)
            .chain(else_clause.as_mut().map(|clause| &mut clause.keyword))
            .collect(),
        Kind::Try(Try {
            catches,
            else_clause,
        }) => catches
            .iter_mut()
            .chain(else_clause.as_mut())
            .map(|branch| &mut branch.keyword)
            .collect(),
        Kind::Logical(Logical { operators }) => operators
            .iter_mut()
            .map(
                |Operator {
                     mark,
                     connective: _,
                 }| mark,
            )
            .collect(),
        Kind::Parentheses | Kind::Neutral(_) => vec![],
    }
}

fn naming_marks(naming: &mut Naming<Mark>) -> Vec<&mut Mark> {
    let Naming {
        declared,
        bound,
        passed_to,
    } = naming;
    let call = passed_to.as_mut().into_iter().flat_map(
        |PassedTo {
             callee,
             first_string: _,
             position: _,
             result_bound,
         }| callee.as_mut().into_iter().chain(result_bound.as_mut()),
    );
    declared
        .as_mut()
        .into_iter()
        .chain(bound.as_mut())
        .chain(call)
        .collect()
}
