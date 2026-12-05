//! Conditional chains: when an else continues the chain as an else-if, and what an else costs.

use test_case::test_case;

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn joins_lone_conditional_of_an_else_without_block_to_the_chain_as_else_if() {
    let outline = file([function(1, "f").body([if_(2).else_if(3, if_(3))])]);

    assert_evidence(&outline, ["2 structural +1 if", "3 hybrid +1 else if"]);
}

#[test]
fn places_else_if_condition_at_the_chain_level() {
    // for (;;) { if (a) {} else if (b ? c : d) {} }
    let condition = ternary((3, 10)).then([code()]).otherwise([code()]);
    let chain = if_(2).else_if(3, if_(3).header([condition]));
    let outline = file([function(1, "f").body([loop_(1, "for").body([chain])])]);

    assert_evidence(
        &outline,
        [
            "1 structural +1 for",
            "2 structural +1 if",
            "2 nesting +1 if (loop body 'for')",
            "3 hybrid +1 else if",
            "3 structural +1 ?",
            "3 nesting +1 ? (loop body 'for')",
        ],
    );
}

#[test]
fn labels_else_if_spelled_with_one_keyword_by_that_keyword() {
    let outline = file([function(1, "f").body([if_(2).elif(conditional(3, "elif"))])]);

    assert_evidence(&outline, ["2 structural +1 if", "3 hybrid +1 elif"]);
}

#[test]
fn charges_else_one_increment_whatever_its_depth() {
    let outline = file([function(1, "f").body([if_(2).then([if_(3).else_block(4, [])])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 structural +1 if",
            "3 nesting +1 if (if branch 'if')",
            "4 hybrid +1 else",
        ],
    );
}

// else { if (x) {} }
#[test_case(if_(2).else_block_holding(3, if_(4)) ; "the else is written as a block")]
// else label: if (x) {}
#[test_case(if_(2).else_(3, [block([if_(4)])]) ; "neutral code wraps the conditional")]
fn keeps_lone_conditional_of_an_else_nested_in_the_else_when_anything_surrounds_it(chain: Node) {
    let outline = file([function(1, "f").body([chain])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 hybrid +1 else",
            "4 structural +1 if",
            "4 nesting +1 if (else branch 'else')",
        ],
    );
}

#[test]
fn closes_chain_with_else_clause_when_else_holds_a_conditional_and_more() {
    let outline = file([function(1, "f").body([if_(2).else_(3, [if_((3, 5)), code()])])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 hybrid +1 else",
            "3 structural +1 if",
            "3 nesting +1 if (else branch 'else')",
        ],
    );
}

#[test]
fn locates_else_clause_without_keyword_of_its_own_at_the_clause_it_closes() {
    // No language writes an else part that has no keyword and holds more than a lone
    // conditional. It still scores, at the keyword of the chain's last clause, the `elif`.
    let last = conditional(3, "elif").elif(block([if_(4)]));
    let outline = file([function(1, "f").body([if_(2).elif(last)])]);

    assert_evidence(
        &outline,
        [
            "2 structural +1 if",
            "3 hybrid +1 elif",
            "3 hybrid +1 elif",
            "4 structural +1 if",
            "4 nesting +1 if (else branch 'elif')",
        ],
    );
}
