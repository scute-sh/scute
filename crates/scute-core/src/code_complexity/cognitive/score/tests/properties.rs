//! Properties every score keeps, checked on generated outlines. Marks sit at random lines, so
//! outlines come in every source order, and calls name functions of their own file.

use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::Index;

use super::builder::*;
use super::expect::scored;
use super::nesting_model::structure_depths;
use super::paths::{
    Path, Slot, element_at, elements, for_each_node, for_each_region, marks_mut, region_at, regions,
};
use crate::code_complexity::cognitive::kind::{Kind, Operator};
use crate::code_complexity::cognitive::outline::Mark;
use crate::code_complexity::cognitive::score::{Evidence, FunctionScore, Increment};

proptest! {
    #[test]
    fn keeps_scores_whatever_neutral_code_wraps_a_code_region(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let mut wrapped = items.clone();
        let code_regions: Vec<Path> = regions(&wrapped)
            .into_iter()
            .filter(|(slot, _)| *slot == Slot::Code)
            .map(|(_, path)| path)
            .collect();

        let region = region_at(&mut wrapped, pick.get::<Path>(&code_regions));
        let code = std::mem::take(region);
        region.push(block(code));

        prop_assert_eq!(scored(&file(wrapped)), scored(&file(items)));
    }

    #[test]
    fn keeps_scores_whatever_parentheses_wrap_an_element_outside_an_else_part(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let wrapped = change_one(&items, pick, |slot, _| slot != Slot::ElsePart, parenthesize);

        prop_assert_eq!(scored(&file(wrapped.expect("every file holds code"))), scored(&file(items)));
    }

    #[test]
    fn keeps_scores_without_parentheses_that_only_group(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let grouping_parentheses = |slot, node: &Node| {
            slot != Slot::ElsePart && matches!(node.kind, Kind::Parentheses) && node.rest.len() == 1
        };
        let unwrapped = change_one(&items, pick, grouping_parentheses, |element| {
            *element = element.rest.pop().expect("parentheses around one element");
        });
        prop_assume!(unwrapped.is_some());

        prop_assert_eq!(scored(&file(unwrapped.expect("parentheses"))), scored(&file(items)));
    }

    #[test]
    fn keeps_scores_whatever_order_each_region_holds_its_children_in(
        items in file_items("f"),
        turn in 0_usize..8,
    ) {
        let mut reordered = items.clone();

        for_each_region(&mut reordered, &mut |region| {
            region.reverse();
            let len = region.len().max(1);
            region.rotate_left(turn % len);
        });

        prop_assert_eq!(scored(&file(reordered)), scored(&file(items)));
    }

    #[test]
    fn reads_operators_in_source_order_whatever_order_an_element_lists_them(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let several_operators = |_, node: &Node| {
            matches!(&node.kind, Kind::Logical(logical) if logical.operators.len() > 1)
        };
        let reordered = change_one(&items, pick, several_operators, |element| {
            if let Kind::Logical(logical) = &mut element.kind {
                logical.operators.reverse();
            }
        });
        prop_assume!(reordered.is_some());

        prop_assert_eq!(scored(&file(reordered.expect("an expression"))), scored(&file(items)));
    }

    #[test]
    fn keeps_function_scores_whatever_grouping_holds_a_top_level_function(
        items in file_items("f"),
        pick in any::<Index>(),
        named in any::<bool>(),
    ) {
        let k = pick_top_level(&items, pick, |node| matches!(node.kind, Kind::Function(_)));
        prop_assume!(k.is_some());
        let mut grouped = items.clone();

        let k = k.expect("a top-level function");
        let around = if named { named_grouping(1, "Around") } else { grouping() };
        grouped[k] = around.holds([grouped[k].clone()]);

        prop_assert_eq!(unnamed(&scored(&file(grouped))), unnamed(&scored(&file(items))));
    }

    #[test]
    fn keeps_function_scores_without_the_top_level_grouping_around_them(
        items in file_items("f"),
        pick in any::<Index>(),
    ) {
        let k = pick_top_level(&items, pick, |node| matches!(node.kind, Kind::Grouping(_)));
        prop_assume!(k.is_some());
        let mut released = items.clone();

        let k = k.expect("a top-level grouping");
        let held = released.remove(k).rest;
        released.splice(k..k, held);

        prop_assert_eq!(unnamed(&scored(&file(released))), unnamed(&scored(&file(items))));
    }

    #[test]
    fn charges_each_structure_one_nesting_increment_per_level_around_it(items in file_items("f")) {
        let scores = scored(&file(items.clone()));

        let mut charged = structures_charged(&scores);
        charged.sort();

        prop_assert_eq!(charged, structure_depths(&items));
    }

    #[test]
    fn lists_each_nesting_entry_right_after_its_structures(items in file_items("f")) {
        let scores = scored(&file(items));

        for evidence in scores.iter().map(|function| &function.evidence) {
            for (i, entry) in evidence.iter().enumerate() {
                if let Increment::Nesting(_) = &entry.increment {
                    let structure = i.checked_sub(1).map(|before| &evidence[before]);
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
    fn keeps_each_function_score_whatever_code_another_function_of_the_file_holds(
        items in file_items("f"),
        pick in any::<Index>(),
        line in line(),
    ) {
        let k = pick_top_level(&items, pick, |node| {
            matches!(&node.kind, Kind::Function(function) if function.naming.declared.is_some())
        });
        prop_assume!(k.is_some());
        let mut changed = items.clone();
        let k = k.expect("a declared top-level function");
        let name = changed[k].key.clone().expect("a top-level function has a key");

        changed[k] = changed[k].clone().body([if_(line)]);

        let others = |scores: Vec<FunctionScore>| {
            scores.into_iter().filter(|s| s.name.to_string() != name).collect::<Vec<_>>()
        };
        prop_assert_eq!(others(scored(&file(changed))), others(scored(&file(items))));
    }

    #[test]
    fn scores_functions_of_unrelated_files_the_same_together_as_apart(
        first in file_items("a"),
        second in file_items("b"),
    ) {
        let mut apart = scored(&file(first.clone()));
        apart.extend(scored(&file(second.clone())));

        let mut together = scored(&file(first.into_iter().chain(second)));

        together.sort_by_key(|function| format!("{function:?}"));
        apart.sort_by_key(|function| format!("{function:?}"));
        prop_assert_eq!(together, apart);
    }
}

/// Each structure entry of the scores, with the line, words and depth it's charged at.
fn structures_charged(scores: &[FunctionScore]) -> Vec<(u32, String, usize)> {
    scores
        .iter()
        .flat_map(|function| {
            let evidence = &function.evidence;
            (0..evidence.len())
                .filter(|&i| evidence[i].increment == Increment::Structure)
                .map(|i| {
                    (
                        evidence[i].line,
                        evidence[i].label.to_string(),
                        nesting_after(evidence, i),
                    )
                })
        })
        .collect()
}

/// How many levels the entry after `i` counts, when it's a nesting entry.
fn nesting_after(evidence: &[Evidence], i: usize) -> usize {
    match evidence.get(i + 1).map(|next| &next.increment) {
        Some(Increment::Nesting(levels)) => levels.len(),
        _ => 0,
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
            spread_positions(&mut items);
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
        let function = function(self.line, key).header(self.header).body(self.body);
        if self.grouped {
            named_grouping(self.line, "Group").holds([function])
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
        let a_loop = loop_(line, "for").header(header).body(body);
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

/// Gives every mark of the file a position of its own, keeping its line, as no two tokens of a
/// source share a position.
fn spread_positions(items: &mut [Node]) {
    let mut next = 0;
    for_each_node(items, &mut |node| {
        for mark in marks_mut(node) {
            mark.at.byte = mark.at.line as usize * 1_000_000 + next;
            next += 1;
        }
    });
}

/// Keys every nested function, then turns each call's candidate slots into the keys of the
/// file's functions.
fn link_calls(items: &mut [Node], prefix: &str) {
    let mut keys = vec![];
    for_each_node(items, &mut |node| {
        if matches!(node.kind, Kind::Function(_)) {
            let nested = format!("{prefix}n{}", keys.len());
            keys.push(node.key.get_or_insert(nested).clone());
        }
    });
    for_each_node(items, &mut |node| {
        if let Kind::Call(call) = &mut node.kind {
            call.candidates
                .iter_mut()
                .for_each(|slot| resolve_slot(slot, &keys));
        }
    });
}

fn resolve_slot(slot: &mut String, keys: &[String]) {
    let index: usize = slot.parse().expect("a generated candidate is a slot");
    slot.clone_from(&keys[index % keys.len()]);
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
    keep: impl Fn(Slot, &Node) -> bool,
    change: impl FnOnce(&mut Node),
) -> Option<Vec<Node>> {
    let mut changed = items.to_vec();
    let places = elements(&changed, keep);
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
fn unnamed(scores: &[FunctionScore]) -> Vec<(u32, u64, Vec<Evidence>)> {
    scores
        .iter()
        .map(|s| (s.line, s.score, s.evidence.clone()))
        .collect()
}
