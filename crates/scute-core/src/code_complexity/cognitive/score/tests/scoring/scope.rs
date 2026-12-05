//! Which functions are scored, and what code outside every function costs.

use test_case::test_case;

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn reports_function_without_code_at_zero_under_its_declared_name() {
    let outline = file([function(3, "walk")]);

    assert_scores(&outline, ["walk @3: 0"]);
}

#[test_case(if_(1) ; "a conditional")]
#[test_case(pair(or(1)) ; "a run of logical operators")]
#[test_case(jump_to_label(1, "continue OUT", "OUT") ; "a jump to a label")]
fn charges_nobody_for_code_outside_every_function(code: Node) {
    let outline = file([code, function(2, "trace")]);

    assert_scores(&outline, ["trace @2: 0"]);
}

#[test]
fn adds_no_level_for_conditional_outside_every_function() {
    // #if DEBUG
    //   function trace() { if (verbose) … }
    let condition = code();
    let outline = file([if_(1)
        .header([condition])
        .then([function(2, "trace").body([if_(3)])])]);

    assert_evidence(&outline, ["3 structural +1 if"]);
}

#[test]
fn scores_each_function_of_a_grouping_outside_every_function_on_its_own() {
    let outline = file([grouping().holds([
        function(1, "show").body([if_(2)]),
        function(4, "hide").body([if_(5)]),
    ])]);

    assert_scores(&outline, ["show @1: 1", "hide @4: 1"]);
}

#[test]
fn charges_nobody_for_the_code_of_a_grouping_outside_every_function() {
    // class Config { mode = debug ? 'verbose' : 'quiet'; load() {} }
    let config = named_grouping(1, "Config").holds([ternary(2), function(3, "load")]);
    let outline = file([config]);

    assert_scores(&outline, ["Config > load @3: 0"]);
}
