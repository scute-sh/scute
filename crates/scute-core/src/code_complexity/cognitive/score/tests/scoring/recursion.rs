//! Recursion: which calls link, which functions are on a cycle, and what each is charged.

use test_case::test_case;

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn charges_recursive_function_once_at_its_first_call_that_closes_the_cycle() {
    let outline = file([function(1, "fib").calling([(2, "fib"), (3, "fib")])]);

    assert_evidence(&outline, ["2 fundamental +1 fib(…) (fib @1 → fib @1)"]);
}

#[test]
fn charges_each_function_of_a_three_way_cycle_once() {
    let outline = file([
        function(1, "a").calling([(2, "b")]),
        function(4, "b").calling([(5, "c")]),
        function(7, "c").calling([(8, "a")]),
    ]);

    assert_function_evidence(
        &outline,
        "a",
        ["2 fundamental +1 b(…) (a @1 → b @4 → c @7 → a @1)"],
    );
    assert_function_evidence(
        &outline,
        "b",
        ["5 fundamental +1 c(…) (b @4 → c @7 → a @1 → b @4)"],
    );
    assert_function_evidence(
        &outline,
        "c",
        ["8 fundamental +1 a(…) (c @7 → a @1 → b @4 → c @7)"],
    );
}

#[test]
fn links_calls_written_as_operands_of_a_logical_expression() {
    // function isEven(n) { return n == 0 || isOdd(n - 1); }
    // function isOdd(n) { return n != 0 && isEven(n - 1); }
    let is_odd = call((2, 17), "isOdd(…)").candidates(["isOdd"]);
    let is_even = call((5, 17), "isEven(…)").candidates(["isEven"]);
    let outline = file([
        function(1, "isEven").body([logical([or((2, 14))], [code(), is_odd])]),
        function(4, "isOdd").body([logical([and((5, 14))], [code(), is_even])]),
    ]);

    assert_scores(&outline, ["isEven @1: 2", "isOdd @4: 2"]);
    assert_function_evidence(
        &outline,
        "isEven",
        [
            "2 fundamental +1 || (disjunction)",
            "2 fundamental +1 isOdd(…) (isEven @1 → isOdd @4 → isEven @1)",
        ],
    );
}

#[test]
fn charges_function_on_several_cycles_once() {
    let outline = file([
        function(1, "a").calling([(2, "a"), (3, "b")]),
        function(5, "b").calling([(6, "a")]),
    ]);

    assert_function_evidence(&outline, "a", ["2 fundamental +1 a(…) (a @1 → a @1)"]);
}

#[test]
fn charges_recursion_at_the_first_call_that_leads_back_not_the_first_call() {
    let outline = file([
        function(1, "f").calling([(2, "helper"), (3, "f")]),
        function(5, "helper"),
    ]);

    assert_function_evidence(&outline, "f", ["3 fundamental +1 f(…) (f @1 → f @1)"]);
}

#[test]
fn names_the_shortest_way_back_through_the_first_call_that_leads_back() {
    let outline = file([
        function(1, "a").calling([(2, "b")]),
        function(4, "b").calling([(5, "c"), (6, "a")]),
        function(8, "c").calling([(9, "a")]),
    ]);

    assert_function_evidence(
        &outline,
        "a",
        ["2 fundamental +1 b(…) (a @1 → b @4 → a @1)"],
    );
}

#[test]
fn breaks_a_tie_between_equally_short_ways_back_by_source_order() {
    let outline = file([
        function(1, "a").calling([(2, "b")]),
        function(4, "b").calling([(5, "c"), (6, "d")]),
        function(8, "c").calling([(9, "a")]),
        function(11, "d").calling([(12, "a")]),
    ]);

    assert_function_evidence(
        &outline,
        "a",
        ["2 fundamental +1 b(…) (a @1 → b @4 → c @8 → a @1)"],
    );
}

#[test]
fn names_functions_of_a_cycle_by_their_own_names_without_their_groupings() {
    let outline =
        file([named_grouping(1, "Cart").holds([function(2, "total").calling([(3, "total")])])]);

    assert_function_evidence(
        &outline,
        "Cart > total",
        ["3 fundamental +1 total(…) (total @2 → total @2)"],
    );
}

#[test_case(|f: Node, call| f.header([call]) ; "its plain header, such as a default value")]
#[test_case(|f: Node, call| f.claimed_header([call]) ; "the header it claims, such as a decorator")]
fn makes_a_call_in_a_functions_header_a_call_of_that_function(header: fn(Node, Node) -> Node) {
    // function walk(depth = walk(0)) {}
    let walk = header(
        function(1, "walk"),
        call((1, 23), "walk(…)").candidates(["walk"]),
    );
    let outline = file([walk]);

    assert_evidence(&outline, ["1 fundamental +1 walk(…) (walk @1 → walk @1)"]);
}

#[test]
fn makes_a_call_inside_a_nested_function_a_call_of_every_function_enclosing_it() {
    let outline = file([function(1, "walk").body([lambda(2).calling([(2, "walk")])])]);

    assert_evidence(&outline, ["2 fundamental +1 walk(…) (walk @1 → walk @1)"]);
}

#[test]
fn charges_cycle_of_a_nested_function_to_its_scored_function() {
    let outline = file([function(1, "outer").body([
        function(2, "go").calling([(2, "go")]),
        call(3, "go(…)").candidates(["go"]),
    ])]);

    assert_evidence(&outline, ["2 fundamental +1 go(…) (go @2 → go @2)"]);
}

#[test]
fn charges_a_scored_function_for_each_of_its_functions_on_a_cycle() {
    // function outer() { const go = () => { go(); outer(); }; }
    let go = lambda(2)
        .bound(2, "go")
        .key("go")
        .calling([(3, "go"), (4, "outer")]);
    let outline = file([function(1, "outer").body([go])]);

    assert_evidence(
        &outline,
        [
            "3 fundamental +1 go(…) (go @2 → go @2)",
            "3 fundamental +1 go(…) (outer @1 → go @2 → outer @1)",
        ],
    );
}

#[test]
fn links_call_that_lists_its_only_candidate_twice() {
    let outline = file([function(1, "fib").body([call(2, "fib(…)").candidates(["fib", "fib"])])]);

    assert_evidence(&outline, ["2 fundamental +1 fib(…) (fib @1 → fib @1)"]);
}

#[test]
fn links_no_call_that_has_several_candidates() {
    let outline = file([
        function(1, "append").body([call(1, "append(…)").candidates(["append", "append2"])]),
        function(2, "append").key("append2"),
    ]);

    assert_scores(&outline, ["append @1: 0", "append @2: 0"]);
}

#[test]
fn links_no_call_without_candidates_even_one_spelling_the_callers_name() {
    // function render() { this.child.render(); }: the language finds no candidate for it.
    let outline = file([function(1, "render").body([call(2, "render(…)")])]);

    assert_scores(&outline, ["render @1: 0"]);
}

#[test]
fn links_no_call_made_outside_every_function() {
    let outline = file([function(1, "main"), call(3, "main(…)").candidates(["main"])]);

    assert_scores(&outline, ["main @1: 0"]);
}
