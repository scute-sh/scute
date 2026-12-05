//! Logical expressions: runs of like operators, and the operands between them.

use test_case::test_case;

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn charges_run_of_like_operators_once_at_its_first_operator() {
    // a &&
    //   b && c
    let outline = file([function(1, "f").body([operators([and((2, 4)), and((3, 4))])])]);

    assert_evidence(&outline, ["2 fundamental +1 && (conjunction)"]);
}

#[test]
fn cuts_runs_by_source_order_whatever_the_precedence() {
    // a && b || c && d, where && binds tighter: (a && b) || (c && d)
    let expression = logical([or((2, 7))], [pair(and((2, 2))), pair(and((3, 2)))]);
    let outline = file([function(1, "f").body([expression])]);

    assert_evidence(
        &outline,
        [
            "2 fundamental +1 && (conjunction)",
            "2 fundamental +1 || (disjunction)",
            "3 fundamental +1 && (conjunction)",
        ],
    );
}

#[test]
fn continues_run_through_parentheses_that_only_group() {
    // (a && b) && c
    let a_and_b = parens(pair(and((2, 3))));
    let outline = file([function(1, "f").body([logical([and((2, 10))], [a_and_b, code()])])]);

    assert_evidence(&outline, ["2 fundamental +1 && (conjunction)"]);
}

#[test]
fn runs_operators_by_connective_whatever_their_spelling() {
    // a & b && c ^ d, on booleans
    let a_and_b = pair(conjunction_spelled((2, 2), "&"));
    let a_and_b_and_c = logical([and((2, 6))], [a_and_b, code()]);
    let outline = file([function(1, "f").body([logical([xor((2, 11))], [a_and_b_and_c, code()])])]);

    assert_evidence(
        &outline,
        [
            "2 fundamental +1 & (conjunction)",
            "2 fundamental +1 ^ (exclusive-or)",
        ],
    );
}

#[test]
fn starts_new_runs_inside_a_negated_group_without_breaking_the_run_around_it() {
    // a && !(b && c) && d
    let negated = negation(pair(and((2, 10))));
    let outline = file([function(1, "f").body([logical(
        [and((2, 18))],
        [logical([and((2, 2))], [code(), negated]), code()],
    )])]);

    assert_evidence(
        &outline,
        [
            "2 fundamental +1 && (conjunction)",
            "2 fundamental +1 && (conjunction)",
        ],
    );
}

#[test]
fn scores_structure_used_as_operand_at_the_level_around_the_expression() {
    // if (x) { ok && (y ? a : b) }
    let operand = parens(ternary((3, 12)));
    let outline =
        file([function(1, "f").body([if_(2).then([logical([and((3, 5))], [code(), operand])])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 fundamental +1 && (conjunction)",
            "3 structural +1 ?",
            "3 nesting +1 ? (if branch 'if')",
        ],
    );
}

// f(a && b) && c
#[test_case(block([code(), pair(and((2, 4)))]) ; "a call argument")]
// (a && b) == c && d
#[test_case(block([parens(pair(and((2, 4)))), code()]) ; "a comparison")]
// xs.any(x -> x.p && x.q) && d
#[test_case(block([code(), lambda((2, 4)).passed_to((2, 0), "xs.any").body([pair(and((2, 8)))])]) ; "a function argument")]
fn scores_expression_inside_an_operand_as_an_expression_of_its_own(operand: Node) {
    let outline = file([function(1, "f").body([logical([and((2, 20))], [operand, code()])])]);

    assert_scores(&outline, ["f @1: 2"]);
}

#[test]
fn opens_the_level_of_a_function_used_as_an_operand() {
    // xs.any(x -> {
    //   if (x.p) …
    // }) && d
    let any = lambda((2, 8)).passed_to((2, 0), "xs.any").body([if_(3)]);
    let outline =
        file([function(1, "f").body([logical([and((4, 3))], [block([code(), any]), code()])])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "3 nesting +1 if (function body 'lambda')",
            "4 fundamental +1 && (conjunction)",
        ],
    );
}

#[test]
fn ends_a_run_at_parentheses_holding_neutral_code_such_as_a_null_safe_operator() {
    // x || (a ?? b || c), which C# reads as x || (a ?? (b || c)): the null-safe operator is
    // neutral code, so the run inside it is a run of its own
    let null_safe = block([code(), pair(or((3, 9)))]);
    let outline =
        file([function(1, "f").body([logical([or((2, 3))], [code(), parens(null_safe)])])]);

    assert_evidence(
        &outline,
        [
            "2 fundamental +1 || (disjunction)",
            "3 fundamental +1 || (disjunction)",
        ],
    );
}
