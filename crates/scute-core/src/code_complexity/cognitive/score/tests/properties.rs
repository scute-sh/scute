//! Properties every score keeps, checked on generated outlines. Marks sit at random lines, so
//! outlines come in every source order, and calls name functions of their own file.

use std::collections::HashSet;

use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::Index;

use super::builder::*;
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::Mark;
use crate::code_complexity::cognitive::score::{Evidence, FunctionScore, Increment, score};

proptest! {
    #[test]
    fn keeps_scores_whatever_neutral_code_wraps_a_region_outside_an_else_part(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let mut wrapped = items.clone();
        let code_regions = regions(&mut wrapped, |kind| kind == Region::Code);

        let region = region_at(&mut wrapped, pick.get::<Path>(&code_regions));
        let code = std::mem::take(region);
        region.push(block(code));

        prop_assert_eq!(score(&file(wrapped)), score(&file(items)));
    }

    #[test]
    fn keeps_scores_whatever_parentheses_wrap_an_element_outside_an_else_part(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let wrapped = change_one(&items, pick, |kind, _| kind != Region::ElsePart, parenthesize);

        prop_assert_eq!(score(&file(wrapped.expect("every file holds code"))), score(&file(items)));
    }

    #[test]
    fn keeps_scores_whatever_parentheses_wrap_an_operand(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let wrapped = change_one(&items, pick, |kind, _| kind == Region::Operands, parenthesize);
        prop_assume!(wrapped.is_some());

        prop_assert_eq!(score(&file(wrapped.expect("an operand"))), score(&file(items)));
    }

    #[test]
    fn keeps_scores_without_parentheses_that_only_group(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let grouping_parentheses = |kind, node: &Node| {
            kind != Region::ElsePart && matches!(node.kind, Kind::Parentheses) && node.rest.len() == 1
        };
        let unwrapped = change_one(&items, pick, grouping_parentheses, |element| {
            *element = element.rest.pop().expect("parentheses around one element");
        });
        prop_assume!(unwrapped.is_some());

        prop_assert_eq!(score(&file(unwrapped.expect("parentheses"))), score(&file(items)));
    }

    #[test]
    fn reads_operators_in_source_order_whatever_order_an_element_lists_them(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let several_operators = |_, node: &Node| {
            matches!(&node.kind, Kind::Logical { operators } if operators.len() > 1 && written_apart(operators))
        };
        let reordered = change_one(&items, pick, several_operators, |element| {
            if let Kind::Logical { operators } = &mut element.kind {
                operators.reverse();
            }
        });
        prop_assume!(reordered.is_some());

        prop_assert_eq!(score(&file(reordered.expect("an expression"))), score(&file(items)));
    }

    #[test]
    fn keeps_function_scores_whatever_unnamed_grouping_holds_a_top_level_function(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let k = pick_top_level(&items, pick, |node| matches!(node.kind, Kind::Function { .. }));
        prop_assume!(k.is_some());
        let mut grouped = items.clone();

        let k = k.expect("a top-level function");
        grouped[k] = grouping().holds([grouped[k].clone()]);

        prop_assert_eq!(score(&file(grouped)), score(&file(items)));
    }

    #[test]
    fn keeps_function_scores_without_the_top_level_grouping_around_them(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let k = pick_top_level(&items, pick, |node| matches!(node.kind, Kind::Grouping { .. }));
        prop_assume!(k.is_some());
        let mut released = items.clone();

        let k = k.expect("a top-level grouping");
        let held = released.remove(k).rest;
        released.splice(k..k, held);

        prop_assert_eq!(unnamed(&score(&file(released))), unnamed(&score(&file(items))));
    }

    #[test]
    fn charges_nesting_right_after_the_structure_it_belongs_to(items in file_items("f")) {
        let scores = score(&file(items));

        for evidence in scores.iter().map(|function| &function.evidence) {
            for (i, entry) in evidence.iter().enumerate() {
                if let Increment::Nesting(levels) = &entry.increment {
                    let structure = i.checked_sub(1).map(|before| &evidence[before]);
                    prop_assert!(!levels.is_empty());
                    prop_assert!(
                        structure.is_some_and(|s| s.increment == Increment::Structure
                            && s.line == entry.line
                            && s.label == entry.label),
                        "{entry:?} follows no structure of its own"
                    );
                }
            }
        }
    }

    #[test]
    fn links_nothing_through_calls_with_several_candidates(items in file_items("f")) {
        let mut unlinked = items.clone();

        for_each_node(&mut unlinked, &mut forget_ambiguous_candidates);

        prop_assert_eq!(score(&file(unlinked)), score(&file(items)));
    }

    #[test]
    fn keeps_each_function_score_whatever_code_another_function_of_the_file_holds(
        items in file_items("f"),
        pick in any::<Index>(),
        line in line(),
    ) {
        let k = pick_top_level(&items, pick, |node| {
            matches!(&node.kind, Kind::Function { naming, .. } if naming.declared.is_some())
        });
        prop_assume!(k.is_some());
        let mut changed = items.clone();
        let k = k.expect("a declared top-level function");
        let name = changed[k].key.clone().expect("a top-level function has a key");

        changed[k] = changed[k].clone().body([if_(line)]);

        let others = |scores: Vec<FunctionScore>| {
            scores.into_iter().filter(|s| s.name != name).collect::<Vec<_>>()
        };
        prop_assert_eq!(others(score(&file(changed))), others(score(&file(items))));
    }

    #[test]
    fn scores_each_file_alone_whatever_file_shares_its_outline(
        first in file_items("a"),
        second in file_items("b"),
    ) {
        let mut apart = score(&file(first.clone()));
        apart.extend(score(&file(second.clone())));

        let mut together = score(&file(first.into_iter().chain(second)));

        together.sort_by_key(|function| format!("{function:?}"));
        apart.sort_by_key(|function| format!("{function:?}"));
        prop_assert_eq!(together, apart);
    }
}

/// Top-level functions keyed `{prefix}0`, `{prefix}1`…, some in a grouping, and code around
/// them. Every function of the file may be a call's candidate.
fn file_items(prefix: &'static str) -> impl Strategy<Value = Vec<Node>> {
    (vec(top_level_function(), 1..4), vec(statement(), 0..3)).prop_map(
        move |(functions, around)| {
            let mut items: Vec<Node> = functions
                .into_iter()
                .enumerate()
                .map(|(i, function)| function.keyed(&format!("{prefix}{i}")))
                .collect();
            items.extend(around);
            link_calls(&mut items, prefix);
            items
        },
    )
}

/// A top-level function waiting for its key.
#[derive(Debug, Clone)]
struct TopLevel {
    line: u32,
    header: Vec<Node>,
    body: Vec<Node>,
    grouped: bool,
}

impl TopLevel {
    fn keyed(self, key: &str) -> Node {
        let function = function(key, self.line).header(self.header).body(self.body);
        if self.grouped {
            named_grouping("Group", self.line).holds([function])
        } else {
            function
        }
    }
}

fn top_level_function() -> impl Strategy<Value = TopLevel> {
    (
        line(),
        vec(statement(), 0..2),
        vec(statement(), 0..5),
        any::<bool>(),
    )
        .prop_map(|(line, header, body, grouped)| TopLevel {
            line,
            header,
            body,
            grouped,
        })
}

/// Any code, made of every kind of the vocabulary. A call's candidates are slots, numbers that
/// `link_calls` turns into functions of the file.
fn statement() -> BoxedStrategy<Node> {
    let leaf = prop_oneof![
        Just(code()),
        line().prop_map(|line| jump_to_label(line, "break L", "L")),
        (line(), vec(0_usize..8, 0..3)).prop_map(|(line, slots)| {
            call(line, "f(…)").candidates(slots.iter().map(ToString::to_string))
        }),
    ];
    leaf.prop_recursive(4, 48, 4, |inner| {
        prop_oneof![
            many(&inner).prop_map(block),
            many(&inner).prop_map(neutral_claiming),
            many(&inner).prop_map(|nodes| grouping().holds(nodes)),
            nested_functions(&inner),
            conditionals(&inner),
            ternaries(&inner),
            switches(&inner),
            loops(&inner),
            tries(&inner),
            expressions(&inner),
            jumps(&inner),
            inner.prop_map(parens),
        ]
    })
    .boxed()
}

fn many(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Vec<Node>> + use<> {
    vec(inner.clone(), 0..4)
}

fn nested_functions(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let named_at = option::of(line());
    (line(), many(inner), many(inner), many(inner), named_at).prop_map(
        |(line, claimed, header, body, named_at)| {
            let function = lambda(line)
                .claimed_header(claimed)
                .header(header)
                .body(body);
            match named_at {
                Some(at) => function.bound(at, "bound"),
                None => function,
            }
        },
    )
}

fn conditionals(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    (line(), many(inner), many(inner), else_shape(inner)).prop_map(
        |(line, header, then, otherwise)| otherwise.complete(if_(line).header(header).then(then)),
    )
}

fn ternaries(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    (line(), many(inner), many(inner), many(inner)).prop_map(|(line, header, then, otherwise)| {
        ternary(line).header(header).then(then).otherwise(otherwise)
    })
}

fn switches(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    (line(), many(inner), many(inner))
        .prop_map(|(line, header, cases)| switch(line).header(header).cases(cases))
}

fn loops(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let otherwise = option::of((line(), many(inner)));
    (line(), many(inner), many(inner), otherwise).prop_map(|(line, header, body, otherwise)| {
        let a_loop = loop_("for", line).header(header).body(body);
        match otherwise {
            Some((line, branch)) => a_loop.else_clause(line, branch),
            None => a_loop,
        }
    })
}

fn tries(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let catches = vec((line(), many(inner)), 0..3);
    let otherwise = option::of((line(), many(inner)));
    (many(inner), catches, many(inner), otherwise).prop_map(
        |(protected, catches, finally, otherwise)| {
            let caught = catches
                .into_iter()
                .fold(try_(protected), |a_try, (line, body)| {
                    a_try.catch(line, body)
                })
                .finally(finally);
            match otherwise {
                Some((line, branch)) => caught.else_clause(line, branch),
                None => caught,
            }
        },
    )
}

/// Logical expressions whose operands are often expressions themselves, as precedence
/// writes them.
fn expressions(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    let operand = prop_oneof![inner.clone(), short_expressions()];
    (vec(connective(), 1..3), vec(operand, 1..4))
        .prop_map(|(operators, operands)| logical(operators, operands))
}

fn short_expressions() -> impl Strategy<Value = Node> {
    (vec(connective(), 1..3), 1_usize..3)
        .prop_map(|(operators, count)| logical(operators, (0..=count).map(|_| code())))
}

fn jumps(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = Node> + use<> {
    prop_oneof![
        (line(), many(inner))
            .prop_map(|(line, carried)| jump_to_label(line, "break L", "L").carrying(carried)),
        (line(), 0_u32..4, many(inner)).prop_map(|(line, levels, carried)| {
            jump_by_levels(line, "break k", levels).carrying(carried)
        }),
    ]
}

/// The else part a generated conditional ends with.
#[derive(Debug, Clone)]
enum ElseShape {
    None,
    Block(u32, Vec<Node>),
    Bare(u32, Vec<Node>),
    Elif(Box<Node>),
}

impl ElseShape {
    fn complete(self, conditional: Node) -> Node {
        match self {
            ElseShape::None => conditional,
            ElseShape::Block(line, nodes) => conditional.else_block(line, nodes),
            ElseShape::Bare(line, nodes) => conditional.else_(line, nodes),
            ElseShape::Elif(node) => conditional.elif(*node),
        }
    }
}

fn else_shape(inner: &BoxedStrategy<Node>) -> impl Strategy<Value = ElseShape> + use<> {
    prop_oneof![
        Just(ElseShape::None),
        (line(), vec(inner.clone(), 0..3)).prop_map(|(line, nodes)| ElseShape::Block(line, nodes)),
        (line(), vec(inner.clone(), 1..3)).prop_map(|(line, nodes)| ElseShape::Bare(line, nodes)),
        inner
            .clone()
            .prop_map(|node| ElseShape::Elif(Box::new(node))),
    ]
}

fn connective() -> impl Strategy<Value = Operator<Mark>> {
    prop_oneof![
        line().prop_map(and),
        line().prop_map(or),
        line().prop_map(xor),
    ]
}

fn line() -> impl Strategy<Value = u32> {
    1_u32..200
}

/// Keys every nested function, then turns each call's candidate slots into the keys of the
/// file's functions.
fn link_calls(items: &mut [Node], prefix: &str) {
    let mut keys = vec![];
    for_each_node(items, &mut |node| {
        if matches!(node.kind, Kind::Function { .. }) {
            let nested = format!("{prefix}n{}", keys.len());
            keys.push(node.key.get_or_insert(nested).clone());
        }
    });
    for_each_node(items, &mut |node| {
        for candidate in &mut node.candidates {
            let slot: usize = candidate.parse().expect("a generated candidate is a slot");
            candidate.clone_from(&keys[slot % keys.len()]);
        }
    });
}

/// True when no two operators share a position, as no two tokens of a source do.
fn written_apart(operators: &[Operator<Mark>]) -> bool {
    let positions: HashSet<usize> = operators
        .iter()
        .map(|operator| operator.mark.at.byte)
        .collect();
    positions.len() == operators.len()
}

fn forget_ambiguous_candidates(node: &mut Node) {
    let distinct: HashSet<&String> = node.candidates.iter().collect();
    if distinct.len() > 1 {
        node.candidates.clear();
    }
}

/// The index of a top-level item that `keep` accepts, picked by `pick`.
fn pick_top_level(items: &[Node], pick: Index, keep: impl Fn(&Node) -> bool) -> Option<usize> {
    let kept: Vec<usize> = (0..items.len()).filter(|&k| keep(&items[k])).collect();
    (!kept.is_empty()).then(|| *pick.get(&kept))
}

/// A copy of `items` where `change` changed one element `keep` accepts, picked by `pick`.
fn change_one(
    items: &[Node],
    pick: Index,
    keep: impl Fn(Region, &Node) -> bool,
    change: impl FnOnce(&mut Node),
) -> Option<Vec<Node>> {
    let mut changed = items.to_vec();
    let places = elements(&mut changed, keep);
    if places.is_empty() {
        return None;
    }
    change(element_at(&mut changed, pick.get(&places)));
    Some(changed)
}

fn parenthesize(element: &mut Node) {
    *element = parens(std::mem::replace(element, code()));
}

/// Scores without their reported names, which name the groupings around each function.
fn unnamed(scores: &[FunctionScore]) -> Vec<(u32, u32, Vec<Evidence>)> {
    scores
        .iter()
        .map(|s| (s.line, s.score, s.evidence.clone()))
        .collect()
}

/// What a region of an outline holds, which decides what wrapping it may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Region {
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
type Path = Vec<(usize, usize)>;

fn regions(items: &mut [Node], keep: impl Fn(Region) -> bool) -> Vec<Path> {
    all_regions(items)
        .into_iter()
        .filter(|(kind, _)| keep(*kind))
        .map(|(_, path)| path)
        .collect()
}

fn elements(items: &mut Vec<Node>, keep: impl Fn(Region, &Node) -> bool) -> Vec<(Path, usize)> {
    let mut found = vec![];
    for (kind, path) in all_regions(items) {
        let region = region_at(items, &path);
        found.extend(
            (0..region.len())
                .filter(|&i| keep(kind, &region[i]))
                .map(|i| (path.clone(), i)),
        );
    }
    found
}

/// Every region of `items`, the file's own first.
fn all_regions(items: &mut [Node]) -> Vec<(Region, Path)> {
    let mut found = vec![(Region::Code, vec![])];
    collect_regions(items, &mut vec![], &mut found);
    found
}

fn collect_regions(region: &mut [Node], path: &mut Path, found: &mut Vec<(Region, Path)>) {
    for (n, node) in region.iter_mut().enumerate() {
        for (r, (kind, inner)) in regions_of(node).into_iter().enumerate() {
            path.push((n, r));
            found.push((kind, path.clone()));
            collect_regions(inner, path, found);
            path.pop();
        }
    }
}

fn region_at<'a>(items: &'a mut Vec<Node>, path: &[(usize, usize)]) -> &'a mut Vec<Node> {
    path.iter().fold(items, |region, &(n, r)| {
        regions_of(&mut region[n])
            .into_iter()
            .nth(r)
            .expect("a region on the path")
            .1
    })
}

fn element_at<'a>(items: &'a mut Vec<Node>, (path, index): &(Path, usize)) -> &'a mut Node {
    &mut region_at(items, path)[*index]
}

fn for_each_node(region: &mut [Node], visit: &mut impl FnMut(&mut Node)) {
    for node in region {
        visit(node);
        for (_, inner) in regions_of(node) {
            for_each_node(inner, visit);
        }
    }
}

/// Every region of a node, slot by slot, then its plain code.
fn regions_of(node: &mut Node) -> Vec<(Region, &mut Vec<Node>)> {
    let plain = match node.kind {
        Kind::Logical { .. } | Kind::Parentheses => Region::Operands,
        _ => Region::Code,
    };
    let mut regions: Vec<(Region, &mut Vec<Node>)> = match &mut node.kind {
        Kind::Function {
            mark: _,
            naming: _,
            header,
            body,
        } => vec![(Region::Code, header), (Region::Code, body)],
        Kind::Conditional {
            keyword: _,
            then_branch,
            else_part,
        } => std::iter::once((Region::Code, then_branch))
            .chain(
                else_part
                    .as_mut()
                    .map(|part| (Region::ElsePart, &mut part.content)),
            )
            .collect(),
        Kind::Ternary {
            operator: _,
            then_branch,
            else_branch,
        } => vec![(Region::Code, then_branch), (Region::Code, else_branch)],
        Kind::Switch {
            keyword: _,
            cases: region,
        }
        | Kind::Neutral { parts: region } => vec![(Region::Code, region)],
        Kind::Loop {
            keyword: _,
            body,
            else_clause,
        } => std::iter::once(body)
            .chain(else_clause.as_mut().map(|clause| &mut clause.branch))
            .map(|region| (Region::Code, region))
            .collect(),
        Kind::Try {
            catches,
            else_clause,
        } => catches
            .iter_mut()
            .map(|catch| &mut catch.body)
            .chain(else_clause.as_mut().map(|clause| &mut clause.branch))
            .map(|region| (Region::Code, region))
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
    regions.push((plain, &mut node.rest));
    regions
}
