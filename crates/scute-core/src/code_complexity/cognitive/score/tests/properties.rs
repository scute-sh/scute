//! The model's 4.2 properties, on generated outlines. Marks sit at random lines, so outlines
//! come in every source order, and calls name the top-level functions of their file.

use std::collections::HashSet;

use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use super::builder::*;
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::Mark;
use crate::code_complexity::cognitive::score::{Detail, Evidence, FunctionScore, score};

proptest! {
    #[test]
    fn keeps_scores_whatever_neutral_code_wraps_a_region_outside_an_else_part(
        items in file_items("f"),
        target in 0_usize..64,
    ) {
        let mut wrapped = items.clone();

        prop_assume!(wrap_region(&mut wrapped, true, &mut target.clone()));

        prop_assert_eq!(score(&file(wrapped)), score(&file(items)));
    }

    #[test]
    fn keeps_scores_whatever_parentheses_wrap_an_operand(
        items in file_items("f"),
        target in 0_usize..16,
    ) {
        let mut wrapped = items.clone();
        let mut remaining = target;

        prop_assume!(wrapped.iter_mut().any(|node| parenthesize_operand(node, &mut remaining)));

        prop_assert_eq!(score(&file(wrapped)), score(&file(items)));
    }

    #[test]
    fn keeps_function_scores_whatever_grouping_holds_a_top_level_function(
        items in file_items("f"),
        index in any::<prop::sample::Index>(),
    ) {
        let mut grouped = items.clone();
        let k = index.index(grouped.len());
        prop_assume!(matches!(grouped[k].kind, Kind::Function { .. }));

        grouped[k] = grouping().holds([grouped[k].clone()]);

        prop_assert_eq!(unnamed(&score(&file(grouped))), unnamed(&score(&file(items))));
    }

    #[test]
    fn keeps_function_scores_without_the_top_level_grouping_around_them(
        items in file_items("f"),
        index in any::<prop::sample::Index>(),
    ) {
        let k = index.index(items.len());
        prop_assume!(matches!(items[k].kind, Kind::Grouping { .. }));
        let mut released = items.clone();

        let held = released.remove(k).rest;
        released.splice(k..k, held);

        prop_assert_eq!(unnamed(&score(&file(released))), unnamed(&score(&file(items))));
    }

    #[test]
    fn charges_nesting_entries_one_per_level_they_list(items in file_items("f")) {
        let scores = score(&file(items));

        for entry in scores.iter().flat_map(|s| &s.evidence) {
            if let Detail::Nesting(levels) = &entry.detail {
                prop_assert!(!levels.is_empty());
                prop_assert_eq!(entry.amount as usize, levels.len());
            }
        }
    }

    #[test]
    fn lists_no_levels_on_hybrid_and_fundamental_entries(items in file_items("f")) {
        let scores = score(&file(items));

        for entry in scores.iter().flat_map(|s| &s.evidence) {
            if !matches!(entry.detail, Detail::Nesting(_)) {
                prop_assert_eq!(entry.amount, 1);
            }
        }
    }

    #[test]
    fn links_nothing_through_calls_with_several_candidates(items in file_items("f")) {
        let mut unlinked = items.clone();

        for node in &mut unlinked {
            forget_ambiguous_candidates(node);
        }

        prop_assert_eq!(score(&file(unlinked)), score(&file(items)));
    }

    #[test]
    fn scores_each_function_from_its_own_code_and_the_call_graph_alone(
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

/// Top-level functions keyed `{prefix}0`, `{prefix}1`…, some in a grouping, and code around them.
fn file_items(prefix: &'static str) -> impl Strategy<Value = Vec<Node>> {
    (1_usize..4).prop_flat_map(move |count| {
        let keys: Vec<String> = (0..count).map(|i| format!("{prefix}{i}")).collect();
        let functions: Vec<_> = keys
            .iter()
            .map(|key| top_level_function(key.clone(), keys.clone()))
            .collect();
        (functions, vec(statement(keys), 0..3)).prop_map(|(mut items, around)| {
            items.extend(around);
            items
        })
    })
}

fn top_level_function(key: String, keys: Vec<String>) -> impl Strategy<Value = Node> {
    let code = statement(keys);
    (
        line(),
        vec(code.clone(), 0..2),
        vec(code, 0..5),
        any::<bool>(),
    )
        .prop_map(move |(line, header, body, grouped)| {
            let function = function(&key, line).header(header).body(body);
            if grouped {
                named_grouping("Group", line).holds([function])
            } else {
                function
            }
        })
}

/// Any code, made of every kind of the vocabulary. Calls name some of `keys`.
fn statement(keys: Vec<String>) -> BoxedStrategy<Node> {
    let leaf = prop_oneof![
        Just(code()),
        line().prop_map(|line| jump_to_label(line, "break L", "L")),
        (line(), 0_u32..4).prop_map(|(line, levels)| jump_by_levels(line, "break k", levels)),
        (line(), vec(select(keys), 0..3))
            .prop_map(|(line, candidates)| call(line, "f(…)").candidates(candidates)),
    ];
    leaf.prop_recursive(4, 48, 4, |inner| {
        let many = || vec(inner.clone(), 0..4);
        prop_oneof![
            many().prop_map(block),
            many().prop_map(neutral_claiming),
            many().prop_map(|nodes| grouping().holds(nodes)),
            (line(), many(), many())
                .prop_map(|(line, header, body)| lambda(line).header(header).body(body)),
            (line(), many(), many(), else_shape(inner.clone()))
                .prop_map(|(line, header, then, otherwise)| otherwise
                    .complete(if_(line).header(header).then(then))),
            (line(), many(), many(), many()).prop_map(|(line, header, then, otherwise)| {
                ternary(line).header(header).then(then).otherwise(otherwise)
            }),
            (line(), many(), many())
                .prop_map(|(line, header, cases)| switch(line).header(header).cases(cases)),
            (line(), many(), many(), option::of((line(), many()))).prop_map(
                |(line, header, body, otherwise)| {
                    let a_loop = loop_("for", line).header(header).body(body);
                    match otherwise {
                        Some((line, branch)) => a_loop.else_clause(line, branch),
                        None => a_loop,
                    }
                }
            ),
            (
                many(),
                vec((line(), many()), 0..3),
                option::of((line(), many()))
            )
                .prop_map(|(protected, catches, otherwise)| {
                    let caught = catches
                        .into_iter()
                        .fold(try_(protected), |a_try, (line, body)| {
                            a_try.catch(line, body)
                        });
                    match otherwise {
                        Some((line, branch)) => caught.else_clause(line, branch),
                        None => caught,
                    }
                }),
            (vec(connective(), 1..3), vec(inner.clone(), 1..4))
                .prop_map(|(operators, operands)| logical(operators, operands)),
            inner.prop_map(parens),
        ]
    })
    .boxed()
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

fn else_shape(inner: BoxedStrategy<Node>) -> impl Strategy<Value = ElseShape> {
    prop_oneof![
        Just(ElseShape::None),
        (line(), vec(inner.clone(), 0..3)).prop_map(|(line, nodes)| ElseShape::Block(line, nodes)),
        (line(), vec(inner.clone(), 1..3)).prop_map(|(line, nodes)| ElseShape::Bare(line, nodes)),
        inner.prop_map(|node| ElseShape::Elif(Box::new(node))),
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

/// Wraps the `target`-th region that neutral code may wrap, counting from `region`, in a block.
fn wrap_region(region: &mut Vec<Node>, wrappable: bool, target: &mut usize) -> bool {
    if wrappable {
        if *target == 0 {
            let nodes = std::mem::take(region);
            region.push(block(nodes));
            return true;
        }
        *target -= 1;
    }
    region.iter_mut().any(|node| {
        node.regions_mut()
            .into_iter()
            .any(|(wrappable, inner)| wrap_region(inner, wrappable, target))
    })
}

/// Wraps the `target`-th operand of a logical expression, counting from `node`, in parentheses.
fn parenthesize_operand(node: &mut Node, target: &mut usize) -> bool {
    if matches!(node.kind, Kind::Logical { .. }) && parenthesize_own_operand(node, target) {
        return true;
    }
    node.regions_mut().into_iter().any(|(_, region)| {
        region
            .iter_mut()
            .any(|inner| parenthesize_operand(inner, target))
    })
}

/// Wraps the `target`-th of this logical expression's own operands, if it has that many.
fn parenthesize_own_operand(node: &mut Node, target: &mut usize) -> bool {
    let Some(operand) = node.rest.get_mut(*target) else {
        *target -= node.rest.len();
        return false;
    };
    *operand = parens(std::mem::replace(operand, code()));
    true
}

fn forget_ambiguous_candidates(node: &mut Node) {
    let distinct: HashSet<&String> = node.candidates.iter().collect();
    if distinct.len() > 1 {
        node.candidates.clear();
    }
    for (_, region) in node.regions_mut() {
        region.iter_mut().for_each(forget_ambiguous_candidates);
    }
}

/// Scores without their reported names, which name the groupings around each function.
fn unnamed(scores: &[FunctionScore]) -> Vec<(u32, u32, Vec<Evidence>)> {
    scores
        .iter()
        .map(|s| (s.line, s.score, s.evidence.clone()))
        .collect()
}
