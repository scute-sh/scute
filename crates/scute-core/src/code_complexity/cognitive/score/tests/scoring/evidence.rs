//! The evidence and score of a scored function, and the order functions come in.

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn reports_scored_functions_in_source_order_whatever_the_outline_order() {
    let outline = file([try_([function("a", 2)])
        .catch(3, [function("b", 4)])
        .finally([function("c", 6)])]);

    assert_scores(&outline, ["a @2: 0", "b @4: 0", "c @6: 0"]);
}

#[test]
fn lists_evidence_in_source_order_whatever_the_outline_order() {
    // The `finally` block comes before the catch clause in the outline.
    let outline = file([function("close", 1).body([try_([block([if_(3)])])
        .catch(4, [])
        .finally([block([if_(7)])])])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "4 structural +1 catch",
            "7 structural +1 if",
        ],
    );
}

#[test]
fn sums_a_functions_evidence_into_its_score() {
    let outline = file([function("f", 1).body([if_(2).then([if_(3)])])]);

    assert_scores(&outline, ["f @1: 3"]);
}
