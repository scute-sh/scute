//! The model's stress tests S1 to S13, as outlines. Lines are local to each snippet, and each
//! test expects the model's table and predictions for its snippet.

use super::builder::*;
use super::expect::*;
use crate::code_complexity::cognitive::kind::{Connective, Operator};
use crate::code_complexity::cognitive::outline::{Mark, Outline};
use test_case::test_case;

/// A conjunction spelled `label`: `and`, a boolean `&`.
fn word(at: impl Into<At>, label: &str) -> Operator<Mark> {
    operator(at, label, Connective::Conjunction)
}

#[test]
fn nests_chained_ternaries_strictly() {
    // S1
    let t3 = ternary(4)
        .header([code()])
        .then([code()])
        .otherwise([code()]);
    let t2 = ternary(3).header([code()]).then([code()]).otherwise([t3]);
    let t1 = ternary(2).header([code()]).then([code()]).otherwise([t2]);
    let outline = file([function("label", 1).body([block([t1])])]);

    assert_scores(&outline, ["label @1: 6"]);
    assert_evidence(
        &outline,
        [
            "2 R6 structural +1 ?",
            "3 R6 structural +1 ?",
            "3 R6 nesting +1 ? (ternary else-branch @2)",
            "4 R6 structural +1 ?",
            "4 R6 nesting +2 ? (ternary else-branch @2 › ternary else-branch @3)",
        ],
    );
}

#[test]
fn keeps_ternary_in_another_ones_condition_at_its_level_and_nests_one_in_a_branch() {
    // S1's predictions: (a ? b : c) ? d : e is 2, a ? (b ? x : y) : z is 3.
    let in_condition = ternary((1, 12))
        .header([parens(ternary((1, 3)).then([code()]).otherwise([code()]))])
        .then([code()])
        .otherwise([code()]);
    let in_branch = ternary((2, 2))
        .header([code()])
        .then([parens(ternary((2, 7)).then([code()]).otherwise([code()]))])
        .otherwise([code()]);
    let outline = file([
        function("condition", 1).body([in_condition]),
        function("branch", 2).body([in_branch]),
    ]);

    assert_scores(&outline, ["condition @1: 2", "branch @2: 3"]);
}

#[test]
fn charges_switch_once_whatever_falls_through() {
    // S2
    let condition = logical([and((8, 12))], [code(), code()]);
    let cases = [
        code(),
        code(),
        code(),
        code(),
        if_(8).header([condition]).then([jump_without_target()]),
        jump_without_target(),
        code(),
        jump_to_label(12, "goto done", "done"),
    ];
    let outline = file([function("route", 1).body([
        loop_("for", 2)
            .header([code(), code(), code()])
            .body([block([switch(3).header([code()]).cases(cases)])]),
        block([code()]),
    ])]);

    assert_scores(&outline, ["route @1: 8"]);
    assert_evidence(
        &outline,
        [
            "2 R6 structural +1 for",
            "3 R6 structural +1 switch",
            "3 R6 nesting +1 switch (loop body @2)",
            "8 R6 structural +1 if",
            "8 R6 nesting +2 if (loop body @2 › switch cases @3)",
            "8 R8 fundamental +1 && (conjunction)",
            "12 R11 fundamental +1 goto done (label done)",
        ],
    );
}

#[test]
fn keeps_protected_and_finally_blocks_at_the_try_level() {
    // S3
    let closing = try_([block([code()])]).catch(9, [block([])]);
    let outline = file([function("close", 1).body([try_([block([if_(3)
        .header([code()])
        .then([code()])])])
    .catch(
        4,
        [block([if_(5)
            .header([code()])
            .then([jump_without_target()])])],
    )
    .finally([block([if_(7).header([code()]).then([block([closing])])])])])]);

    assert_scores(&outline, ["close @1: 7"]);
    assert_evidence(
        &outline,
        [
            "3 R6 structural +1 if",
            "4 R6 structural +1 catch",
            "5 R6 structural +1 if",
            "5 R6 nesting +1 if (catch body @4)",
            "7 R6 structural +1 if",
            "9 R6 structural +1 catch",
            "9 R6 nesting +1 catch (if branch @7)",
        ],
    );
}

#[test]
fn nests_each_function_inside_a_function_and_no_grouping() {
    // S4: a lambda, a lambda in it, and a local class whose method is enclosed by the first.
    let later = lambda(4)
        .bound(4, "later")
        .body([block([if_(5).header([code()]).then([code()])])]);
    let local =
        named_grouping("Local", 7)
            .holds([function("run", 8)
                .body([block([loop_("while", 9).header([code()]).body([code()])])])]);
    let outline = file([function("outer", 1).body([
        if_(2).header([code()]).then([jump_without_target()]),
        block([lambda(3)
            .header([code()])
            .body([block([block([code(), later]), local])])]),
    ])]);

    assert_scores(&outline, ["outer @1: 7"]);
    assert_evidence(
        &outline,
        [
            "2 R6 structural +1 if",
            "5 R6 structural +1 if",
            "5 R6 nesting +2 if (function body @3 › function body @4)",
            "9 R6 structural +1 while",
            "9 R6 nesting +2 while (function body @3 › function body @8)",
        ],
    );
}

#[test]
fn adds_no_level_for_a_function_in_a_groupings_role_inside_a_function() {
    // S4's Python variant: `middle` plays a grouping's role (given).
    let middle = named_grouping("middle", 3).holds([
        function("inner", 4).body([if_(5).header([code()]).then([code()])]),
        jump_without_target(),
    ]);
    let outline = file([function("outer", 1).body([code(), middle, jump_without_target()])]);

    assert_scores(&outline, ["outer @1: 2"]);
    assert_evidence(
        &outline,
        [
            "5 R6 structural +1 if",
            "5 R6 nesting +1 if (function body @4)",
        ],
    );
}

#[test]
fn charges_labelled_jumps_without_nesting() {
    // S5
    let skip = if_(5)
        .header([code()])
        .then([jump_to_label((5, 30), "continue rows", "rows")]);
    let hit = if_(6).header([code()]).then([block([
        code(),
        jump_to_label((6, 40), "break rows", "rows"),
    ])]);
    let rows = loop_("for", 3)
        .header([code()])
        .body([block([loop_("for", 4)
            .header([code()])
            .body([block([skip, hit])])])]);
    let outline = file([function("find", 1).body([code(), block([rows]), jump_without_target()])]);

    assert_scores(&outline, ["find @1: 11"]);
    assert_evidence(
        &outline,
        [
            "3 R6 structural +1 for",
            "4 R6 structural +1 for",
            "4 R6 nesting +1 for (loop body @3)",
            "5 R6 structural +1 if",
            "5 R6 nesting +2 if (loop body @3 › loop body @4)",
            "5 R11 fundamental +1 continue rows (label rows)",
            "6 R6 structural +1 if",
            "6 R6 nesting +2 if (loop body @3 › loop body @4)",
            "6 R11 fundamental +1 break rows (label rows)",
        ],
    );
}

#[test]
fn charges_jump_out_of_a_labelled_block_like_any_labelled_jump() {
    // S5's prediction: blk: { if (x) break blk; }
    let outline = file([function("f", 1).body([block([if_(1)
        .header([code()])
        .then([jump_to_label((1, 20), "break blk", "blk")])])])]);

    assert_scores(&outline, ["f @1: 2"]);
}

#[test]
fn charges_each_function_of_a_mutual_recursion_once() {
    // S6: the recursive calls are operands of logical expressions and still count.
    let is_even = function("isEven", 1).body([block([logical(
        [or((2, 14))],
        [code(), call((2, 17), "isOdd(…)").candidates(["isOdd"])],
    )])]);
    let is_odd = function("isOdd", 4).body([block([logical(
        [and((5, 14))],
        [code(), call((5, 17), "isEven(…)").candidates(["isEven"])],
    )])]);
    let outline = file([is_even, is_odd]);

    assert_scores(&outline, ["isEven @1: 2", "isOdd @4: 2"]);
    assert_function_evidence(
        &outline,
        "isEven",
        [
            "2 R8 fundamental +1 || (disjunction)",
            "2 R12 fundamental +1 isOdd(…) (isEven @1 > isOdd @4 > isEven @1)",
        ],
    );
    assert_function_evidence(
        &outline,
        "isOdd",
        [
            "5 R8 fundamental +1 && (conjunction)",
            "5 R12 fundamental +1 isEven(…) (isOdd @4 > isEven @1 > isOdd @4)",
        ],
    );
}

#[test]
fn charges_function_on_a_cycle_once_however_many_cycles_it_is_on() {
    // S6's predictions: a function calling itself twice and on a cycle with another, and a
    // three-way cycle.
    let outline = file([
        function("a", 1).body([
            call(2, "a(…)").candidates(["a"]),
            call(3, "b(…)").candidates(["b"]),
            call(4, "a(…)").candidates(["a"]),
        ]),
        function("b", 6).body([call(7, "a(…)").candidates(["a"])]),
        function("x", 10).body([call(11, "y(…)").candidates(["y"])]),
        function("y", 13).body([call(14, "z(…)").candidates(["z"])]),
        function("z", 16).body([call(17, "x(…)").candidates(["x"])]),
    ]);

    assert_scores(
        &outline,
        ["a @1: 1", "b @6: 1", "x @10: 1", "y @13: 1", "z @16: 1"],
    );
    assert_function_evidence(&outline, "a", ["2 R12 fundamental +1 a(…) (a @1 > a @1)"]);
    assert_function_evidence(
        &outline,
        "y",
        ["14 R12 fundamental +1 z(…) (y @13 > z @16 > x @10 > y @13)"],
    );
}

#[test]
fn charges_function_that_recurses_through_a_lambda_but_not_the_lambda() {
    // S6's prediction: walk(n) { n.kids.forEach(k -> walk(k)); }
    let outline = file([function("walk", 1).body([block([
        code(),
        lambda((1, 30))
            .key("k -> walk(k)")
            .body([call((1, 35), "walk(…)").candidates(["walk"])]),
    ])])]);

    assert_evidence(
        &outline,
        ["1 R12 fundamental +1 walk(…) (walk @1 > walk @1)"],
    );
}

#[test]
fn scores_else_if_condition_at_the_chain_level_and_else_block_content_nested() {
    // S7
    let outline = pick(|clause| clause.else_block(5, [if_(6).header([code()]).then([block([])])]));

    assert_scores(&outline, ["pick @1: 10"]);
    assert_evidence(
        &outline,
        [
            "2 R6 structural +1 for",
            "3 R6 structural +1 if",
            "3 R6 nesting +1 if (loop body @2)",
            "4 R7 hybrid +1 else if",
            "4 R6 structural +1 ?",
            "4 R6 nesting +1 ? (loop body @2)",
            "5 R7 hybrid +1 else",
            "6 R6 structural +1 if",
            "6 R6 nesting +2 if (loop body @2 › else branch @5)",
        ],
    );
}

#[test]
fn scores_else_if_in_place_of_else_block_holding_if_at_7() {
    // S7's prediction: lines 5-7 as `} else if (a == b) { }`.
    let outline = pick(|clause| clause.else_if(5, if_(5).header([code()]).then([block([])])));

    assert_scores(&outline, ["pick @1: 7"]);
}

/// S7's `pick`, its else-if clause at line 4 completed by `ending`.
fn pick(ending: impl FnOnce(Node) -> Node) -> Outline {
    let condition = ternary((4, 20))
        .header([code()])
        .then([code()])
        .otherwise([code()]);
    let else_if = ending(if_(4).header([condition]).then([block([])]));
    let chain = if_(3)
        .header([code()])
        .then([block([])])
        .else_if(4, else_if);
    file([function("pick", 1).body([loop_("for", 2).body([block([chain])])])])
}

// S8: each expression is the body of a function.
// (a && b) && c
#[test_case(
    logical([and((1, 10))], [parens(pair(and((1, 3)))), code()]),
    1 ; "continues_run_through_grouping_parentheses"
)]
// a && (b || c) && d
#[test_case(
    logical([and((1, 15))], [logical([and((1, 2))], [code(), parens(pair(or((1, 8))))]), code()]),
    3 ; "cuts_runs_around_a_parenthesized_disjunction"
)]
// a && !(b && c) && d
#[test_case(
    logical([and((1, 16))], [logical([and((1, 2))], [code(), negation(pair(and((1, 9))))]), code()]),
    2 ; "keeps_conjunction_run_around_a_negated_group"
)]
// a || !(b && c) || d
#[test_case(
    logical([or((1, 16))], [logical([or((1, 2))], [code(), negation(pair(and((1, 9))))]), code()]),
    2 ; "keeps_disjunction_run_around_a_negated_group"
)]
// a == (b && c) && d
#[test_case(
    logical([and((1, 15))], [block([code(), parens(pair(and((1, 8))))]), code()]),
    2 ; "starts_new_expression_inside_a_comparison"
)]
// f(a && b) && c
#[test_case(
    logical([and((1, 11))], [block([code(), pair(and((1, 4)))]), code()]),
    2 ; "starts_new_expression_inside_a_call_argument"
)]
// a ?? b || c, read as a ?? (b || c)
#[test_case(block([code(), pair(or((1, 9)))]), 1 ; "charges_nothing_for_a_null_safe_operator")]
// ok && (x ? y : z)
#[test_case(
    logical([and((1, 3))], [code(), parens(ternary((1, 9)).header([code()]).then([code()]).otherwise([code()]))]),
    2 ; "scores_ternary_operand_beside_the_run"
)]
// ok && xs.any(x -> x.p || x.q)
#[test_case(
    logical([and((1, 3))], [code(), block([code(), lambda((1, 14)).body([pair(or((1, 24)))])])]),
    2 ; "starts_new_expression_inside_a_lambda"
)]
// a & b && c, on booleans
#[test_case(
    logical([and((1, 6))], [pair(word((1, 2), "&")), code()]),
    1 ; "runs_boolean_and_with_conjunctions"
)]
// a ^ b || c, on booleans
#[test_case(
    logical([or((1, 6))], [pair(xor((1, 2))), code()]),
    2 ; "cuts_runs_between_exclusive_or_and_disjunction"
)]
// flags | mask, on integers
#[test_case(block([code(), code()]), 0 ; "charges_nothing_for_a_bitwise_operator")]
// x ||= y && z
#[test_case(
    block([code(), pair(and((1, 8)))]),
    1 ; "charges_only_the_run_in_a_logical_assignment_value"
)]
fn bounds_logical_expressions_by_their_operands(expression: Node, expected: u32) {
    let outline = file([function("f", 1).body([expression])]);

    assert_scores(&outline, [format!("f @1: {expected}").as_str()]);
}

fn pair(operator: Operator<Mark>) -> Node {
    logical([operator], [code(), code()])
}

/// `!(…)`: a negation is neutral, an operand boundary.
fn negation(inner: Node) -> Node {
    block([parens(inner)])
}

#[test]
fn charges_nothing_for_code_around_functions() {
    // S9: the `#if` and the field initializer lie outside every function.
    let level = block([ternary((2, 40))
        .header([logical([and((2, 30))], [code(), code()])])
        .then([code()])
        .otherwise([code()])]);
    let trace = function("trace", 3)
        .header([code()])
        .body([if_(4).header([code()]).then([code()])]);
    let outline = file([conditional(1, "#if").then([level, trace])]);

    assert_scores(&outline, ["trace @3: 1"]);
    assert_evidence(&outline, ["4 R6 structural +1 if"]);
}

#[test]
fn scores_faux_methods_of_a_faux_class_on_their_own() {
    // S10: `Widget` plays a grouping's role (given), so its `||` run earns nothing.
    let outline = file([named_grouping("Widget", 1).holds(widget_members())]);

    assert_scores(
        &outline,
        ["Widget > this.show @3: 1", "Widget > this.hide @6: 1"],
    );
}

#[test]
fn scores_faux_class_with_logic_of_its_own_as_one_function() {
    // S10's prediction: with an extra `if` among its statements, `Widget` is a function.
    let mut members = widget_members();
    members.push(if_(9).header([code()]).then([code()]));
    let outline = file([function("Widget", 1).body(members)]);

    assert_scores(&outline, ["Widget @1: 6"]);
}

fn widget_members() -> Vec<Node> {
    vec![
        block([logical([or((2, 22))], [code(), code()])]),
        anonymous((3, 14), "function")
            .bound(3, "this.show")
            .body([if_(4).header([code()]).then([code()])]),
        anonymous((6, 14), "function").bound(6, "this.hide").body([
            if_(7)
                .header([block([code()])])
                .then([jump_without_target()]),
            code(),
        ]),
    ]
}

#[test]
fn charges_else_of_a_loop_and_of_a_try_at_their_own_level() {
    // S11
    let search = loop_("for", 2)
        .header([code()])
        .body([if_(3).header([code()]).then([jump_without_target()])])
        .else_clause(5, [if_(6).header([code()]).then([jump_without_target()])]);
    let load = try_([code()])
        .catch_written(10, "except", [jump_without_target()])
        .else_clause(
            12,
            [block([logical(
                [operator((13, 20), "or", Connective::Disjunction)],
                [code(), code()],
            )])],
        );
    let outline = file([function("lookup", 1).body([search, load])]);

    assert_scores(&outline, ["lookup @1: 9"]);
    assert_evidence(
        &outline,
        [
            "2 R6 structural +1 for",
            "3 R6 structural +1 if",
            "3 R6 nesting +1 if (loop body @2)",
            "5 R7 hybrid +1 else",
            "6 R6 structural +1 if",
            "6 R6 nesting +1 if (else branch @5)",
            "10 R6 structural +1 except",
            "12 R7 hybrid +1 else",
            "13 R8 fundamental +1 or (disjunction)",
        ],
    );
}

#[test]
fn scores_comprehension_parts_as_the_loops_and_conditional_they_are() {
    // S12: each `for` part is a loop whose body holds the parts after it and the produced
    // element; the comprehension claims only its first part.
    let filter = if_(5)
        .header([logical([word((5, 20), "and")], [code(), code()])])
        .then([code()]);
    let comprehension =
        neutral_claiming([loop_("for", 3)
            .header([code()])
            .body([loop_("for", 4).header([code()]).body([filter])])]);
    let outline = file([function("positives", 1).body([block([comprehension])])]);

    assert_scores(&outline, ["positives @1: 7"]);
    assert_evidence(
        &outline,
        [
            "3 R6 structural +1 for",
            "4 R6 structural +1 for",
            "4 R6 nesting +1 for (loop body @3)",
            "5 R6 structural +1 if",
            "5 R6 nesting +2 if (loop body @3 › loop body @4)",
            "5 R8 fundamental +1 and (conjunction)",
        ],
    );
}

#[test]
fn scores_each_test_of_a_suite_on_its_own_under_its_suite_path() {
    // S13: the callbacks at lines 1 and 10 play a grouping's role (given).
    let outline = file([grouping()
        .passed_to(1, "describe")
        .first_string("cart")
        .holds(suite_members())]);

    assert_scores(
        &outline,
        [
            "describe 'cart' > beforeEach @4: 0",
            "describe 'cart' > it 'adds an item' @7: 2",
            "describe 'cart' > describe 'checkout' > it 'pays' @11: 3",
        ],
    );
    assert_function_evidence(
        &outline,
        "describe 'cart' > describe 'checkout' > it 'pays'",
        [
            "12 R6 structural +1 for",
            "13 R6 structural +1 if",
            "13 R6 nesting +1 if (loop body @12)",
        ],
    );
}

#[test]
fn scores_suite_with_logic_of_its_own_as_one_function_summing_its_tests() {
    // S13's first variant: a ternary at the outer callback's top level makes it a function.
    let mut members = suite_members();
    members[0] = block([ternary((2, 30))
        .header([code()])
        .then([code()])
        .otherwise([code()])]);
    let outline = file([arrow((1, 16))
        .passed_to(1, "describe")
        .first_string("cart")
        .body([block(members)])]);

    assert_scores(&outline, ["describe 'cart' @1: 9"]);
}

#[test]
fn scores_suite_that_does_work_of_its_own_as_one_function_summing_its_tests() {
    // S13's second variant: `setupServer();` at line 2 makes the outer callback a function.
    let mut members = suite_members();
    members[0] = block([code()]);
    let outline = file([arrow((1, 16))
        .passed_to(1, "describe")
        .first_string("cart")
        .body([block(members)])]);

    assert_scores(&outline, ["describe 'cart' @1: 8"]);
}

fn suite_members() -> Vec<Node> {
    let adds = arrow((7, 24))
        .passed_to(7, "it")
        .first_string("adds an item")
        .body([block([if_(8)
            .header([logical([and((8, 18))], [code(), code()])])
            .then([code()])])]);
    let pays = arrow((11, 16))
        .passed_to(11, "it")
        .first_string("pays")
        .body([block([loop_("for", 12)
            .header([code()])
            .body([block([if_(13).header([code()]).then([code()])])])])]);
    let checkout = grouping()
        .passed_to(10, "describe")
        .first_string("checkout")
        .holds([pays]);
    vec![
        block([code()]),
        block([code()]),
        arrow((4, 15))
            .passed_to(4, "beforeEach")
            .body([block([code()])]),
        adds,
        checkout,
    ]
}
