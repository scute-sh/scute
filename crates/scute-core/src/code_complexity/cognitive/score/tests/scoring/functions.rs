//! Functions inside functions: what they add to the function that encloses them.

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn reports_only_the_function_no_function_encloses() {
    let outline = file([function(1, "outer").body([function(2, "inner")])]);

    assert_scores(&outline, ["outer @1: 0"]);
}

#[test]
fn nests_code_of_a_nested_function_one_level_deeper() {
    let outline = file([function(1, "f").body([lambda(2).body([if_(3)])])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "3 nesting +1 if (function body 'lambda')",
        ],
    );
}

#[test]
fn scores_header_of_scored_function_at_depth_zero() {
    let outline = file([function(1, "f").header([if_(1)])]);

    assert_evidence(&outline, ["1 structural +1 if"]);
}

#[test]
fn places_parameters_of_a_nested_function_at_the_level_around_it() {
    let outline = file([function(1, "f").body([lambda(2).header([if_(2)]).body([if_(3)])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 structural +1 if",
            "3 nesting +1 if (function body 'lambda')",
        ],
    );
}

#[test]
fn places_decorators_written_before_a_nested_function_at_the_level_around_it() {
    let outline =
        file([function(1, "f").body([lambda(3).claimed_header([if_(2)]).body([if_(3)])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 structural +1 if",
            "3 nesting +1 if (function body 'lambda')",
        ],
    );
}

#[test]
fn counts_grouping_inside_a_function_in_that_function_without_a_level_of_its_own() {
    // function outer() { if (x) { class Local { mode = a ? b : c; run() { if (y) … } } } }
    let local = grouping().holds([ternary(3), function(4, "run").body([if_(5)])]);
    let outline = file([function(1, "outer").body([if_(2).then([local])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 structural +1 ?",
            "3 nesting +1 ? (if branch 'if')",
            "5 structural +1 if",
            "5 nesting +2 if (if branch 'if' › function body 'function')",
        ],
    );
}

#[test]
fn labels_level_of_a_named_nested_function_with_the_word_for_the_function_not_its_name() {
    // function outer() {
    //   const go =
    //     () => { if (x) {} }
    // }
    let outline = file([function(1, "outer").body([arrow(3).bound(2, "go").body([if_(3)])])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "3 nesting +1 if (function body 'arrow')",
        ],
    );
}
