//! The hand-scored examples of the model's section 6, as outlines. Lines are the spec's lines,
//! and each test expects the model's table for its example. Functions in a grouping's role are
//! marked as each example states.

use super::builder::*;
use super::expect::*;

#[test]
fn scores_sum_of_primes_at_7() {
    // 6.1, L414-425. The `OUT:` label is neutral.
    let outline = file([function("sumOfPrimes", 414).body([
        code(),
        block([loop_("for", 416).header([code()]).body([block([
            loop_("for", 417).header([code()]).body([block([if_(418)
                .header([code()])
                .then([block([jump_to_label(419, "continue OUT", "OUT")])])])]),
            code(),
        ])])]),
        jump_without_target(),
    ])]);

    assert_scores(&outline, ["sumOfPrimes @414: 7"]);
    assert_evidence(
        &outline,
        [
            "416 R6 structural +1 for",
            "417 R6 structural +1 for",
            "417 R6 nesting +1 for (loop body @416)",
            "418 R6 structural +1 if",
            "418 R6 nesting +2 if (loop body @416 › loop body @417)",
            "419 R11 fundamental +1 continue OUT (label OUT)",
        ],
    );
}

#[test]
fn scores_get_words_at_1_whatever_its_cases_hold() {
    // 6.2, L414-425.
    let case = || block([jump_without_target()]);
    let outline = file([
        function("getWords", 414).body([switch(415).header([code()]).cases([
            case(),
            case(),
            case(),
            case(),
        ])]),
    ]);

    assert_scores(&outline, ["getWords @414: 1"]);
    assert_evidence(&outline, ["415 R6 structural +1 switch"]);
}

#[test]
fn scores_null_check_at_1_and_null_safe_access_at_0() {
    // 6.3, L211-214: each snippet is the body of a function.
    let outline = file([
        function("longhand", 211).body([code(), if_(212).header([code()]).then([block([code()])])]),
        function("shorthand", 211).body([block([code(), block([code()])])]),
    ]);

    assert_scores(&outline, ["longhand @211: 1", "shorthand @211: 0"]);
}

#[test]
fn scores_operator_pairs_by_their_runs() {
    // 6.4, L274-278 and L286-287: each expression is the body of a function.
    let conjunctions = |line: u32, count: u32| {
        (1..count).fold(code(), |left, column| {
            logical([and((line, column))], [left, code()])
        })
    };
    let disjunctions = |line: u32, count: u32| {
        (1..count).fold(code(), |left, column| {
            logical([or((line, column))], [left, code()])
        })
    };
    // a || b && c || d, where && binds tighter
    let mixed = logical(
        [or((278, 3))],
        [
            logical(
                [or((278, 1))],
                [code(), logical([and((278, 2))], [code(), code()])],
            ),
            code(),
        ],
    );
    let outline = file([
        function("and2", 274).body([conjunctions(274, 2)]),
        function("and4", 275).body([conjunctions(275, 4)]),
        function("or2", 276).body([disjunctions(276, 2)]),
        function("or4", 277).body([disjunctions(277, 4)]),
        function("mixed", 278).body([mixed]),
    ]);

    assert_scores(
        &outline,
        [
            "and2 @274: 1",
            "and4 @275: 1",
            "or2 @276: 1",
            "or4 @277: 1",
            "mixed @278: 3",
        ],
    );
}

#[test]
fn scores_mixed_operators_one_run_per_line() {
    // 6.5, L303-306: if (a && b && c || d || e && f)
    let a_and_b_and_c = logical(
        [and((304, 9))],
        [logical([and((304, 4))], [code(), code()]), code()],
    );
    let e_and_f = logical([and(306)], [code(), code()]);
    let condition = logical(
        [or((305, 9))],
        [logical([or(305)], [a_and_b_and_c, code()]), e_and_f],
    );
    let outline = file([function("f", 303).body([if_(303).header([condition])])]);

    assert_evidence(
        &outline,
        [
            "303 R6 structural +1 if",
            "304 R8 fundamental +1 && (conjunction)",
            "305 R8 fundamental +1 || (disjunction)",
            "306 R8 fundamental +1 && (conjunction)",
        ],
    );
}

#[test]
fn scores_negated_group_as_one_operand_with_runs_of_its_own() {
    // 6.6, L308-310: if (a && !(b && c))
    let negated = block([parens(logical([and(310)], [code(), code()]))]);
    let outline =
        file(
            [
                function("f", 308)
                    .body([if_(308).header([logical([and(309)], [code(), negated])])]),
            ],
        );

    assert_evidence(
        &outline,
        [
            "308 R6 structural +1 if",
            "309 R8 fundamental +1 && (conjunction)",
            "310 R8 fundamental +1 && (conjunction)",
        ],
    );
}

#[test]
fn scores_my_method_at_9() {
    // 6.7, L356-366. The `try` is neutral and the `|` of the caught types is a type union.
    let protected = block([if_(358).header([code()]).then([block([loop_("for", 359)
        .header([code(), code(), code()])
        .body([block([loop_("while", 360)
            .header([code()])
            .body([block([])])])])])])]);
    let caught = block([if_(364).header([code()]).then([block([])])]);
    let outline =
        file([function("myMethod", 356).body([try_([protected, code()]).catch(363, [caught])])]);

    assert_scores(&outline, ["myMethod @356: 9"]);
    assert_evidence(
        &outline,
        [
            "358 R6 structural +1 if",
            "359 R6 structural +1 for",
            "359 R6 nesting +1 for (if branch @358)",
            "360 R6 structural +1 while",
            "360 R6 nesting +2 while (if branch @358 › loop body @359)",
            "363 R6 structural +1 catch",
            "364 R6 structural +1 if",
            "364 R6 nesting +1 if (catch body @363)",
        ],
    );
}

#[test]
fn scores_my_method_2_at_2_through_its_lambda() {
    // 6.8, L377-381.
    let outline = file([function("myMethod2", 377).body([block([
        code(),
        lambda(378)
            .bound(378, "r")
            .body([block([if_(379).header([code()])])]),
    ])])]);

    assert_scores(&outline, ["myMethod2 @377: 2"]);
    assert_evidence(
        &outline,
        [
            "379 R6 structural +1 if",
            "379 R6 nesting +1 if (function body @378)",
        ],
    );
}

#[test]
fn scores_my_method_2_under_preprocessor_conditional_at_2_where_the_spec_publishes_4() {
    // 6.9, L384-390, the model's deliberate divergence (A16): the `#if` lies outside every
    // function, so it neither charges the method nor nests its code.
    let outline = file([
        conditional(384, "#if").then([function("myMethod2", 385).body([block([
            code(),
            lambda(386)
                .bound(386, "r")
                .body([block([if_(387).header([code()])])]),
        ])])]),
    ]);

    assert_scores(&outline, ["myMethod2 @385: 2"]);
    assert_evidence(
        &outline,
        [
            "387 R6 structural +1 if",
            "387 R6 nesting +1 if (function body @386)",
        ],
    );
}

#[test]
fn scores_cobol_else_holding_only_an_if_as_else_if() {
    // 6.10, L528-541: COBOL's ELSE has no block of its own.
    let condition4 = conditional(536, "IF").header([code()]).then([code()]);
    let condition3 = conditional(534, "IF")
        .header([code()])
        .then([code(), condition4]);
    let condition2 = conditional(531, "IF")
        .header([code()])
        .then([code()])
        .else_written(533, "ELSE", [condition3]);
    let condition1 = conditional(528, "IF")
        .header([code()])
        .then([code()])
        .else_written(530, "ELSE", [condition2]);
    let outline = file([function("paragraph", 528).body([condition1])]);

    assert_scores(&outline, ["paragraph @528: 5"]);
    assert_evidence(
        &outline,
        [
            "528 R6 structural +1 IF",
            "531 R7 hybrid +1 ELSE IF",
            "534 R7 hybrid +1 ELSE IF",
            "536 R6 structural +1 IF",
            "536 R6 nesting +1 IF (else-if branch @534)",
        ],
    );
}

#[test]
fn scores_function_of_a_declarative_outer_function_on_its_own_at_depth_zero() {
    // 6.11, L569-577: the outer function plays a grouping's role (given).
    let my_fun = anonymous(572, "function")
        .bound(572, "bar.myFun")
        .body([if_(573).header([code()]).then([code()])]);
    let outline = file([grouping().holds([code(), my_fun])]);

    assert_scores(&outline, ["bar.myFun @572: 1"]);
    assert_evidence(&outline, ["573 R6 structural +1 if"]);
}

#[test]
fn scores_non_declarative_outer_function_with_its_inner_function_one_level_deeper() {
    // 6.12, L580-591: the `if` at the top level is logic, so the outer function is a function.
    let my_fun = anonymous(586, "function")
        .bound(586, "bar.myFun")
        .body([if_(587).header([code()]).then([code()])]);
    let outline = file([anonymous(580, "function").body([
        code(),
        if_(582).header([code()]).then([code()]),
        my_fun,
    ])]);

    assert_scores(&outline, ["function @580: 3"]);
    assert_evidence(
        &outline,
        [
            "582 R6 structural +1 if",
            "587 R6 structural +1 if",
            "587 R6 nesting +1 if (function body @586)",
        ],
    );
}

#[test]
fn scores_python_decorators_by_their_inner_functions() {
    // 6.13, L613-635: `a_decorator`, `decorator_generator` and `generator` play a grouping's
    // role (given); `not_a_decorator` doesn't.
    let inner = |line: u32| {
        function("inner", line)
            .header([code()])
            .body([if_(line + 1).header([code()]).then([code()]), code()])
    };
    let a_decorator =
        named_grouping("a_decorator", 613).holds([code(), inner(614), jump_without_target()]);
    let not_a_decorator = function("not_a_decorator", 620).header([code()]).body([
        code(),
        inner(622),
        jump_without_target(),
    ]);
    let decorator = function("decorator", 630).header([code()]).body([
        if_(631).header([code()]).then([code()]),
        jump_without_target(),
    ]);
    let decorator_generator = named_grouping("decorator_generator", 628).holds([
        named_grouping("generator", 629).holds([code(), decorator, jump_without_target()]),
        jump_without_target(),
    ]);
    let outline = file([a_decorator, not_a_decorator, decorator_generator]);

    assert_scores(
        &outline,
        [
            "a_decorator > inner @614: 1",
            "not_a_decorator @620: 2",
            "decorator_generator > generator > decorator @630: 1",
        ],
    );
    assert_function_evidence(
        &outline,
        "not_a_decorator",
        [
            "623 R6 structural +1 if",
            "623 R6 nesting +1 if (function body @622)",
        ],
    );
}

#[test]
fn scores_overridden_symbol_from_at_19() {
    // 6.14, L700-732. The annotation at L700 is header and doesn't move the function.
    let not_static = block([code()]);
    let unknown = if_(717).header([block([code()])]).then([block([code()])]);
    let overriding = if_(716).header([code()]).then([block([unknown])]).else_if(
        720,
        if_(720)
            .header([code()])
            .then([block([jump_without_target()])]),
    );
    let can_override = if_(713)
        .header([code()])
        .then([block([code(), overriding])]);
    let method_kind = if_(709)
        .header([logical([and(710)], [code(), not_static])])
        .then([block([code(), can_override])]);
    let outline = file([function("overriddenSymbolFrom", 701)
        .header([code(), code()])
        .body([
            if_(702)
                .header([code()])
                .then([block([jump_without_target()])]),
            code(),
            code(),
            loop_("for", 708)
                .header([code(), code()])
                .body([block([method_kind])]),
            if_(727)
                .header([code()])
                .then([block([jump_without_target()])]),
            jump_without_target(),
        ])]);

    assert_scores(&outline, ["overriddenSymbolFrom @701: 19"]);
    assert_evidence(
        &outline,
        [
            "702 R6 structural +1 if",
            "708 R6 structural +1 for",
            "709 R6 structural +1 if",
            "709 R6 nesting +1 if (loop body @708)",
            "710 R8 fundamental +1 && (conjunction)",
            "713 R6 structural +1 if",
            "713 R6 nesting +2 if (loop body @708 › if branch @709)",
            "716 R6 structural +1 if",
            "716 R6 nesting +3 if (loop body @708 › if branch @709 › if branch @713)",
            "717 R6 structural +1 if",
            "717 R6 nesting +4 if (loop body @708 › if branch @709 › if branch @713 › if branch @716)",
            "720 R7 hybrid +1 else if",
            "727 R6 structural +1 if",
        ],
    );
}

#[test]
fn scores_add_version_at_35() {
    // 6.15, L746-792. `try`, `synchronized`, `break` and every `throw` are neutral.
    let throws = || block([jump_without_target()]);
    let versions = loop_("for", 757)
        .header([code(), code(), code()])
        .body([block([
            code(),
            code(),
            if_(762).header([code()]).then([throws()]),
            if_(765)
                .header([logical([and(766)], [code(), code()])])
                .then([throws()]),
        ])]);
    let synchronized = block([
        code(),
        block([
            if_(752).header([code()]).then([block([
                if_(753).header([code()]).then([throws()]),
                if_(756).header([code()]).then([block([versions])]),
            ])]),
            code(),
            code(),
            jump_without_target(),
        ]),
    ]);
    let retry = block([try_([block([
        code(),
        if_(781)
            .header([logical([and(782)], [code(), code()])])
            .then([throws()]),
    ])])
    .catch(785, [throws()])]);
    let attempt = try_([block([synchronized])])
        .catch(776, [retry])
        .catch(788, [throws()]);
    let outline = file([function("addVersion", 746)
        .header([code(), code(), code()])
        .body([
            code(),
            loop_("while", 749)
                .header([code()])
                .body([block([attempt])]),
        ])]);

    assert_scores(&outline, ["addVersion @746: 35"]);
    assert_evidence(
        &outline,
        [
            "749 R6 structural +1 while",
            "752 R6 structural +1 if",
            "752 R6 nesting +1 if (loop body @749)",
            "753 R6 structural +1 if",
            "753 R6 nesting +2 if (loop body @749 › if branch @752)",
            "756 R6 structural +1 if",
            "756 R6 nesting +2 if (loop body @749 › if branch @752)",
            "757 R6 structural +1 for",
            "757 R6 nesting +3 for (loop body @749 › if branch @752 › if branch @756)",
            "762 R6 structural +1 if",
            "762 R6 nesting +4 if (loop body @749 › if branch @752 › if branch @756 › loop body @757)",
            "765 R6 structural +1 if",
            "765 R6 nesting +4 if (loop body @749 › if branch @752 › if branch @756 › loop body @757)",
            "766 R8 fundamental +1 && (conjunction)",
            "776 R6 structural +1 catch",
            "776 R6 nesting +1 catch (loop body @749)",
            "781 R6 structural +1 if",
            "781 R6 nesting +2 if (loop body @749 › catch body @776)",
            "782 R8 fundamental +1 && (conjunction)",
            "785 R6 structural +1 catch",
            "785 R6 nesting +2 catch (loop body @749 › catch body @776)",
            "788 R6 structural +1 catch",
            "788 R6 nesting +1 catch (loop body @749)",
        ],
    );
}

#[test]
fn scores_to_regexp_at_20() {
    // 6.16, L806-848. The `||` run sits in the ternary's condition, its header.
    let statements = |count: usize| block((0..count).map(|_| code()));
    let double_star = if_(824)
        .header([logical([and(825)], [code(), code()])])
        .then([statements(2)])
        .else_block(829, [code(), code()]);
    let star = if_(821)
        .header([logical([and(822)], [code(), code()])])
        .then([block([double_star])])
        .else_block(833, [code()]);
    let slash = if_(838)
        .header([code()])
        .then([statements(1)])
        .else_block(840, [code()]);
    let question_mark = if_(836)
        .header([code()])
        .then([statements(1)])
        .else_if(838, slash);
    let character = if_(818).header([code()]).then([statements(1)]).else_if(
        820,
        if_(820)
            .header([code()])
            .then([block([star])])
            .else_if(836, question_mark),
    );
    let leading = ternary(813)
        .header([logical([or(812)], [code(), code()])])
        .then([code()])
        .otherwise([code()]);
    let outline = file([function("toRegexp", 806).header([code(), code()]).body([
        code(),
        code(),
        code(),
        block([leading]),
        loop_("while", 815)
            .header([code()])
            .body([block([code(), character, code()])]),
        code(),
        jump_without_target(),
    ])]);

    assert_scores(&outline, ["toRegexp @806: 20"]);
    assert_evidence(
        &outline,
        [
            "812 R8 fundamental +1 || (disjunction)",
            "813 R6 structural +1 ?",
            "815 R6 structural +1 while",
            "818 R6 structural +1 if",
            "818 R6 nesting +1 if (loop body @815)",
            "820 R7 hybrid +1 else if",
            "821 R6 structural +1 if",
            "821 R6 nesting +2 if (loop body @815 › else-if branch @820)",
            "822 R8 fundamental +1 && (conjunction)",
            "824 R6 structural +1 if",
            "824 R6 nesting +3 if (loop body @815 › else-if branch @820 › if branch @821)",
            "825 R8 fundamental +1 && (conjunction)",
            "829 R7 hybrid +1 else",
            "833 R7 hybrid +1 else",
            "836 R7 hybrid +1 else if",
            "838 R7 hybrid +1 else if",
            "840 R7 hybrid +1 else",
        ],
    );
}

#[test]
fn scores_save_at_20() {
    // 6.17, L861-910: `save` is a top-level function (A27). The callback at L878 is an
    // argument next to the ternary at L877, not inside it.
    let response = anonymous(878, "function")
        .header([code(), code()])
        .body([block([
            code(),
            if_(885)
                .header([code()])
                .then([block([code(), code(), code()])])
                .else_block(
                    890,
                    [
                        if_(891).header([block([code()])]).then([block([code()])]),
                        if_(897).header([code()]).then([block([code(), code()])]),
                        code(),
                        code(),
                    ],
                ),
            logical([and(906)], [code(), code()]),
        ])]);
    let sync = block([
        ternary(877)
            .header([code()])
            .then([code()])
            .otherwise([code()]),
        code(),
        response,
    ]);
    let validated = anonymous(871, "function").header([code()]).body([block([
        if_(872).header([code()]).then([block([
            logical([and(873)], [code(), code()]),
            jump_without_target(),
        ])]),
        sync,
    ])]);
    let outline = file([anonymous(861, "function")
        .bound(861, "save")
        .header([code(), code()])
        .body([
            code(),
            if_(864).header([code()]).then([block([code(), code()])]),
            logical([or(869)], [code(), parens(code())]),
            block([code(), code(), validated]),
            jump_without_target(),
        ])]);

    assert_scores(&outline, ["save @861: 20"]);
    assert_evidence(
        &outline,
        [
            "864 R6 structural +1 if",
            "869 R8 fundamental +1 || (disjunction)",
            "872 R6 structural +1 if",
            "872 R6 nesting +1 if (function body @871)",
            "873 R8 fundamental +1 && (conjunction)",
            "877 R6 structural +1 ?",
            "877 R6 nesting +1 ? (function body @871)",
            "885 R6 structural +1 if",
            "885 R6 nesting +2 if (function body @871 › function body @878)",
            "890 R7 hybrid +1 else",
            "891 R6 structural +1 if",
            "891 R6 nesting +3 if (function body @871 › function body @878 › else branch @890)",
            "897 R6 structural +1 if",
            "897 R6 nesting +3 if (function body @871 › function body @878 › else branch @890)",
            "906 R8 fundamental +1 && (conjunction)",
        ],
    );
}
