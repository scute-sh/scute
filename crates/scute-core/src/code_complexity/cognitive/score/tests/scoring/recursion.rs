//! Recursion: which calls link, which functions are on a cycle, and what each is charged.

use super::super::builder::*;
use super::super::expect::*;

#[test]
fn charges_recursive_function_once_at_its_first_call_that_closes_the_cycle() {
    let outline = file([function("fib", 1).calling([(2, "fib"), (3, "fib")])]);

    assert_evidence(&outline, ["2 fundamental +1 fib(…) (fib @1 → fib @1)"]);
}

#[test]
fn charges_each_function_of_an_indirect_cycle_once() {
    let outline = file([
        function("isEven", 1).calling([(2, "isOdd")]),
        function("isOdd", 4).calling([(5, "isEven")]),
    ]);

    assert_function_evidence(
        &outline,
        "isEven",
        ["2 fundamental +1 isOdd(…) (isEven @1 → isOdd @4 → isEven @1)"],
    );
    assert_function_evidence(
        &outline,
        "isOdd",
        ["5 fundamental +1 isEven(…) (isOdd @4 → isEven @1 → isOdd @4)"],
    );
}

#[test]
fn charges_function_on_several_cycles_once() {
    let outline = file([
        function("a", 1).calling([(2, "a"), (3, "b")]),
        function("b", 5).calling([(6, "a")]),
    ]);

    assert_function_evidence(&outline, "a", ["2 fundamental +1 a(…) (a @1 → a @1)"]);
}

#[test]
fn charges_recursion_at_the_first_call_that_leads_back_not_the_first_call() {
    let outline = file([
        function("f", 1).calling([(2, "helper"), (3, "f")]),
        function("helper", 5),
    ]);

    assert_function_evidence(&outline, "f", ["3 fundamental +1 f(…) (f @1 → f @1)"]);
}

#[test]
fn names_the_shortest_way_back_through_the_first_call_that_leads_back() {
    let outline = file([
        function("a", 1).calling([(2, "b")]),
        function("b", 4).calling([(5, "c"), (6, "a")]),
        function("c", 8).calling([(9, "a")]),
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
        function("a", 1).calling([(2, "b")]),
        function("b", 4).calling([(5, "c"), (6, "d")]),
        function("c", 8).calling([(9, "a")]),
        function("d", 11).calling([(12, "a")]),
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
        file([named_grouping("Cart", 1).holds([function("total", 2).calling([(3, "total")])])]);

    assert_function_evidence(
        &outline,
        "Cart > total",
        ["3 fundamental +1 total(…) (total @2 → total @2)"],
    );
}

#[test]
fn makes_a_call_inside_a_nested_function_a_call_of_every_function_enclosing_it() {
    let outline = file([function("walk", 1).body([lambda(2).calling([(2, "walk")])])]);

    assert_evidence(&outline, ["2 fundamental +1 walk(…) (walk @1 → walk @1)"]);
}

#[test]
fn charges_cycle_of_a_nested_function_to_its_scored_function() {
    let outline = file([function("outer", 1).body([
        function("go", 2).calling([(2, "go")]),
        call(3, "go(…)").candidates(["go"]),
    ])]);

    assert_evidence(&outline, ["2 fundamental +1 go(…) (go @2 → go @2)"]);
}

#[test]
fn charges_a_scored_function_for_each_of_its_functions_on_a_cycle() {
    // function outer() { const go = () => { go(); outer(); }; }
    let go = lambda(2).key("go").calling([(3, "go"), (4, "outer")]);
    let outline = file([function("outer", 1).body([go])]);

    assert_evidence(
        &outline,
        [
            "3 fundamental +1 go(…) (lambda @2 → lambda @2)",
            "3 fundamental +1 go(…) (outer @1 → lambda @2 → outer @1)",
        ],
    );
}

#[test]
fn links_call_that_lists_its_only_candidate_twice() {
    let outline = file([function("fib", 1).body([call(2, "fib(…)").candidates(["fib", "fib"])])]);

    assert_evidence(&outline, ["2 fundamental +1 fib(…) (fib @1 → fib @1)"]);
}

#[test]
fn links_no_call_that_has_several_candidates() {
    let outline = file([
        function("append", 1).body([call(1, "append(…)").candidates(["append", "append2"])]),
        function("append", 2).key("append2"),
    ]);

    assert_scores(&outline, ["append @1: 0", "append @2: 0"]);
}

#[test]
fn links_no_call_without_candidates() {
    // isOdd is in another file: the call names no function of this one.
    let outline = file([function("isEven", 1).body([call(2, "isOdd(…)")])]);

    assert_scores(&outline, ["isEven @1: 0"]);
}

#[test]
fn links_no_call_made_outside_every_function() {
    let outline = file([function("main", 1), call(3, "main(…)").candidates(["main"])]);

    assert_scores(&outline, ["main @1: 0"]);
}
