//! Jumps: which ones cost, and what a jump carries.

use test_case::test_case;

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn charges_jump_to_a_label_one_fundamental_increment_and_nothing_for_its_depth() {
    let outline = file([
        function(1, "find").body([loop_(2, "for").body([jump_to_label(3, "continue OUT", "OUT")])]),
    ]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 for",
            "3 fundamental +1 continue OUT (label OUT)",
        ],
    );
}

#[test_case(0, 0 ; "costs nothing across no level")]
#[test_case(1, 0 ; "costs nothing across one level")]
#[test_case(2, 1 ; "costs one across two levels")]
#[test_case(3, 1 ; "costs one across three levels")]
fn charges_jump_by_levels_only_across_two_levels_or_more(levels: u32, cost: u32) {
    let outline = file([function(1, "scan").body([jump_by_levels(2, "break", levels)])]);

    assert_scores(&outline, [format!("scan @1: {cost}").as_str()]);
}

#[test]
fn names_the_levels_a_jump_crosses_in_its_entry() {
    let outline = file([function(1, "scan").body([jump_by_levels(2, "break 2", 2)])]);

    assert_evidence(&outline, ["2 fundamental +1 break 2 (2 levels)"]);
}

#[test]
fn scores_value_a_jump_carries_as_code_at_the_jump_level() {
    // break 'outer if ready { 1 } else { 2 }
    let value = if_((3, 20)).else_block((3, 40), []);
    let jump = jump_to_label(3, "break 'outer", "outer").carrying([value]);
    let outline = file([function(1, "find").body([loop_(2, "loop").body([jump])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 loop",
            "3 fundamental +1 break 'outer (label outer)",
            "3 structural +1 if",
            "3 nesting +1 if (loop body 'loop')",
            "3 hybrid +1 else",
        ],
    );
}
