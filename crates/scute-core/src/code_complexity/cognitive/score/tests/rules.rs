//! How the scorer charges code, one module per part of the scoring.

use super::builder::*;
use super::expect::*;
use crate::code_complexity::cognitive::kind::Connective;
use crate::code_complexity::cognitive::score::score;

mod scope_and_ownership {
    use super::*;

    #[test]
    fn reports_function_without_code_at_zero_under_its_declared_name() {
        let outline = file([function("walk", 3)]);

        assert_scores(&outline, ["walk @3: 0"]);
    }

    #[test]
    fn charges_nobody_for_conditional_outside_every_function_nor_nests_the_function_in_it() {
        let outline = file([if_(1).then([function("trace", 2).body([if_(3)])])]);

        assert_scores(&outline, ["trace @2: 1"]);
    }

    #[test]
    fn scores_each_function_of_a_grouping_from_depth_zero_and_charges_nobody_for_its_own_code() {
        let outline = file([grouping().holds([
            ternary(2),
            function("show", 3).body([if_(4)]),
            function("hide", 6).body([if_(7)]),
        ])]);

        assert_scores(&outline, ["show @3: 1", "hide @6: 1"]);
    }
}

mod functions_and_levels {
    use super::*;

    #[test]
    fn scores_header_of_scored_function_at_depth_zero() {
        let outline = file([function("f", 1).header([if_(1)])]);

        assert_evidence(&outline, ["1 structural +1 if"]);
    }

    #[test]
    fn nests_code_of_function_inside_another_one_level_deeper_without_reporting_it() {
        let outline = file([function("myMethod2", 377).body([lambda(378).body([if_(379)])])]);

        assert_evidence(
            &outline,
            [
                "379 structural +1 if",
                "379 nesting +1 if (function body 'lambda')",
            ],
        );
        assert_scores(&outline, ["myMethod2 @377: 2"]);
    }

    #[test]
    fn places_decorators_written_before_a_nested_function_at_the_level_around_it() {
        // @decorated written before the function, as its sibling
        let outline =
            file([function("f", 1).body([lambda(3).claimed_header([if_(2)]).body([if_(3)])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 structural +1 if",
                "3 nesting +1 if (function body 'lambda')",
            ],
        );
    }

    #[test]
    fn places_parameters_of_a_nested_function_at_the_level_around_it() {
        let outline = file([function("f", 1).body([lambda(2).header([if_(2)]).body([if_(3)])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 structural +1 if",
                "3 nesting +1 if (function body 'lambda')",
            ],
        );
    }

    #[test]
    fn counts_grouping_inside_a_function_in_that_function_without_a_level_of_its_own() {
        let outline =
            file([function("outer", 1)
                .body([if_(2)
                    .then([grouping().holds([ternary(3), function("run", 4).body([if_(5)])])])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 structural +1 ?",
                "3 nesting +1 ? (if branch 'if')",
                "5 structural +1 if",
                "5 nesting +2 if (if branch 'if' › function body 'function')",
            ],
        );
    }
}

mod conditional_chains {
    use super::*;

    #[test]
    fn keeps_lone_conditional_of_an_else_written_as_a_block_nested_in_the_else() {
        let outline = file([function("f", 1).body([if_(2).else_block_holding(3, if_(4))])]);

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
        let outline = file([function("f", 1).body([if_(2).else_(3, [if_((3, 5)), code()])])]);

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
    fn joins_lone_conditional_of_an_else_without_block_to_the_chain_as_else_if() {
        let outline = file([function("f", 1)
            .body([if_(2).else_if(3, if_(3).then([if_(4)]).else_block(5, [if_(6)]))])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 hybrid +1 else if",
                "4 structural +1 if",
                "4 nesting +1 if (else-if branch 'else if')",
                "5 hybrid +1 else",
                "6 structural +1 if",
                "6 nesting +1 if (else branch 'else')",
            ],
        );
    }

    #[test]
    fn keeps_conditional_alone_in_an_else_block_nested_in_the_else() {
        let outline = file([function("f", 1).body([if_(2).else_block(3, [if_(4)])])]);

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
    fn labels_else_if_spelled_with_one_keyword_by_that_keyword() {
        let outline = file([function("f", 1).body([if_(2).elif(conditional(3, "elif"))])]);

        assert_evidence(&outline, ["2 structural +1 if", "3 hybrid +1 elif"]);
    }

    #[test]
    fn closes_chain_with_else_clause_when_else_holds_one_element_that_is_no_conditional() {
        let outline = file([function("f", 1).body([if_(2).else_(3, [lambda(3).body([if_(4)])])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 hybrid +1 else",
                "4 structural +1 if",
                "4 nesting +2 if (else branch 'else' › function body 'lambda')",
            ],
        );
    }
}

mod nesting_levels {
    use super::*;

    #[test]
    fn nests_loop_body_one_level_and_keeps_its_control_at_the_loop_level() {
        let outline =
            file([function("f", 1).body([loop_("while", 2).header([if_(2)]).body([if_(3)])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 while",
                "2 structural +1 if",
                "3 structural +1 if",
                "3 nesting +1 if (loop body 'while')",
            ],
        );
    }

    #[test]
    fn nests_each_ternary_branch_one_level_and_keeps_its_condition_at_the_ternary_level() {
        let outline = file([function("label", 1).body([ternary(2)
            .header([ternary(2)])
            .then([ternary(3)])
            .otherwise([ternary(4)])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 ?",
                "2 structural +1 ?",
                "3 structural +1 ?",
                "3 nesting +1 ? (ternary then-branch '?')",
                "4 structural +1 ?",
                "4 nesting +1 ? (ternary else-branch '?')",
            ],
        );
    }

    #[test]
    fn nests_switch_cases_one_level_and_keeps_its_subject_at_the_switch_level() {
        let outline = file([function("route", 1).body([switch(2)
            .header([ternary(2)])
            .cases([block([if_(4)]), block([if_(6)])])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 switch",
                "2 structural +1 ?",
                "4 structural +1 if",
                "4 nesting +1 if (switch cases 'switch')",
                "6 structural +1 if",
                "6 nesting +1 if (switch cases 'switch')",
            ],
        );
    }

    #[test]
    fn nests_catch_body_one_level_and_keeps_the_protected_block_at_the_try_level() {
        let outline =
            file(
                [
                    function("close", 1)
                        .body([try_([block([if_(3)])]).catch(4, [block([if_(5)])])]),
                ],
            );

        assert_evidence(
            &outline,
            [
                "3 structural +1 if",
                "4 structural +1 catch",
                "5 structural +1 if",
                "5 nesting +1 if (catch body 'catch')",
            ],
        );
    }
}

mod nesting_chains {
    use super::*;

    #[test]
    fn labels_each_level_with_the_words_of_the_structure_that_opened_it() {
        let outline = file([function("f", 1).body([loop_("for", 2)
            .body([lambda(3).body([if_(4).else_if(5, conditional(5, "if").then([if_(6)]))])])])]);

        let scores = score(&outline);

        assert_eq!(
            level_labels(&scores[0]),
            ["for > lambda", "for > lambda > else if"]
        );
    }

    #[test]
    fn nests_conditional_in_a_condition_only_as_deep_as_the_structure_it_decides() {
        let outline = file([function("f", 1).body([if_(2).then([if_(3).header([if_(4)])])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 structural +1 if",
                "3 nesting +1 if (if branch 'if')",
                "4 structural +1 if",
                "4 nesting +1 if (if branch 'if')",
            ],
        );
    }
}

mod structures_and_their_nesting {
    use super::*;

    #[test]
    fn charges_conditional_at_depth_zero_one_structural_increment() {
        let outline = file([function("check", 1).body([if_(2)])]);

        assert_evidence(&outline, ["2 structural +1 if"]);
    }

    #[test]
    fn charges_conditional_in_a_branch_a_nesting_increment_naming_that_branch() {
        let outline = file([function("check", 1).body([if_(2).then([if_(3)])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 structural +1 if",
                "3 nesting +1 if (if branch 'if')",
            ],
        );
    }
}

mod else_clauses {
    use super::*;

    #[test]
    fn charges_else_clause_one_hybrid_increment_without_nesting_and_nests_its_branch() {
        let outline =
            file([function("f", 1).body([if_(2).then([if_(3).else_block(4, [if_(5)])])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "3 structural +1 if",
                "3 nesting +1 if (if branch 'if')",
                "4 hybrid +1 else",
                "5 structural +1 if",
                "5 nesting +2 if (if branch 'if' › else branch 'else')",
            ],
        );
    }

    #[test]
    fn charges_else_clause_of_a_loop_at_the_loop_level_and_nests_its_branch() {
        let outline =
            file([function("lookup", 1)
                .body([loop_("for", 2).body([if_(3)]).else_clause(5, [if_(6)])])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 for",
                "3 structural +1 if",
                "3 nesting +1 if (loop body 'for')",
                "5 hybrid +1 else",
                "6 structural +1 if",
                "6 nesting +1 if (else branch 'else')",
            ],
        );
    }

    #[test]
    fn charges_else_clause_of_a_try_at_the_try_level_and_nests_its_branch() {
        let outline = file([function("load", 1).body([try_([block([])])
            .catch(3, [block([])])
            .else_clause(5, [ternary(6)])])]);

        assert_evidence(
            &outline,
            [
                "3 structural +1 catch",
                "5 hybrid +1 else",
                "6 structural +1 ?",
                "6 nesting +1 ? (else branch 'else')",
            ],
        );
    }
}

mod runs_of_logical_operators {
    use super::*;

    #[test]
    fn charges_run_of_like_operators_once_at_its_first_operator() {
        let a_and_b_and_c = logical(
            [and((2, 9))],
            [logical([and((2, 4))], [code(), code()]), code()],
        );
        let outline = file([function("f", 1).body([a_and_b_and_c])]);

        assert_evidence(&outline, ["2 fundamental +1 && (conjunction)"]);
    }

    #[test]
    fn cuts_runs_by_source_order_whatever_the_precedence() {
        // a || b && c || d, where && binds tighter: (a || (b && c)) || d
        let b_and_c = logical([and((2, 7))], [code(), code()]);
        let expression = logical(
            [or((2, 12))],
            [logical([or((2, 2))], [code(), b_and_c]), code()],
        );
        let outline = file([function("f", 1).body([expression])]);

        assert_evidence(
            &outline,
            [
                "2 fundamental +1 || (disjunction)",
                "2 fundamental +1 && (conjunction)",
                "2 fundamental +1 || (disjunction)",
            ],
        );
    }

    #[test]
    fn continues_run_through_parentheses_that_only_group() {
        // (a && b) && c
        let a_and_b = parens(logical([and((2, 3))], [code(), code()]));
        let outline = file([function("f", 1).body([logical([and((2, 10))], [a_and_b, code()])])]);

        assert_evidence(&outline, ["2 fundamental +1 && (conjunction)"]);
    }

    #[test]
    fn runs_operators_by_connective_whatever_their_spelling() {
        // a & b && c ^ d, on booleans
        let a_and_b = logical(
            [operator((2, 2), "&", Connective::Conjunction)],
            [code(), code()],
        );
        let a_and_b_and_c = logical([and((2, 6))], [a_and_b, code()]);
        let outline =
            file([function("f", 1).body([logical([xor((2, 11))], [a_and_b_and_c, code()])])]);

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
        let negated = block([parens(logical([and((2, 10))], [code(), code()]))]);
        let outline = file([function("f", 1).body([logical(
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
}

mod operands {
    use super::*;

    #[test]
    fn scores_structure_used_as_operand_at_the_level_around_the_expression() {
        // if (x) { ok && (y ? a : b) }
        let operand = parens(ternary((3, 12)));
        let outline = file([
            function("f", 1).body([if_(2).then([logical([and((3, 5))], [code(), operand])])])
        ]);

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

    #[test]
    fn scores_logical_expression_inside_an_operand_as_an_expression_of_its_own() {
        // f(a && b) && c
        let call_argument = block([logical([and((2, 4))], [code(), code()])]);
        let outline =
            file([function("f", 1).body([logical([and((2, 11))], [call_argument, code()])])]);

        assert_evidence(
            &outline,
            [
                "2 fundamental +1 && (conjunction)",
                "2 fundamental +1 && (conjunction)",
            ],
        );
    }
}

mod neutral_operators {
    //! A language writes null-safe operators and logical assignments as neutral code: these
    //! pin what neutral code does where they stand.

    use super::*;

    #[test]
    fn bounds_a_run_at_neutral_code_such_as_a_null_safe_operator() {
        // a ?? b || c
        let null_safe = block([code(), code()]);
        let outline = file([function("f", 1).body([logical([or((2, 7))], [null_safe, code()])])]);

        assert_evidence(&outline, ["2 fundamental +1 || (disjunction)"]);
    }

    #[test]
    fn scores_the_value_neutral_code_holds_such_as_a_logical_assignment() {
        // x ||= y && z
        let value = logical([and((2, 9))], [code(), code()]);
        let outline = file([function("f", 1).body([block([code(), value])])]);

        assert_evidence(&outline, ["2 fundamental +1 && (conjunction)"]);
    }
}

mod jumps {
    use super::*;
    use test_case::test_case;

    #[test]
    fn charges_jump_to_a_label_one_fundamental_increment_at_any_depth() {
        let outline = file([
            function("find", 1).body([loop_("for", 2).body([jump_to_label(
                3,
                "continue OUT",
                "OUT",
            )])]),
        ]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 for",
                "3 fundamental +1 continue OUT (label OUT)",
            ],
        );
    }

    #[test_case(0, 0 ; "costs nothing across no level")]
    #[test_case(1, 0 ; "costs nothing across one level")]
    #[test_case(2, 1 ; "costs one across two levels")]
    #[test_case(3, 1 ; "costs one across three levels")]
    fn charges_jump_by_levels_only_across_two_levels_or_more(levels: u32, cost: u32) {
        let outline = file([function("scan", 1).body([jump_by_levels(2, "break", levels)])]);

        assert_scores(&outline, [format!("scan @1: {cost}").as_str()]);
    }

    #[test]
    fn scores_value_a_jump_carries_as_code_at_the_jump_level() {
        // break 'outer if ready { 1 } else { 2 }
        let value = if_((3, 20)).else_block((3, 40), []);
        let outline = file([
            function("find", 1).body([loop_("loop", 2).body([jump_to_label(
                3,
                "break 'outer",
                "outer",
            )
            .carrying([value])])]),
        ]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 loop",
                "3 fundamental +1 break 'outer (label outer)",
                "3 structural +1 if",
                "3 nesting +1 if (loop body 'loop')",
                "3 hybrid +1 else",
            ],
        );
    }
}

mod recursion {
    use super::*;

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
            ["2 fundamental +1 b(…) (a @1 > b @4 > a @1)"],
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
            ["2 fundamental +1 b(…) (a @1 > b @4 > c @8 > a @1)"],
        );
    }

    #[test]
    fn charges_recursion_at_the_first_call_that_leads_back_not_the_first_call() {
        let outline = file([
            function("f", 1).body([
                call(2, "helper(…)").candidates(["helper"]),
                call(3, "f(…)").candidates(["f"]),
            ]),
            function("helper", 5),
        ]);

        assert_function_evidence(&outline, "f", ["3 fundamental +1 f(…) (f @1 > f @1)"]);
    }

    #[test]
    fn names_functions_of_a_cycle_by_their_own_names_without_their_groupings() {
        let outline = file([
            named_grouping("Cart", 1)
                .holds([function("total", 2).body([call(3, "total(…)").candidates(["total"])])]),
        ]);

        assert_function_evidence(
            &outline,
            "Cart > total",
            ["3 fundamental +1 total(…) (total @2 > total @2)"],
        );
    }

    #[test]
    fn links_no_call_made_outside_every_function() {
        let outline = file([function("main", 1), call(3, "main(…)").candidates(["main"])]);

        assert_scores(&outline, ["main @1: 0"]);
    }

    #[test]
    fn charges_recursive_function_once_at_its_first_call_that_closes_the_cycle() {
        let outline = file([function("fib", 1).body([
            call(2, "fib(…)").candidates(["fib"]),
            call(3, "fib(…)").candidates(["fib"]),
        ])]);

        assert_evidence(&outline, ["2 fundamental +1 fib(…) (fib @1 > fib @1)"]);
    }

    #[test]
    fn charges_each_function_of_an_indirect_cycle_once() {
        let outline = file([
            function("isEven", 1).body([call(2, "isOdd(…)").candidates(["isOdd"])]),
            function("isOdd", 4).body([call(5, "isEven(…)").candidates(["isEven"])]),
        ]);

        assert_function_evidence(
            &outline,
            "isEven",
            ["2 fundamental +1 isOdd(…) (isEven @1 > isOdd @4 > isEven @1)"],
        );
        assert_function_evidence(
            &outline,
            "isOdd",
            ["5 fundamental +1 isEven(…) (isOdd @4 > isEven @1 > isOdd @4)"],
        );
    }

    #[test]
    fn makes_a_call_inside_a_nested_function_a_call_of_every_function_enclosing_it() {
        let outline =
            file([function("walk", 1).body([lambda(2)
                .key("visit")
                .body([call(2, "walk(…)").candidates(["walk"])])])]);

        assert_evidence(&outline, ["2 fundamental +1 walk(…) (walk @1 > walk @1)"]);
    }

    #[test]
    fn charges_cycle_of_a_nested_function_to_its_scored_function() {
        let outline = file([function("outer", 1).body([
            function("go", 2).body([call(2, "go(…)").candidates(["go"])]),
            call(3, "go(…)").candidates(["go"]),
        ])]);

        assert_evidence(&outline, ["2 fundamental +1 go(…) (go @2 > go @2)"]);
    }

    #[test]
    fn links_call_that_lists_its_only_candidate_twice() {
        let outline =
            file([function("fib", 1).body([call(2, "fib(…)").candidates(["fib", "fib"])])]);

        assert_evidence(&outline, ["2 fundamental +1 fib(…) (fib @1 > fib @1)"]);
    }

    #[test]
    fn links_no_call_that_has_several_candidates() {
        let outline = file([
            function("append", 1).body([call(1, "append(…)").candidates(["append", "append2"])]),
            function("append", 2).key("append2"),
        ]);

        assert_scores(&outline, ["append @1: 0", "append @2: 0"]);
    }
}

mod neutral_code {
    use super::*;

    #[test]
    fn charges_nothing_for_neutral_code_and_opens_no_level_for_it() {
        let outline = file([function("f", 1).body([try_([block([block([if_(4)])])])])]);

        assert_evidence(&outline, ["4 structural +1 if"]);
    }

    #[test]
    fn charges_nothing_for_neutral_code_such_as_a_jump_without_target() {
        let outline =
            file([function("f", 1).body([loop_("for", 2).body([jump_without_target()])])]);

        assert_evidence(&outline, ["2 structural +1 for"]);
    }

    #[test]
    fn scores_parts_a_neutral_construct_claims_as_plain_code() {
        let outline = file([function("f", 1).body([neutral_claiming([if_(2)])])]);

        assert_evidence(&outline, ["2 structural +1 if"]);
    }
}

mod score_and_evidence {
    use super::*;

    #[test]
    fn reports_scored_functions_in_source_order_whatever_the_outline_order() {
        let outline = file([try_([function("a", 2)])
            .catch(3, [function("b", 4)])
            .finally([function("c", 6)])]);

        assert_scores(&outline, ["a @2: 0", "b @4: 0", "c @6: 0"]);
    }

    #[test]
    fn lists_evidence_in_source_order_and_sums_it_into_the_score() {
        let outline = file([function("close", 1).body([try_([block([if_(3)])])
            .catch(4, [block([if_(5)])])
            .finally([block([if_(7)])])])]);

        assert_evidence(
            &outline,
            [
                "3 structural +1 if",
                "4 structural +1 catch",
                "5 structural +1 if",
                "5 nesting +1 if (catch body 'catch')",
                "7 structural +1 if",
            ],
        );
        assert_scores(&outline, ["close @1: 5"]);
    }
}

mod outlines_no_language_writes {
    //! Outlines a correct language never produces. The scorer still answers them sensibly.

    use super::*;

    #[test]
    fn locates_else_clause_without_keyword_of_its_own_at_its_conditional() {
        let outline = file([function("f", 1).body([if_(2).elif(block([if_(3)]))])]);

        assert_evidence(
            &outline,
            [
                "2 structural +1 if",
                "2 hybrid +1 if",
                "3 structural +1 if",
                "3 nesting +1 if (else branch 'if')",
            ],
        );
    }
}
