//! What's written around each function and grouping, and the name and line a scored function
//! is reported at. Each name and the marks it could be confused with sit on different lines, so
//! the reported line shows which one was picked.

use super::builder::*;
use super::expect::*;

#[test]
fn reports_function_bound_to_a_name_by_that_name_where_it_is_written() {
    // const walk =
    //   (n) => …
    let outline = file([arrow(2).bound(1, "walk")]);

    assert_scores(&outline, ["walk @1: 0"]);
}

#[test]
fn prefers_the_bound_name_over_the_declared_one() {
    // res.send =
    //   function send(body) { … }
    let outline = file([function(2, "send").bound(1, "res.send")]);

    assert_scores(&outline, ["res.send @1: 0"]);
}

#[test]
fn names_first_function_argument_of_a_bound_call_after_the_name_the_result_is_bound_to() {
    // export const Button =
    //   React.memo(() => …)
    let outline = file([arrow(2)
        .passed_to(2, "React.memo")
        .result_bound(1, "Button")]);

    assert_scores(&outline, ["Button @1: 0"]);
}

#[test]
fn prefers_the_name_a_call_result_is_bound_to_over_the_declared_name() {
    // const Button =
    //   memo(
    //     function Inner() { … })
    let outline = file([function(3, "Inner")
        .passed_to(2, "memo")
        .result_bound(1, "Button")]);

    assert_scores(&outline, ["Button @1: 0"]);
}

#[test]
fn names_later_function_argument_of_a_bound_call_after_the_callee() {
    // const List =
    //   React.memo((p) => …,
    //     (a, b) => …)
    let outline = file([arrow(3)
        .passed_to(2, "React.memo")
        .position(1)
        .result_bound(1, "List")]);

    assert_scores(&outline, ["React.memo @2: 0"]);
}

#[test]
fn prefers_the_bound_name_over_the_name_a_call_result_is_bound_to() {
    // const Wrapped = memo(
    //   render = () => …)
    let outline = file([arrow(2)
        .bound(2, "render")
        .passed_to(1, "memo")
        .result_bound(1, "Wrapped")]);

    assert_scores(&outline, ["render @2: 0"]);
}

#[test]
fn prefers_the_declared_name_over_the_call_a_function_is_passed_to() {
    // it('works',
    //   function named() { … })
    let outline = file([function(2, "named")
        .passed_to(1, "it")
        .first_string("works")]);

    assert_scores(&outline, ["named @2: 0"]);
}

#[test]
fn names_function_passed_to_a_call_after_the_callee_and_its_first_string_argument() {
    // it(
    //   'renders',
    //   () => …)
    let outline = file([arrow(3).passed_to(1, "it").first_string("renders")]);

    assert_scores(&outline, ["it 'renders' @1: 0"]);
}

#[test]
fn names_function_passed_to_a_call_without_string_argument_after_the_callee_alone() {
    // items.forEach(
    //   function (i) { … })
    let outline = file([anonymous(2, "function").passed_to(1, "items.forEach")]);

    assert_scores(&outline, ["items.forEach @1: 0"]);
}

#[test]
fn names_function_passed_to_an_object_creation_after_the_creation() {
    // new Promise(
    //   (resolve) => …)
    let outline = file([arrow(2).passed_to(1, "new Promise")]);

    assert_scores(&outline, ["new Promise @1: 0"]);
}

#[test]
fn names_function_passed_to_a_callee_that_is_no_chain_of_names_by_its_label() {
    // describe.each(table)('x',
    //   () => …)
    let outline = file([arrow(2).passed_to_unnamed_callee().first_string("x")]);

    assert_scores(&outline, ["arrow @2: 0"]);
}

#[test]
fn prefixes_reported_name_with_the_named_groupings_around_it_outermost_first() {
    // describe('app', () => {
    //   describe('menu', () => {
    //     it('renders',
    //       () => …)
    //   })
    // })
    let test = arrow(4).passed_to(3, "it").first_string("renders");
    let menu = grouping()
        .passed_to(2, "describe")
        .first_string("menu")
        .holds([test]);
    let outline = file([grouping()
        .passed_to(1, "describe")
        .first_string("app")
        .holds([menu])]);

    assert_scores(
        &outline,
        ["describe 'app' > describe 'menu' > it 'renders' @3: 0"],
    );
}

#[test]
fn reports_function_nothing_names_by_its_label_after_the_named_groupings_around_it() {
    // describe('app', () => {
    //   describe.each(table)('x', () => …)
    // })
    let outline = file([grouping()
        .passed_to(1, "describe")
        .first_string("app")
        .holds([arrow(2).passed_to_unnamed_callee()])]);

    assert_scores(&outline, ["describe 'app' > arrow @2: 0"]);
}

#[test]
fn names_function_after_the_bound_call_result_inside_its_class() {
    // class Users {
    //   static final Comparator<User> BY_AGE =
    //     Comparator.comparing(
    //       u -> …);
    // }
    let lambda = lambda(4)
        .passed_to(3, "Comparator.comparing")
        .result_bound(2, "BY_AGE");
    let outline = file([named_grouping(1, "Users").holds([lambda])]);

    assert_scores(&outline, ["Users > BY_AGE @2: 0"]);
}

#[test]
fn names_method_after_its_class_and_its_declared_name() {
    // class Cart {
    //   total() { … }
    // }
    let outline = file([named_grouping(1, "Cart").holds([function(2, "total")])]);

    assert_scores(&outline, ["Cart > total @2: 0"]);
}

#[test]
fn leaves_groupings_without_a_name_out_of_the_reported_name() {
    // module Widgets {
    //   (function () {
    //     bar.myFun = function () { … }
    //   })()
    // }
    let outline = file([named_grouping(1, "Widgets")
        .holds([grouping().holds([anonymous(3, "function").bound(3, "bar.myFun")])])]);

    assert_scores(&outline, ["Widgets > bar.myFun @3: 0"]);
}

#[test]
fn reports_functions_named_at_the_same_call_in_the_order_they_start() {
    // p.then(ok => { if (a) {} },
    //   err => { if (b) {} if (c) {} })
    let ok = arrow((1, 7)).passed_to(1, "p.then").body([if_((1, 16))]);
    let err = arrow(2)
        .passed_to(1, "p.then")
        .position(1)
        .body([if_((2, 9)), if_((2, 20))]);
    let outline = file([err, ok]);

    assert_scores(&outline, ["p.then @1: 1", "p.then @1: 2"]);
}
