//! The limits that keep scoring cheap: how deep functions may nest inside a scored function
//! before it isn't scored, and how many functions leading back to each other get a cycle traced
//! through them.

use super::super::builder::*;
use super::super::expect::*;
use crate::code_complexity::cognitive::outline::Outline;
use crate::code_complexity::cognitive::score::{CYCLE_TRACING_LIMIT, FUNCTION_NESTING_LIMIT};

#[test]
fn scores_function_whose_functions_nest_exactly_to_the_limit() {
    let outline = file([function(1, "f").body([nested_lambdas(limit(), if_(limit() + 2))])]);

    assert_scores(&outline, [format!("f @1: {}", limit() + 1).as_str()]);
}

#[test]
fn reports_function_whose_functions_nest_past_the_limit_as_not_scored_beside_its_neighbors() {
    let outline = file([
        function(1, "f").body([nested_lambdas(limit() + 1, code())]),
        function(400, "g").body([if_(401)]),
    ]);

    assert_scores(&outline, ["g @400: 1", &nested_too_deep("f @1")]);
}

#[test]
fn charges_no_cycle_through_a_function_inside_one_that_isnt_scored() {
    let outline = file([
        function(1, "f").body([
            lambda(2).key("h").calling([(3, "g")]),
            nested_lambdas(limit() + 1, code()),
        ]),
        function(400, "g").calling([(401, "h")]),
    ]);

    assert_scores(&outline, ["g @400: 0", &nested_too_deep("f @1")]);
}

#[test]
fn traces_cycle_through_a_ring_of_as_many_functions_as_the_cycle_limit() {
    let outline = ring(CYCLE_TRACING_LIMIT);

    let cycle: Vec<String> = (0..CYCLE_TRACING_LIMIT)
        .chain([0])
        .map(|i| format!("f{i} @{}", ring_line(i)))
        .collect();
    let traced = format!("2 fundamental +1 f1(…) ({})", cycle.join(" → "));
    assert_function_evidence(&outline, "f0", [traced.as_str()]);
}

#[test]
fn charges_function_of_a_ring_past_the_cycle_limit_with_the_call_its_cycle_starts_with() {
    let outline = ring(CYCLE_TRACING_LIMIT + 1);

    assert_function_evidence(
        &outline,
        "f0",
        ["2 fundamental +1 f1(…) (f0 @1 → f1 @4 → … → f0 @1)"],
    );
}

#[test]
fn traces_call_of_a_function_to_itself_in_a_ring_past_the_cycle_limit() {
    let f0 = function(1, "f0").calling([(2, "f0"), (3, "f1")]);
    let ring = ring_functions(CYCLE_TRACING_LIMIT + 1).skip(1);
    let outline = file(std::iter::once(f0).chain(ring));

    assert_function_evidence(&outline, "f0", ["2 fundamental +1 f0(…) (f0 @1 → f0 @1)"]);
}

#[test]
fn charges_each_function_of_a_ring_of_a_hundred_thousand_functions_once() {
    let size = 100_000;
    let outline = ring(size);

    let charged_once = scored(&outline).iter().filter(|f| f.score == 1).count();
    assert_eq!(charged_once, size);
}

/// `depth` lambdas, from line 2 down, each holding the next, the innermost holding `inner`.
fn nested_lambdas(depth: u32, inner: Node) -> Node {
    (2..depth + 2)
        .rev()
        .fold(inner, |held, line| lambda(line).body([held]))
}

/// How the function written `name @line` is reported when its functions nest past the limit.
fn nested_too_deep(function: &str) -> String {
    format!("{function}: not scored (functions nested deeper than {FUNCTION_NESTING_LIMIT} levels)")
}

fn limit() -> u32 {
    u32::try_from(FUNCTION_NESTING_LIMIT).expect("the limit is a line count")
}

/// The outline of a file holding the ring of `size` functions.
fn ring(size: usize) -> Outline {
    file(ring_functions(size))
}

/// `size` functions, `f0` onwards, each calling the next one and the last calling `f0`.
fn ring_functions(size: usize) -> impl Iterator<Item = Node> {
    (0..size).map(move |i| {
        let next = format!("f{}", (i + 1) % size);
        function(ring_line(i), &format!("f{i}")).calling([(ring_line(i) + 1, next.as_str())])
    })
}

/// The line the ring's `i`th function is written on, its call on the next one.
fn ring_line(i: usize) -> u32 {
    u32::try_from(3 * i + 1).expect("the ring fits in a file's lines")
}
