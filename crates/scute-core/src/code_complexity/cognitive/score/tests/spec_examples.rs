//! The worked examples of the Cognitive Complexity spec, as outlines, each expecting the
//! increments and the total the spec gives. Two depart from it, and say so: `myMethod2` under
//! `#if DEBUG`, where the spec charges the `#if` to the method, and the COBOL example, which the
//! spec gives without a total and whose else-ifs it calls structural. Each example's lines
//! count from 1 at its first line. Where the spec says a function only stands in for a grouping,
//! the outline makes it one.

use test_case::test_case;

use super::builder::*;
use super::expect::*;

#[test]
fn scores_the_spec_sum_of_primes_example_at_7() {
    // The `OUT:` label is neutral code.
    let outline = file([function(1, "sumOfPrimes").body([
        code(),
        block([loop_(3, "for").header([code()]).body([block([
            loop_(4, "for").header([code()]).body([block([if_(5)
                .header([code()])
                .then([block([jump_to_label(6, "continue OUT", "OUT")])])])]),
            code(),
        ])])]),
        jump_without_target(),
    ])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 for",
            "4 structural +1 for",
            "4 nesting +1 for (loop body 'for')",
            "5 structural +1 if",
            "5 nesting +2 if (loop body 'for' › loop body 'for')",
            "6 fundamental +1 continue OUT (label OUT)",
        ],
    );
    assert_scores(&outline, ["sumOfPrimes @1: 7"]);
}

#[test]
fn scores_the_spec_get_words_example_at_1() {
    let case = || block([jump_without_target()]);
    let outline = file([
        function(1, "getWords").body([switch(2).header([code()]).cases([
            case(),
            case(),
            case(),
            case(),
        ])]),
    ]);

    assert_evidence(&outline, ["2 structural +1 switch"]);
    assert_scores(&outline, ["getWords @1: 1"]);
}

#[test]
fn scores_the_spec_null_check_at_1_and_its_null_safe_form_at_0() {
    // Each snippet is the body of a function.
    let outline = file([
        function(1, "longhand").body([code(), if_(2).header([code()]).then([block([code()])])]),
        function(1, "shorthand").body([block([code(), block([code()])])]),
    ]);

    assert_function_evidence(&outline, "longhand", ["2 structural +1 if"]);
    assert_function_evidence(&outline, "shorthand", []);
    assert_scores(&outline, ["longhand @1: 1", "shorthand @1: 0"]);
}

// The spec's operator pairs: each expression is the body of a function.
// a && b
#[test_case(pair(and((1, 2))), &["1 fundamental +1 && (conjunction)"] ; "one conjunction")]
// a && b && c && d
#[test_case(
    operators([and((1, 2)), and((1, 4)), and((1, 6))]),
    &["1 fundamental +1 && (conjunction)"] ; "three conjunctions"
)]
// a || b
#[test_case(pair(or((1, 2))), &["1 fundamental +1 || (disjunction)"] ; "one disjunction")]
// a || b || c || d
#[test_case(
    operators([or((1, 2)), or((1, 4)), or((1, 6))]),
    &["1 fundamental +1 || (disjunction)"] ; "three disjunctions"
)]
// a || b && c || d, where && binds tighter
#[test_case(
    logical([or((1, 6))], [logical([or((1, 2))], [code(), pair(and((1, 4)))]), code()]),
    &[
        "1 fundamental +1 || (disjunction)",
        "1 fundamental +1 && (conjunction)",
        "1 fundamental +1 || (disjunction)",
    ] ; "disjunctions around a conjunction"
)]
fn scores_the_spec_operator_pairs_one_per_run(expression: Node, expected: &[&str]) {
    let outline = file([function(1, "f").body([expression])]);

    assert_eq!(function_evidence(&outline, "f"), expected);
}

#[test]
fn scores_the_spec_mixed_operators_example_one_run_per_line() {
    // if (a && b && c || d || e && f)
    let a_and_b_and_c = logical(
        [and((2, 9))],
        [logical([and((2, 4))], [code(), code()]), code()],
    );
    let e_and_f = logical([and(4)], [code(), code()]);
    let condition = logical(
        [or((3, 9))],
        [logical([or(3)], [a_and_b_and_c, code()]), e_and_f],
    );
    let outline = file([function(1, "f").body([if_(1).header([condition])])]);

    assert_evidence(
        &outline,
        [
            "1 structural +1 if",
            "2 fundamental +1 && (conjunction)",
            "3 fundamental +1 || (disjunction)",
            "4 fundamental +1 && (conjunction)",
        ],
    );
}

#[test]
fn scores_the_spec_negation_example_as_one_operand_with_runs_of_its_own() {
    // if (a && !(b && c))
    let negated = block([parens(logical([and(3)], [code(), code()]))]);
    let outline =
        file([function(1, "f").body([if_(1).header([logical([and(2)], [code(), negated])])])]);

    assert_evidence(
        &outline,
        [
            "1 structural +1 if",
            "2 fundamental +1 && (conjunction)",
            "3 fundamental +1 && (conjunction)",
        ],
    );
}

#[test]
fn scores_the_spec_my_method_example_at_9() {
    // The `try` is neutral and the `|` of the caught types is a type union.
    let protected = block([if_(3).header([code()]).then([block([loop_(4, "for")
        .header([code(), code(), code()])
        .body([block([loop_(5, "while")
            .header([code()])
            .body([block([])])])])])])]);
    let caught = block([if_(9).header([code()]).then([block([])])]);
    let outline =
        file([function(1, "myMethod").body([try_([protected, code()]).catch(8, [caught])])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "4 structural +1 for",
            "4 nesting +1 for (if branch 'if')",
            "5 structural +1 while",
            "5 nesting +2 while (if branch 'if' › loop body 'for')",
            "8 structural +1 catch",
            "9 structural +1 if",
            "9 nesting +1 if (catch body 'catch')",
        ],
    );
    assert_scores(&outline, ["myMethod @1: 9"]);
}

#[test]
fn scores_the_spec_my_method_2_example_at_2_through_its_lambda() {
    let outline = file([function(1, "myMethod2").body([block([
        code(),
        lambda(2)
            .bound(2, "r")
            .body([block([if_(3).header([code()])])]),
    ])])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "3 nesting +1 if (function body 'lambda')",
        ],
    );
    assert_scores(&outline, ["myMethod2 @1: 2"]);
}

#[test]
fn scores_my_method_2_under_preprocessor_conditional_at_2_where_the_spec_publishes_4() {
    // The `#if` lies outside every function, so it neither charges the method nor nests its
    // code. The spec counts it as a level of the method and charges its `if` to the method.
    let outline = file([conditional(1, "#if")
        .header([code()])
        .then([function(2, "myMethod2").body([block([
            code(),
            lambda(3)
                .bound(3, "r")
                .body([block([if_(4).header([code()])])]),
        ])])])]);

    assert_evidence(
        &outline,
        [
            "4 structural +1 if",
            "4 nesting +1 if (function body 'lambda')",
        ],
    );
    assert_scores(&outline, ["myMethod2 @2: 2"]);
}

#[test]
fn scores_the_spec_cobol_example_reading_an_else_holding_only_an_if_as_else_if() {
    // The spec gives this example without a total, and calls the increments of its else-ifs
    // structural. COBOL's ELSE has no block of its own, so an ELSE holding only an IF is an
    // else-if here like anywhere: a hybrid increment, which comes to 5.
    let condition4 = conditional(9, "IF").header([code()]).then([code()]);
    let condition3 = conditional(7, "IF")
        .header([code()])
        .then([code(), condition4]);
    let condition2 = conditional(4, "IF")
        .header([code()])
        .then([code()])
        .else_written(6, "ELSE", [condition3]);
    let condition1 = conditional(1, "IF")
        .header([code()])
        .then([code()])
        .else_written(3, "ELSE", [condition2]);
    let outline = file([function(1, "paragraph").body([condition1])]);

    assert_evidence(
        &outline,
        [
            "1 structural +1 IF",
            "4 hybrid +1 ELSE IF",
            "7 hybrid +1 ELSE IF",
            "9 structural +1 IF",
            "9 nesting +1 IF (else-if branch 'ELSE IF')",
        ],
    );
    assert_scores(&outline, ["paragraph @1: 5"]);
}

#[test]
fn scores_the_spec_declarative_javascript_example_by_its_inner_function_alone() {
    // The outer function only declares things, so it stands in for a grouping.
    let my_fun = anonymous(4, "function")
        .bound(4, "bar.myFun")
        .body([if_(5).header([code()]).then([code()])]);
    let outline = file([grouping().holds([code(), my_fun])]);

    assert_evidence(&outline, ["5 structural +1 if"]);
    assert_scores(&outline, ["bar.myFun @4: 1"]);
}

#[test]
fn scores_the_spec_non_declarative_javascript_example_with_its_inner_function_nested() {
    // The `if` at its top level is logic, so the outer function is a function.
    let my_fun = anonymous(7, "function")
        .bound(7, "bar.myFun")
        .body([if_(8).header([code()]).then([code()])]);
    let outline = file([anonymous(1, "function").body([
        code(),
        if_(3).header([code()]).then([code()]),
        my_fun,
    ])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "8 structural +1 if",
            "8 nesting +1 if (function body 'function')",
        ],
    );
    assert_scores(&outline, ["function @1: 3"]);
}

#[test]
fn scores_the_spec_python_decorators_example_by_their_inner_functions() {
    // `a_decorator`, `decorator_generator` and `generator` only hold a function and return it,
    // so they stand in for groupings. `not_a_decorator` computes a value first.
    let inner = |line: u32| {
        function(line, "inner")
            .header([code()])
            .body([if_(line + 1).header([code()]).then([code()]), code()])
    };
    let a_decorator =
        named_grouping(1, "a_decorator").holds([code(), inner(2), jump_without_target()]);
    let not_a_decorator = function(8, "not_a_decorator").header([code()]).body([
        code(),
        inner(10),
        jump_without_target(),
    ]);
    let decorator = function(18, "decorator").header([code()]).body([
        if_(19).header([code()]).then([code()]),
        jump_without_target(),
    ]);
    let decorator_generator = named_grouping(16, "decorator_generator").holds([
        named_grouping(17, "generator").holds([code(), decorator, jump_without_target()]),
        jump_without_target(),
    ]);
    let outline = file([a_decorator, not_a_decorator, decorator_generator]);

    assert_function_evidence(&outline, "a_decorator > inner", ["3 structural +1 if"]);
    assert_function_evidence(
        &outline,
        "not_a_decorator",
        [
            "11 structural +1 if",
            "11 nesting +1 if (function body 'function')",
        ],
    );
    assert_function_evidence(
        &outline,
        "decorator_generator > generator > decorator",
        ["19 structural +1 if"],
    );
    assert_scores(
        &outline,
        [
            "a_decorator > inner @2: 1",
            "not_a_decorator @8: 2",
            "decorator_generator > generator > decorator @18: 1",
        ],
    );
}

#[test]
fn scores_the_spec_overridden_symbol_from_example_at_19() {
    // The annotation is header and doesn't move the function.
    let not_static = block([code()]);
    let unknown = if_(18).header([block([code()])]).then([block([code()])]);
    let overriding = if_(17).header([code()]).then([block([unknown])]).else_if(
        21,
        if_(21)
            .header([code()])
            .then([block([jump_without_target()])]),
    );
    let can_override = if_(14).header([code()]).then([block([code(), overriding])]);
    let method_kind = if_(10)
        .header([logical([and(11)], [code(), not_static])])
        .then([block([code(), can_override])]);
    let outline = file([function(2, "overriddenSymbolFrom")
        .header([code(), code()])
        .body([
            if_(3)
                .header([code()])
                .then([block([jump_without_target()])]),
            code(),
            code(),
            loop_(9, "for")
                .header([code(), code()])
                .body([block([method_kind])]),
            if_(28)
                .header([code()])
                .then([block([jump_without_target()])]),
            jump_without_target(),
        ])]);

    assert_evidence(
        &outline,
        [
            "3 structural +1 if",
            "9 structural +1 for",
            "10 structural +1 if",
            "10 nesting +1 if (loop body 'for')",
            "11 fundamental +1 && (conjunction)",
            "14 structural +1 if",
            "14 nesting +2 if (loop body 'for' › if branch 'if')",
            "17 structural +1 if",
            "17 nesting +3 if (loop body 'for' › if branch 'if' › if branch 'if')",
            "18 structural +1 if",
            "18 nesting +4 if (loop body 'for' › if branch 'if' › if branch 'if' › if branch 'if')",
            "21 hybrid +1 else if",
            "28 structural +1 if",
        ],
    );
    assert_scores(&outline, ["overriddenSymbolFrom @2: 19"]);
}

#[test]
fn scores_the_spec_add_version_example_at_35() {
    // `try`, `synchronized`, `break` and every `throw` are neutral.
    let throws = || block([jump_without_target()]);
    let versions = loop_(12, "for")
        .header([code(), code(), code()])
        .body([block([
            code(),
            code(),
            if_(17).header([code()]).then([throws()]),
            if_(20)
                .header([logical([and(21)], [code(), code()])])
                .then([throws()]),
        ])]);
    let synchronized = block([
        code(),
        block([
            if_(7).header([code()]).then([block([
                if_(8).header([code()]).then([throws()]),
                if_(11).header([code()]).then([block([versions])]),
            ])]),
            code(),
            code(),
            jump_without_target(),
        ]),
    ]);
    let retry = block([try_([block([
        code(),
        if_(36)
            .header([logical([and(37)], [code(), code()])])
            .then([throws()]),
    ])])
    .catch(40, [throws()])]);
    let attempt = try_([block([synchronized])])
        .catch(31, [retry])
        .catch(43, [throws()]);
    let outline = file([function(1, "addVersion")
        .header([code(), code(), code()])
        .body([
            code(),
            loop_(4, "while").header([code()]).body([block([attempt])]),
        ])]);

    assert_evidence(
        &outline,
        [
            "4 structural +1 while",
            "7 structural +1 if",
            "7 nesting +1 if (loop body 'while')",
            "8 structural +1 if",
            "8 nesting +2 if (loop body 'while' › if branch 'if')",
            "11 structural +1 if",
            "11 nesting +2 if (loop body 'while' › if branch 'if')",
            "12 structural +1 for",
            "12 nesting +3 for (loop body 'while' › if branch 'if' › if branch 'if')",
            "17 structural +1 if",
            "17 nesting +4 if (loop body 'while' › if branch 'if' › if branch 'if' › loop body 'for')",
            "20 structural +1 if",
            "20 nesting +4 if (loop body 'while' › if branch 'if' › if branch 'if' › loop body 'for')",
            "21 fundamental +1 && (conjunction)",
            "31 structural +1 catch",
            "31 nesting +1 catch (loop body 'while')",
            "36 structural +1 if",
            "36 nesting +2 if (loop body 'while' › catch body 'catch')",
            "37 fundamental +1 && (conjunction)",
            "40 structural +1 catch",
            "40 nesting +2 catch (loop body 'while' › catch body 'catch')",
            "43 structural +1 catch",
            "43 nesting +1 catch (loop body 'while')",
        ],
    );
    assert_scores(&outline, ["addVersion @1: 35"]);
}

#[test]
fn scores_the_spec_to_regexp_example_at_20() {
    // The `||` run sits in the ternary's condition, its header.
    let statements = |count: usize| block((0..count).map(|_| code()));
    let double_star = if_(19)
        .header([logical([and(20)], [code(), code()])])
        .then([statements(2)])
        .else_block(24, [code(), code()]);
    let star = if_(16)
        .header([logical([and(17)], [code(), code()])])
        .then([block([double_star])])
        .else_block(28, [code()]);
    let slash = if_(33)
        .header([code()])
        .then([statements(1)])
        .else_block(35, [code()]);
    let question_mark = if_(31)
        .header([code()])
        .then([statements(1)])
        .else_if(33, slash);
    let character = if_(13).header([code()]).then([statements(1)]).else_if(
        15,
        if_(15)
            .header([code()])
            .then([block([star])])
            .else_if(31, question_mark),
    );
    let leading = ternary(8)
        .header([logical([or(7)], [code(), code()])])
        .then([code()])
        .otherwise([code()]);
    let outline = file([function(1, "toRegexp").header([code(), code()]).body([
        code(),
        code(),
        code(),
        block([leading]),
        loop_(10, "while")
            .header([code()])
            .body([block([code(), character, code()])]),
        code(),
        jump_without_target(),
    ])]);

    assert_evidence(
        &outline,
        [
            "7 fundamental +1 || (disjunction)",
            "8 structural +1 ?",
            "10 structural +1 while",
            "13 structural +1 if",
            "13 nesting +1 if (loop body 'while')",
            "15 hybrid +1 else if",
            "16 structural +1 if",
            "16 nesting +2 if (loop body 'while' › else-if branch 'else if')",
            "17 fundamental +1 && (conjunction)",
            "19 structural +1 if",
            "19 nesting +3 if (loop body 'while' › else-if branch 'else if' › if branch 'if')",
            "20 fundamental +1 && (conjunction)",
            "24 hybrid +1 else",
            "28 hybrid +1 else",
            "31 hybrid +1 else if",
            "33 hybrid +1 else if",
            "35 hybrid +1 else",
        ],
    );
    assert_scores(&outline, ["toRegexp @1: 20"]);
}

#[test]
fn scores_the_spec_save_example_at_20() {
    // `save` is a top-level function. The `sync` callback is an argument next to the ternary,
    // not inside it.
    let response = anonymous(18, "function")
        .passed_to(17, "self.sync")
        .header([code(), code()])
        .body([block([
            code(),
            if_(25)
                .header([code()])
                .then([block([code(), code(), code()])])
                .else_block(
                    30,
                    [
                        if_(31).header([block([code()])]).then([block([code()])]),
                        if_(37).header([code()]).then([block([code(), code()])]),
                        code(),
                        code(),
                    ],
                ),
            logical([and(46)], [code(), code()]),
        ])]);
    let sync = block([
        ternary(17)
            .header([code()])
            .then([code()])
            .otherwise([code()]),
        code(),
        response,
    ]);
    let validated = anonymous((11, 40), "function")
        .passed_to(11, "self._validate")
        .header([code()])
        .body([block([
            if_(12).header([code()]).then([block([
                logical([and(13)], [code(), code()]),
                jump_without_target(),
            ])]),
            sync,
        ])]);
    let outline = file([anonymous(1, "function")
        .bound(1, "save")
        .header([code(), code()])
        .body([
            code(),
            if_(4).header([code()]).then([block([code(), code()])]),
            logical([or(9)], [code(), parens(code())]),
            block([code(), code(), validated]),
            jump_without_target(),
        ])]);

    assert_evidence(
        &outline,
        [
            "4 structural +1 if",
            "9 fundamental +1 || (disjunction)",
            "12 structural +1 if",
            "12 nesting +1 if (function body 'function')",
            "13 fundamental +1 && (conjunction)",
            "17 structural +1 ?",
            "17 nesting +1 ? (function body 'function')",
            "25 structural +1 if",
            "25 nesting +2 if (function body 'function' › function body 'function')",
            "30 hybrid +1 else",
            "31 structural +1 if",
            "31 nesting +3 if (function body 'function' › function body 'function' › else branch 'else')",
            "37 structural +1 if",
            "37 nesting +3 if (function body 'function' › function body 'function' › else branch 'else')",
            "46 fundamental +1 && (conjunction)",
        ],
    );
    assert_scores(&outline, ["save @1: 20"]);
}
