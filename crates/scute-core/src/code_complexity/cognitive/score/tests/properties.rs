//! Properties every score keeps, checked on generated outlines.

use proptest::prelude::*;
use proptest::sample::Index;

use super::builder::*;
use super::expect::scored;
use super::generate::{file_items, line, spread_positions};
use super::nesting_model::{Charged, structure_depths};
use super::paths::{Path, Slot, element_at, elements, for_each_region, region_at, regions};
use crate::code_complexity::cognitive::kind::Kind;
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
    fn lists_each_nesting_entry_right_after_its_structure(items in file_items("f")) {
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
    fn keeps_each_function_score_when_another_function_of_the_file_gains_a_conditional(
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
        spread_positions(&mut changed);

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
fn structures_charged(scores: &[FunctionScore]) -> Vec<Charged> {
    scores
        .iter()
        .flat_map(|function| {
            let evidence = &function.evidence;
            (0..evidence.len())
                .filter(|&i| evidence[i].increment == Increment::Structure)
                .map(|i| Charged {
                    line: evidence[i].line,
                    label: evidence[i].label.to_string(),
                    depth: nesting_after(evidence, i),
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
