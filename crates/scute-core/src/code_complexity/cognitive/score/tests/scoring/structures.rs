//! Structures: what each one costs, what it governs, and where its header sits.

use test_case::test_case;

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn charges_conditional_at_depth_zero_one_structural_increment() {
    let outline = file([function(1, "check").body([if_(2)])]);

    assert_evidence(&outline, ["2 structural +1 if"]);
}

#[test]
fn charges_conditional_in_a_branch_a_nesting_increment_naming_that_branch() {
    let outline = file([function(1, "check").body([if_(2).then([if_(3)])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 structural +1 if",
            "3 nesting +1 if (if branch 'if')",
        ],
    );
}

#[test_case(loop_(2, "while").body([if_(3)]), &["2 structural +1 while"], "loop body 'while'" ; "a loop's body")]
#[test_case(ternary(2).then([if_(3)]), &["2 structural +1 ?"], "ternary then-branch '?'" ; "a ternary's then-branch")]
#[test_case(ternary(2).otherwise([if_(3)]), &["2 structural +1 ?"], "ternary else-branch '?'" ; "a ternary's else-branch")]
#[test_case(switch(2).cases([if_(3)]), &["2 structural +1 switch"], "switch cases 'switch'" ; "a switch's cases")]
#[test_case(try_([]).catch(2, [if_(3)]), &["2 structural +1 catch"], "catch body 'catch'" ; "a catch's body")]
#[test_case(if_(1).else_if(2, if_(2).then([if_(3)])), &["1 structural +1 if", "2 hybrid +1 else if"], "else-if branch 'else if'" ; "an else-if's branch")]
#[test_case(if_(1).else_block(2, [if_(3)]), &["1 structural +1 if", "2 hybrid +1 else"], "else branch 'else'" ; "a chain's else")]
#[test_case(loop_(1, "for").else_clause(2, [if_(3)]), &["1 structural +1 for", "2 hybrid +1 else"], "else branch 'else'" ; "a loop's else")]
#[test_case(try_([]).else_clause(2, [if_(3)]), &["2 hybrid +1 else"], "else branch 'else'" ; "a try's else")]
fn nests_what_a_region_holds_one_level_deeper(code: Node, opened_by: &[&str], level: &str) {
    let outline = file([function(1, "f").body([code])]);

    let nested = [
        "3 structural +1 if".to_owned(),
        format!("3 nesting +1 if ({level})"),
    ];
    let expected: Vec<String> = opened_by
        .iter()
        .map(|&entry| entry.to_owned())
        .chain(nested)
        .collect();
    assert_eq!(function_evidence(&outline, "f"), expected);
}

#[test_case(loop_(2, "while"), "while" ; "a loop's control")]
#[test_case(ternary(2), "?" ; "a ternary's condition")]
#[test_case(switch(2), "switch" ; "a switch's subject")]
#[test_case(conditional(2, "if"), "if" ; "a conditional's condition")]
fn keeps_header_at_the_structures_own_level(structure: Node, word: &str) {
    let outline = file([function(1, "f").body([if_(1).then([structure.header([if_((2, 10))])])])]);

    assert_evidence(
        &outline,
        [
            "1 structural +1 if",
            &format!("2 structural +1 {word}"),
            &format!("2 nesting +1 {word} (if branch 'if')"),
            "2 structural +1 if",
            "2 nesting +1 if (if branch 'if')",
        ],
    );
}

#[test]
fn keeps_protected_and_finally_blocks_at_the_try_level() {
    let outline = file([function(1, "close").body([try_([block([if_(2)])])
        .catch(3, [])
        .finally([block([if_(4)])])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 structural +1 catch",
            "4 structural +1 if",
        ],
    );
}
